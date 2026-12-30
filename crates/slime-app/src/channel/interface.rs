//! The family `interface`, uwui's: what an agent reads of the game's interface and does on it.

use std::time::Duration;

use slime_channel::page::Page;
use slime_channel::{Fault, Incoming, MAX_WAITS, Reply, Request, busy, interface, within};
use uwui::agents::{Answer, Waiting};
use uwui::host::TargetId;
use uwui::tree::Ui;

use super::play::no_image;
use super::requests::is_capture;
use super::{DevChannel, REQUESTS_BUDGET, Reach, failed};
use crate::game::{Presentation, ShownView};

/// Why a request on the interface fails in a game that has none.
pub(super) const NO_INTERFACE: &str = "the game has no interface that tools read: its presentation gives \
                            none, or it runs without a window";

impl DevChannel {
    /// Answers `request`, which `incoming` makes on the interface, a page of a list taking at most
    /// `share` of time past its floor of visits.
    pub(super) fn interface(
        &self,
        reach: &mut Reach<'_, '_>,
        incoming: &Incoming,
        request: &interface::Request,
        share: Duration,
    ) -> Reply {
        if is_capture(incoming.request()) {
            return no_image(reach.windowed);
        }
        let act = request.told();
        if act.is_some() {
            reach.host.shell.acts(incoming.agent());
        }
        let reply = answer_interface(
            reach.presentation,
            request,
            incoming.session(),
            incoming.page(),
            within(share),
        );
        if let Some(act) = act
            && !matches!(reply, Reply::Failed { .. })
        {
            self.log(incoming, format_args!("{act} in the interface"));
        }
        reply
    }

    /// Asks uwui the wait on the presentation's interface that `incoming` makes, within `share` of
    /// time: refuses it on a target that the window does not draw, or without an interface;
    /// answers it when it is met now; holds it otherwise, until a check finds it met
    /// ([`DevChannel::check_interface`]), but past [`MAX_WAITS`] of its connection, where uwui lets
    /// it go at once and it is answered `BUSY`, as the journal's wait is.
    pub(super) fn wait_on_interface(
        &mut self,
        incoming: Incoming,
        presentation: &mut dyn Presentation,
        share: Duration,
    ) {
        let Request::Interface { request } = incoming.request() else {
            unreachable!("only the interface's waits are asked of uwui");
        };
        let interface::Request::Wait { target, .. } = request else {
            unreachable!("only the interface's waits are asked of uwui");
        };
        // The engine draws one target into its window, as a capture says: a wait on another
        // would never end.
        if TargetId(*target) != TargetId::MAIN {
            let message = format!(
                "the game's window draws target {} alone: target {target} shows nowhere",
                TargetId::MAIN.0
            );
            incoming.answer(failed(message));
            return;
        }
        let Some(ui) = presentation.ui() else {
            incoming.answer(failed(NO_INTERFACE));
            return;
        };
        let page = incoming.page();
        match uwui::agents::wait(ui, &mut self.elements, request, page, within(share)) {
            Ok(Waiting::Reply(reply)) => incoming.answer(Reply::Interface { reply }),
            Ok(Waiting::Held(wait)) if self.held_of(&incoming) >= MAX_WAITS => {
                self.elements.cancel(ui, wait);
                incoming.answer(Reply::from(busy()));
            }
            Ok(Waiting::Held(wait)) => self.on_elements.push((incoming, wait)),
            // A way of waiting that uwui gained and that the engine does not hold yet.
            Ok(_) => incoming.answer(Reply::from(Fault::new(
                Fault::NO_METHOD,
                "the engine does not hold this wait of the interface yet",
            ))),
            Err(fault) => incoming.answer(Reply::from(fault)),
        }
    }

    /// After a point of a frame where the presentation may have framed its interface, its
    /// extraction and its drawing (`Presentation::ui`): answers the waits on its elements that
    /// uwui finds met, within half the requests' budget parted among them, and those of them that
    /// their tools cancelled meanwhile `CANCELLED`; the other cancelled waits are answered at the
    /// tools' turn in the next frame. Reads nothing while none waits, and uwui reads
    /// nothing in a frame where no element changed, nor while the interface holds a change not
    /// framed yet, which a later point of the frame, or a later frame, frames.
    pub(crate) fn check_interface(&mut self, presentation: &mut dyn Presentation) {
        if self.on_elements.is_empty() {
            return;
        }
        let Some(ui) = presentation.ui() else {
            return;
        };
        let met = self.elements.check(ui, TargetId::MAIN).met;
        if met.is_empty() {
            return;
        }
        let share = REQUESTS_BUDGET / 2 / u32::try_from(met.len()).unwrap_or(u32::MAX);
        for met in met {
            let Some(at) = self
                .on_elements
                .iter()
                .position(|(_, wait)| *wait == met.wait)
            else {
                continue;
            };
            let (incoming, _) = self.on_elements.remove(at);
            // A wait changes nothing: cancelled, it is answered so, whatever it found.
            if incoming.cancelled() {
                incoming.cancel();
                continue;
            }
            let Request::Interface { request } = incoming.request() else {
                unreachable!("only the interface's waits are asked of uwui");
            };
            let reply = uwui::agents::met(ui, request, &met, incoming.page(), within(share));
            incoming.answer(reply.map_or_else(Reply::from, |reply| Reply::Interface { reply }));
        }
    }
}

/// What `presentation`'s interface answers to `request` of the agent of the session numbered
/// `agent`, as uwui answers its family
/// (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`),
/// a refusal as a failure; a capture, which waits for the frame's image, is not one of them.
pub(super) fn answer_interface(
    presentation: &mut dyn Presentation,
    request: &interface::Request,
    agent: u64,
    page: Page,
    time_up: impl FnMut() -> bool,
) -> Reply {
    let Some(ui) = presentation.ui() else {
        return failed(NO_INTERFACE);
    };
    match uwui::agents::answer(ui, request, agent, page, time_up) {
        Ok(Answer::Reply(reply)) => Reply::Interface { reply },
        Ok(Answer::Capture(_)) => unreachable!("a capture waits for the frame's image"),
        // An answer that uwui gained and that the engine does not carry yet.
        Ok(_) => Reply::from(Fault::new(
            Fault::NO_METHOD,
            "the engine does not carry this answer of the interface yet",
        )),
        Err(error) => Reply::from(error),
    }
}

/// The part of the window's image where the element at `path` of `ui` shows, or why it shows
/// nowhere: the engine draws one target into its window, `TargetId::MAIN`.
pub(super) fn shown_element(ui: Option<&Ui>, path: &str) -> Result<ShownView, String> {
    let ui = ui.ok_or(NO_INTERFACE)?;
    let shown = uwui::agents::shown(ui, path).map_err(|fault| fault.message)?;
    if shown.target != TargetId::MAIN {
        return Err(format!(
            "the element `{path}` stands on target {}, which the game's window does not draw",
            shown.target.0
        ));
    }
    Ok(ShownView {
        name: path.to_owned(),
        x: shown.x,
        y: shown.y,
        width: shown.width,
        height: shown.height,
    })
}
