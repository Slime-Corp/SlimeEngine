//! What agents propose, as the window shows it and as the core answers it
//! (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).

use std::rc::Rc;
use std::time::Instant;

use slime_app::AppError;
use slime_channel::{Author, Reply};
use slime_world::World;

use super::{NOT_OPENED, Session};
use crate::editor::Editor;
use crate::error::EditError;
use crate::proposal::{Draft, Outcome, Proposals, Side, paragraph};
use crate::shared::named_agent;
use crate::signature::Signature;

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

/// The proposal that the person answers first, as the window shows it: the core alone changes it.
#[derive(Debug, Default)]
pub(crate) struct ShownProposals {
    first: Option<ShownProposal>,
    draft: Option<(Side, Rc<Draft>)>,
    due: Option<Instant>,
}

impl ShownProposals {
    /// The step that an agent proposes and that the person answers first, as the bar at the foot
    /// of the viewports shows it.
    pub(crate) fn first(&self) -> Option<&ShownProposal> {
        self.first.as_ref()
    }

    /// While the person looks at a proposal that can be applied, the side of it that the viewports
    /// show, and the copy of the level that it was tried on, which they draw on its proposed side.
    pub(crate) fn draft(&self) -> Option<&(Side, Rc<Draft>)> {
        self.draft.as_ref()
    }

    /// When the core shows that proposal as the level is now, while what the viewports show of it
    /// is behind: the window asks for a frame then.
    pub(crate) fn due(&self) -> Option<Instant> {
        self.due
    }

    /// Says when what is shown catches up with the level; none once it did.
    fn wait_until(&mut self, due: Option<Instant>) {
        self.due = due;
    }

    /// Shows of `proposals` the one that the person answers first, the one looked at or the oldest
    /// that waits, and what the viewports show of it, `editor` holding the level.
    pub(super) fn follow(&mut self, proposals: &Proposals, editor: Option<&Editor>) {
        let look = proposals.look();
        let waiting = proposals.waiting();
        let first = look
            .and_then(|look| waiting.iter().find(|each| each.id == look.id))
            .or(waiting.first());
        self.first = first.map(|proposal| ShownProposal {
            id: proposal.id,
            session: proposal.agent.session,
            by: named_agent(&proposal.agent),
            after: waiting.len() - 1,
            effects: proposal.effects.said(),
            first: proposal.effects.first.clone(),
            more: proposal.effects.more,
            title: paragraph(&proposal.title),
            words: paragraph(&proposal.words),
            moved: proposal.effects.moved.clone(),
            look: look.map(|look| ShownLook {
                side: look.side,
                refused: look.tried.as_ref().err().cloned(),
                answer: look.answer,
                seen: look.seen,
            }),
        });
        self.draft = look.and_then(|look| {
            let draft = look.tried.as_ref().ok()?;
            Some((side_shown(look.side, editor), Rc::clone(draft)))
        });
    }
}

/// The side that the viewports show where the person chose `side`: the level during a gesture of
/// `editor`.
fn side_shown(side: Side, editor: Option<&Editor>) -> Side {
    if editor.is_some_and(Editor::in_gesture) {
        Side::Now
    } else {
        side
    }
}

/// Tries again, of `proposals`, the one that the person looks at if the level of `editor` changed
/// since, so that the viewports show what keeping it would make, and the level during a gesture.
/// Gives whether the window is to be built again; `shown` is what it shows.
pub(super) fn follow_the_look(
    proposals: &mut Proposals,
    editor: Option<&mut Editor>,
    world: &World,
    shown: &mut ShownProposals,
) -> bool {
    shown.wait_until(None);
    let (Some(editor), Some(look)) = (editor, proposals.look()) else {
        return false;
    };
    let tried = look.level;
    match proposals.follows_at(editor, world) {
        Some(at) if at > Instant::now() => shown.wait_until(Some(at)),
        _ => proposals.follow(editor, world),
    }
    let Some(look) = proposals.look() else {
        return true;
    };
    let side = shown.draft().map(|(side, _)| *side);
    let shows = look
        .tried
        .is_ok()
        .then(|| side_shown(look.side, Some(editor)));
    look.level != tried || side != shows
}

