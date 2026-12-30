//! The family `actions`, uwui's: the actions that the program declares, listed and run.

use std::collections::HashMap;
use std::time::Duration;

use slime_channel::page::Page;
use slime_channel::{Agent, Author, Fault, Incoming, Reply, actions, within};
use slime_world::World;
use uwui::agents::actions::{Asked, Offer, barred};
use uwui::declaration::Actions;

use super::interface::NO_INTERFACE;
use super::{DevChannel, Reach};
use crate::editing::Rules;
use crate::game::Presentation;

impl DevChannel {
    /// Answers `request`, which `incoming` makes of the declared actions, a page of a list taking at
    /// most `share` of time past its floor of visits.
    pub(super) fn actions(
        &self,
        reach: &mut Reach<'_, '_>,
        incoming: &Incoming,
        request: &actions::Request,
        share: Duration,
    ) -> Reply {
        let act = request.told();
        if act.is_some() {
            reach.host.shell.acts(incoming.agent());
        }
        let reply = answer_actions(
            reach.host.sim.world_mut(),
            reach.rules,
            reach.presentation,
            request,
            incoming.agent(),
            incoming.page(),
            within(share),
        )
        .map_or_else(Reply::from, |reply| Reply::Actions { reply });
        if let Some(act) = act
            && !matches!(reply, Reply::Failed { .. })
        {
            self.log(incoming, format_args!("{act}"));
        }
        reply
    }
}

/// What `agent` is answered of the actions that the program declares: an editor's, which `rules`
/// run and say what came of; a game's, which its interface declares and is given; none in a game
/// without an interface. What the interface keeps for the person is refused of both
/// ([`barred`]).
pub(super) fn answer_actions(
    world: &mut World,
    rules: &mut Rules<'_>,
    presentation: &mut dyn Presentation,
    request: &actions::Request,
    agent: &Agent,
    page: Page,
    time_up: impl FnMut() -> bool,
) -> Result<actions::Reply, Fault> {
    let none = Actions::default();
    let offer = match (rules.actions(), presentation.ui()) {
        (Some(offer), _) => offer,
        (None, Some(ui)) => {
            return uwui::agents::actions::answer(ui, request, agent.session, page, time_up);
        }
        (None, None) => Offer {
            actions: &none,
            windowed: false,
            unavailable: HashMap::new(),
        },
    };
    let (call, target) = match uwui::agents::actions::read(&offer, request, page, time_up)? {
        Asked::Listed(reply) => return Ok(reply),
        Asked::Run { call, target } => (call, target),
    };
    match presentation.ui() {
        Some(ui) => {
            barred(ui, call.name(), target)?;
        }
        None if target.is_some() => return Err(Fault::new(Fault::REFUSED, NO_INTERFACE)),
        None => {}
    }
    rules
        .run(world, call, &Author::Agent(agent.clone()))
        .map_err(|error| Fault::new(Fault::REFUSED, crate::error_chain(&*error)))
}
