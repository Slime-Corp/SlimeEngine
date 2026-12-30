//! The family `editing`: an editor's level, its steps, its journal and its agents' proposals.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use slime_channel::page::Page;
use slime_channel::{Agent, Edit, Incoming, Level, MAX_WAITS, Reply, Request, Token, busy, within};

use super::requests::edited;
use super::{DevChannel, REQUESTS_BUDGET, Reach, author, failed};
use crate::context::AppHost;
use crate::editing::Rules;

impl DevChannel {
    /// Answers `edit`, which `incoming` asks of an editor, a page of a list taking at most `share` of
    /// time past its floor of visits.
    pub(super) fn edit(
        &self,
        reach: &mut Reach<'_, '_>,
        incoming: &Incoming,
        edit: &Edit,
        share: Duration,
    ) -> Reply {
        let reply = reach
            .rules
            .edit(
                reach.host.sim.world_mut(),
                edit,
                &author(incoming),
                incoming.page(),
                &mut within(share),
            )
            .unwrap_or_else(|error| failed(crate::error_chain(&*error)));
        if let Some(edited) = edited(edit)
            && !matches!(reply, Reply::Failed { .. })
        {
            self.log(incoming, format_args!("{edited}"));
        }
        passed(reply, incoming.agent(), incoming.level())
    }

    /// Answers the edits that waited, in their order, once they no longer do.
    pub(super) fn answer_edits(&mut self, reach: &mut Reach<'_, '_>) {
        while !reach.rules.edits_wait()
            && let Some(incoming) = self.edits.pop_front()
        {
            let reply = self.reply(reach, &incoming, REQUESTS_BUDGET);
            incoming.answer(reply);
        }
    }

    /// Answers the next step that an agent proposes, if this frame may check one.
    pub(super) fn answer_proposal(&mut self, reach: &mut Reach<'_, '_>) {
        let Some(incoming) = self.next_proposal(reach.rules, reach.host) else {
            return;
        };
        let reply = self.reply(reach, &incoming, REQUESTS_BUDGET);
        incoming.answer(reply);
        // The next one runs in a frame of its own, once the simulation takes it.
        if !self.proposals.is_empty() {
            let next = reach.rules.proposals_wait().unwrap_or_else(Instant::now);
            self.check_next_at(next, reach.host);
        }
    }

    /// The step that an agent proposes and that `rules` check in this frame, if one: none
    /// while an edit waits, whose end runs the next frame, nor while the simulation rests from the
    /// check before ([`Editing::proposals_wait`](crate::Editing::proposals_wait)), at the end of which `host` gives a frame.
    /// The others of its session go behind those of the other sessions, so that they take turns.
    fn next_proposal(&mut self, rules: &Rules<'_>, host: &mut AppHost) -> Option<Incoming> {
        if self.proposals.is_empty() {
            return None;
        }
        if rules.edits_wait() || !self.edits.is_empty() {
            host.context().request_frame();
            return None;
        }
        if let Some(until) = rules.proposals_wait()
            && until > Instant::now()
        {
            self.check_next_at(until, host);
            return None;
        }
        let next = self.proposals.pop_front()?;
        let (same, others): (VecDeque<_>, VecDeque<_>) = std::mem::take(&mut self.proposals)
            .into_iter()
            .partition(|each| each.session() == next.session());
        self.proposals = others;
        self.proposals.extend(same);
        Some(next)
    }

    /// Has the next proposal checked `at`, in a frame of its own.
    fn check_next_at(&mut self, at: Instant, host: &mut AppHost) {
        self.proposal_due = Some(at);
        host.context().request_frame_at(at);
    }

    /// Asks `rules` the request that waits, `incoming`, within `share` of time: answers it,
    /// or holds it while it waits, past [`MAX_WAITS`] of its connection answering it `BUSY`. A
    /// wait cancelled frees its place at once; the tools' turn in the next frame answers it so, or
    /// [`DevChannel::answer_waits`] before it asks it again.
    pub(super) fn wait(&mut self, incoming: Incoming, rules: &Rules<'_>, share: Duration) {
        let Request::Edit { edit } = incoming.request() else {
            unreachable!("only an editor's requests wait");
        };
        if let Some(reply) = waited(rules.wait(edit, incoming.page(), &mut within(share))) {
            incoming.answer(reply);
            return;
        }
        if self.held_of(&incoming) < MAX_WAITS {
            self.waits.push(incoming);
        } else {
            incoming.answer(Reply::from(busy()));
        }
    }

    /// Once a frame's simulation ran, after all that may have changed what they wait for: asks
    /// `rules` the requests that wait for a change of the simulation again, those that ask the same page
    /// once, within the requests' budget parted among them; answers those that it answers, and
    /// holds the rest, but those that their tools cancelled, answered so. Asks nothing while none
    /// waits.
    pub(crate) fn answer_waits(&mut self, rules: &Rules<'_>) {
        if self.waits.is_empty() {
            return;
        }
        // Those cancelled since the tools' turn, answered so rather than asked.
        for incoming in self.waits.extract_if(.., |incoming| incoming.cancelled()) {
            incoming.cancel();
        }
        let held = std::mem::take(&mut self.waits);
        let share = REQUESTS_BUDGET / u32::try_from(held.len().max(1)).unwrap_or(u32::MAX);
        // Each page asked, and its answer, which the waits that ask it again share.
        let mut asked: Vec<(&Edit, Page, Option<Reply>)> = Vec::new();
        let mut replies = Vec::with_capacity(held.len());
        for incoming in &held {
            let Request::Edit { edit } = incoming.request() else {
                unreachable!("only an editor's requests wait");
            };
            let page = incoming.page();
            let reply = match asked
                .iter()
                .find(|(other, other_page, _)| *other == edit && *other_page == page)
            {
                Some((.., reply)) => reply.clone(),
                None => {
                    let reply = waited(rules.wait(edit, page, &mut within(share)));
                    asked.push((edit, page, reply.clone()));
                    reply
                }
            };
            replies.push(reply);
        }
        drop(asked);
        for (reply, incoming) in replies.into_iter().zip(held) {
            match reply {
                Some(reply) => incoming.answer(reply),
                None => self.waits.push(incoming),
            }
        }
    }
}

/// `reply`, an editor's, as `agent`, of `level`, gets it: the token of the game that the editor
/// plays becomes the pass that lets that agent alone, by its names, in there at its level, so that
/// the game gives it no more than the editor does. The agent learns nothing that would let it in as
/// the editor.
pub(super) fn passed(reply: Reply, agent: &Agent, level: Level) -> Reply {
    let Reply::Played { address, token } = reply else {
        return reply;
    };
    match token.parse::<Token>() {
        Ok(token) => Reply::Played {
            address,
            token: token
                .for_agent(level, &agent.agent, &agent.client)
                .to_string(),
        },
        Err(error) => failed(format!("the game's token does not read: {error}")),
    }
}

/// The reply of what [`Editing::wait`](crate::Editing::wait) answered: none while it waits, a
/// refusal saying why it cannot answer.
fn waited(answered: Result<Option<Reply>, crate::AppError>) -> Option<Reply> {
    answered.unwrap_or_else(|error| Some(failed(crate::error_chain(&*error))))
}