/// What became of the one of `proposals` numbered `id`, which any agent reads.
pub(super) fn state(proposals: &Proposals, id: u64) -> Result<Reply, AppError> {
    let state = |state: &str, why: Option<&str>| Reply::Proposal {
        state: state.to_owned(),
        why: why.map(str::to_owned),
    };
    Ok(match proposals.state(id) {
        Some(Ok(why)) => state("waiting", why),
        Some(Err(Outcome::Kept)) => state("kept", None),
        Some(Err(Outcome::Refused)) => state("refused", None),
        Some(Err(Outcome::Replaced)) => state("replaced", None),
        Some(Err(Outcome::Gone(why))) => state("gone", Some(why)),
        None => {
            return Err(format!(
                "no proposal numbered {id} is known: those of an agent that left are \
                 forgotten, and all but the last of each"
            )
            .into());
        }
    })
}

/// Why the person's answer reaches no proposal.
const NO_LONGER_WAITS: &str = "the proposal no longer waits for an answer";

/// Refuses what `by` asks unless they are the person: no agent answers a proposal, nor changes what
/// the person looks at.
fn the_person_s(by: &Signature) -> Result<(), AppError> {
    match by.author {
        Some(Author::Person) => Ok(()),
        _ => Err("the person alone answers what an agent proposes".into()),
    }
}

impl Session {
    /// Keeps the step `step`, its title, the agent's words and its commands, that the agent of `by`
    /// proposes, for the person's answer.
    ///
    /// # Errors
    ///
    /// Unless an agent asks, without a window, and as [`Proposals::propose`].
    pub(super) fn propose(
        &mut self,
        world: &World,
        step: (String, String, Vec<String>),
        by: &Signature,
    ) -> Result<Reply, AppError> {
        let Some(agent) = by.agent().cloned() else {
            return Err("an agent alone proposes a step: the person makes it".into());
        };
        // Nobody could answer it.
        if !self.windowed {
            return Err("the editor has no window, where the person would answer".into());
        }
        let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
        let proposal = self.proposals.propose(editor, world, agent, step)?;
        Ok(Reply::Proposed { proposal })
    }

    /// Shows the person `side` of the proposal numbered `proposal`.
    ///
    /// # Errors
    ///
    /// Unless the person asks, and for a proposal that no longer waits.
    pub(super) fn look_at(
        &mut self,
        world: &World,
        proposal: u64,
        side: Side,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        the_person_s(by)?;
        let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
        if !self.proposals.show(editor, world, proposal, side) {
            return Err(NO_LONGER_WAITS.into());
        }
        Ok(Reply::Done)
    }

    /// Makes the step of the proposal numbered `proposal`, which the person keeps as `answer`
    /// showed it.
    ///
    /// # Errors
    ///
    /// Unless the person asks, and as [`Proposals::kept`] and [`Editor::apply_text`].
    pub(super) fn keep(
        &mut self,
        world: &mut World,
        proposal: u64,
        answer: u64,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        the_person_s(by)?;
        let editor = self.editor.as_mut().ok_or(NOT_OPENED)?;
        let (agent, title, commands) = self.proposals.kept(editor, world, proposal, answer)?;
        let texts: Vec<&str> = commands.iter().map(String::as_str).collect();
        // The agent's step, made now, as the person keeps it.
        let by = Signature::now(Some(Author::Agent(agent)));
        let made = editor.apply_text(world, by, &title, &texts, None);
        // One that the journal could not take is made all the same.
        if matches!(made, Ok(()) | Err(EditError::Journal(_))) {
            self.proposals.answered(proposal, Outcome::Kept);
        }
        self.told_of(made.map(|()| Reply::Done))
    }

    /// Refuses the proposal numbered `proposal`.
    ///
    /// # Errors
    ///
    /// Unless the person asks, and for a proposal that no longer waits.
    pub(super) fn refuse(&mut self, proposal: u64, by: &Signature) -> Result<Reply, AppError> {
        the_person_s(by)?;
        let refused = self.proposals.answered(proposal, Outcome::Refused);
        refused.ok_or(NO_LONGER_WAITS)?;
        Ok(Reply::Done)
    }
}
