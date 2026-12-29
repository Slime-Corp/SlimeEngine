//! The game's end of the development channel: a run started with a token answers the tools that
//! drive it, in each frame, between two steps (`docs/adr/0122-the-development-channel.md`,
//! `docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md`); one
//! where the person turned listening on answers the agents that the person allows
//! (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).

use std::collections::{HashMap, VecDeque};
use std::io::{IsTerminal as _, Write as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

use slime_channel::page::{Listing, Page, Pager, cut};
use slime_channel::{
    AGENTS_ENV_VAR, AGENTS_LISTEN, ANNOUNCEMENT, Agent, AgentLimit, Author, ComponentText,
    Decision, Door, Edit, EntitySummary, Event, Fault, GameState, GameTime, Grants, Incoming,
    Level, Listener, MAX_WAITS, Named, Reply, Request, TOKEN_ENV_VAR, Token, ViewSummary, actions,
    busy, in_rounds, interface, not_allowed, within,
};
use slime_gfx::{Gpu, Image, RenderTarget};
use slime_platform::KeyCode;
use slime_reflect::{Kind, Path, Registry, Value};
use slime_serialize::{Composer, Document, Mode};
use slime_sim::Control;
use slime_world::{Command, Entity, Identities, Name, PersistentId, SceneLibrary, World};
use uwui::agents::actions::{Asked, Offer, barred};
use uwui::agents::consent::Person;
use uwui::agents::{Answer, WaitId, Waiting, Waits};
use uwui::declaration::Actions;
use uwui::host::TargetId;
use uwui::tree::Ui;

use crate::context::AppHost;
use crate::editing::Rules;
use crate::game::{PickAnswer, PickSlot, Presentation, Reflected, ShownView};
use crate::log_lines;

/// How many frames the measurements of the frames' times cover.
const FRAMES_MEASURED: usize = 120;

/// How long a frame spends taking the tools' requests, past one of each connection: the
/// rest wait for the next frame, so that a busy agent does not drop the frames of a person who
/// plays. Estimated, a little over a tenth of a frame at 240 Hz
/// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
/// The requests that wait for a change of the simulation take as much again once it ran, past a
/// page's floor for each page asked ([`DevChannel::answer_waits`]); those that wait on the
/// interface, half as much for their replies at each of the two points where they are checked
/// ([`DevChannel::check_interface`]). What uwui reads to find them met is bounded by none: a
/// wait's first reading, which walks its target's elements, and a check, which reads what changed,
/// or walks the target whole once its marks passed their bound.
const REQUESTS_BUDGET: Duration = Duration::from_micros(500);

/// Whether the tool that started the game ended: its standard input, which the tool held, closed.
/// Set once and never cleared, as a termination signal is.
static TOOL_ENDED: AtomicBool = AtomicBool::new(false);

/// Whether the tool that started the game with a token ended, which stops the run as a termination
/// signal does ([`DevChannel::open`]).
pub(crate) fn tool_ended() -> bool {
    TOOL_ENDED.load(Ordering::Relaxed)
}

/// What an agent's key, capture or minimizing of the window is refused with while the prompt asks
/// the person.
const ASKS_PERSON: &str = "the program asks the person whether an agent may drive it: no agent's \
                           key nor capture is taken, nor the window minimized, until the person \
                           answered";

/// A run's development channel, open when the environment gave a token or the person turned
/// listening on.
pub(crate) struct DevChannel {
    listener: Listener,
    /// The prompt and the mark that the run shows the person.
    person: Person,
    /// Whether the person turned listening on: the door asks in a windowed run alone, and a grant
    /// welcomes its agent only once the presentation's interface shows the mark
    /// ([`DevChannel::tend_person`]).
    wanted: bool,
    /// Whether the run has a window, where the person is asked.
    windowed: bool,
    /// The captures asked for, which the next frame drawn answers.
    captures: Vec<Incoming>,
    /// The pickings asked for, each with where the presentation gives its answer
    /// ([`Presentation::pick`]): answered once it gives it, a frame or more later.
    picks: Vec<(Incoming, PickSlot)>,
    /// The steps asked for, each with the count of steps run that answers it: answered once the
    /// frames have run them.
    steps: Vec<(Incoming, u64)>,
    /// The keys that agents hold down, each with its session: let go once the session may no
    /// longer act, or closed ([`DevChannel::let_go`]).
    keys: Vec<(u64, KeyCode)>,
    /// The requests that change an editor's level or what it selects, asked for while the
    /// simulation said that they wait ([`Editing::edits_wait`](crate::Editing::edits_wait)), in
    /// their order: answered at the first frame at which it no longer does.
    edits: VecDeque<Incoming>,
    /// The steps that agents propose, each checked in a frame of its own at most, behind the edits
    /// and never before them ([`Editing::proposals_wait`](crate::Editing::proposals_wait)): the
    /// first is the next one checked, and what is left of its session goes behind the others'.
    proposals: VecDeque<Incoming>,
    /// When the first of `proposals` may be checked, once the simulation rests.
    proposal_due: Option<Instant>,
    /// The requests that wait for a change, a page of the journal from its end or a proposal's
    /// answer, with `wait`, which the simulation answers ([`Editing::wait`](crate::Editing::wait)):
    /// asked again once each frame's simulation ran ([`DevChannel::answer_waits`]), and not counted
    /// in [`DevChannel::waiting`], so that a run at rest runs no frame for them. A cancel, or a
    /// connection that closes, wakes the run, whose next frame answers it.
    waits: Vec<Incoming>,
    /// The waits on the elements of the presentation's interface, `interface/wait`, which uwui
    /// holds, each on the window's target: checked after each point of a frame where the
    /// presentation may frame its interface ([`DevChannel::check_interface`]), and, as `waits`,
    /// not counted in [`DevChannel::waiting`]
    /// (`docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`).
    elements: Waits,
    /// The requests of the waits that `elements` holds, each with its name there, in the order
    /// that they came.
    on_elements: Vec<(Incoming, WaitId)>,
    /// The time between the starts of the last frames.
    frames: VecDeque<Duration>,
    /// How game time stood as the last frame's end published it, while a connection subscribed.
    published: Option<GameTime>,
    /// The listener's count of subscriptions started, as the last publication found it.
    subscriptions: u64,
}

/// The grants that the person gave agents on `program`, kept in the user's state directory,
/// `<program>/agent-grants.kdl`; for the run alone where it has none, or where they cannot be read,
/// which the log says.
fn grants_of(program: &str) -> Grants {
    let Some(directory) = slime_files::state_directory() else {
        tracing::warn!("no state directory: the grants of agents last this run");
        return Grants::for_the_run();
    };
    let path = directory.join(program).join("agent-grants.kdl");
    Grants::open(path).unwrap_or_else(|error| {
        tracing::warn!(%error, "the grants of agents are not read, and last this run");
        Grants::for_the_run()
    })
}

/// Ends the run once the game's standard input closes: the tool that started it with a token holds a
/// pipe there (`slime_channel::launch`), which closes as the tool ends, crashed or not, so that no
/// game outlives it. A terminal is left alone, which a person ends the game from, and from which a
/// game run in the background would be stopped as it reads. What is read is let go, and an input
/// that is empty or missing, as `/dev/null`, ends the run at once.
fn watch_standard_input() {
    if std::io::stdin().is_terminal() {
        return;
    }
    let watching = std::thread::Builder::new()
        .name("slime dev channel input".to_owned())
        .spawn(|| {
            // `copy` reads again when a signal interrupts a read.
            let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
            tracing::info!("the tool that started the game ended: the run stops");
            TOOL_ENDED.store(true, Ordering::Relaxed);
            crate::runs::stop_all();
        });
    if let Err(error) = watching {
        tracing::warn!(%error, "the game cannot watch for the end of the tool that started it");
    }
}

impl DevChannel {
    /// Listens when the environment gives a token ([`TOKEN_ENV_VAR`]), or when the person turned
    /// listening on as the program starts (`UWUI_AGENTS=listen`, [`AGENTS_ENV_VAR`]); `None`
    /// otherwise, or when it cannot listen, which the log says. With a token, it writes where it
    /// listens on the standard output, and ends the run as that output's tool ends. Each request
    /// that comes wakes the run through `waker`. A run without a window, `windowed` false, asks
    /// no one.
    pub(crate) fn open(waker: crate::Waker, windowed: bool) -> Option<Self> {
        let token = match std::env::var(TOKEN_ENV_VAR)
            .ok()
            .map(|text| text.parse::<Token>())
        {
            None => None,
            Some(Ok(token)) => Some(token),
            Some(Err(error)) => {
                tracing::error!("the development channel does not listen: {error}");
                return None;
            }
        };
        let listen = std::env::var(AGENTS_ENV_VAR).is_ok_and(|value| value == AGENTS_LISTEN);
        if token.is_none() && !listen {
            return None;
        }
        Self::listen(token, listen, windowed, waker)
    }

    /// Listens for the agents that the person allows, as the program asks while it runs
    /// ([`Context::listen_for_agents`](crate::Context::listen_for_agents)), in a run with a
    /// window where `windowed`.
    pub(crate) fn open_for_the_person(waker: crate::Waker, windowed: bool) -> Option<Self> {
        Self::listen(None, true, windowed, waker)
    }

    /// Listens for the tool that gave `token`, and for the agents that the person allows where
    /// `asks` in a run with a window, `windowed`; its grants kept in the user's state directory,
    /// `<program>/agent-grants.kdl`, which welcome no agent before the interface shows the mark.
    fn listen(
        token: Option<Token>,
        asks: bool,
        windowed: bool,
        waker: crate::Waker,
    ) -> Option<Self> {
        let program = std::env::current_exe()
            .ok()
            .and_then(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let grants = grants_of(&program);
        let announce = token.is_some();
        let door = if asks && windowed {
            Door::asking()
        } else {
            Door::closed()
        };
        let listener = match Listener::open(token, door, grants, &program, move || waker.wake()) {
            Ok(listener) => listener,
            Err(error) => {
                tracing::error!(%error, "the development channel cannot listen");
                return None;
            }
        };
        crate::log_lines::keep_from_now();
        let address = listener.address();
        if announce {
            let mut stdout = std::io::stdout().lock();
            // Whoever started the game reads it there; a closed output only leaves it unread.
            let _ = writeln!(stdout, "{ANNOUNCEMENT}{address}").and_then(|()| stdout.flush());
            watch_standard_input();
        }
        if asks && !windowed {
            tracing::warn!(
                "the run has no window to ask the person on: it listens to no agent but the tool \
                 that started it"
            );
        }
        tracing::info!(%address, asks = asks && windowed, "the development channel listens");
        let mut channel = Self::listening_with(listener, program);
        channel.wanted = asks;
        channel.windowed = windowed;
        Some(channel)
    }

    /// Asks the person about the agents that come from now on, once the run can, or asks no one:
    /// the program turned listening on or off. The agents attached stay.
    pub(crate) fn set_listening(&mut self, listen: bool) {
        self.wanted = listen;
        self.listener.set_asks(listen && self.windowed);
    }

    /// Whether the person turned listening on, in a run with a window, where the person is asked.
    pub(crate) fn listening(&self) -> bool {
        self.wanted && self.windowed
    }

    /// The channel of `listener`, of the program `program`, which holds nothing yet. Unlike
    /// [`DevChannel::open`], it neither writes where it listens nor watches the standard input,
    /// whose end stops every run of the process.
    pub(crate) fn listening_with(listener: Listener, program: String) -> Self {
        Self {
            listener,
            person: Person::new(program),
            wanted: false,
            windowed: true,
            captures: Vec::new(),
            edits: VecDeque::new(),
            proposals: VecDeque::new(),
            proposal_due: None,
            waits: Vec::new(),
            elements: Waits::default(),
            on_elements: Vec::new(),
            picks: Vec::new(),
            steps: Vec::new(),
            keys: Vec::new(),
            frames: VecDeque::new(),
            published: None,
            subscriptions: 0,
        }
    }

    /// Between two steps, once the commands of a frame that represents `real` time are applied,
    /// after `frames` frames: answers the steps that ran, drops what waits for the frame and its
    /// tool cancelled, answering it so, answers the pickings that came and the edits that waited
    /// and no longer do, then takes the requests that arrived, one of each connection in turn,
    /// until a budget of time passed, the rest left for the next frame ([`DevChannel::waiting`]);
    /// each changes the host as a command may. A key pressed and a step are the next frame's; a
    /// step is answered once the frames have run every step asked for, so that what the tool asks
    /// next comes after them; a capture waits for the frame's image ([`DevChannel::capture`]), a
    /// picking for the answer that the presentation gives a frame or more later
    /// ([`Presentation::pick`]), a request that waits for a change of the simulation for it
    /// ([`DevChannel::answer_waits`]), and one that waits on the interface for its frame
    /// ([`DevChannel::check_interface`]); the waits that their tools cancelled are answered so
    /// first;
    /// `windowed` says whether the run has one. A save and a load are `rules`'
    /// ([`Simulation::save`]); the views that the last frame drew, and their settings,
    /// `presentation`'s ([`Presentation::views`]).
    pub(crate) fn answer(
        &mut self,
        host: &mut AppHost,
        rules: &mut Rules<'_>,
        presentation: &mut dyn Presentation,
        frames: u64,
        real: Duration,
        windowed: bool,
    ) {
        self.tend_person(host, rules, presentation);
        self.let_go(host);
        rules.sessions(&|session| self.listener.level(session).is_some());
        let views = presentation.views();
        self.frames.push_back(real);
        if self.frames.len() > FRAMES_MEASURED {
            self.frames.pop_front();
        }
        let (run, asked) = (
            host.sim.control().time().game().steps(),
            host.sim.control().steps_asked(),
        );
        self.tell_steps(run, asked == 0);
        // What waits and changed nothing yet, and its tool cancelled.
        for (incoming, _) in self
            .picks
            .extract_if(.., |(incoming, _)| incoming.cancelled())
        {
            incoming.cancel();
        }
        for incoming in self
            .captures
            .extract_if(.., |incoming| incoming.cancelled())
        {
            incoming.cancel();
        }
        for line in [&mut self.edits, &mut self.proposals] {
            let mut waiting: Vec<_> = line.drain(..).collect();
            for incoming in waiting.extract_if(.., |incoming| incoming.cancelled()) {
                incoming.cancel();
            }
            *line = waiting.into();
        }
        // The waits cancelled, answered so in the frame that the cancel wakes, and uwui's let go.
        // A cancelled wait counts no more as it waits for this ([`DevChannel::held_of`]).
        for incoming in self.waits.extract_if(.., |incoming| incoming.cancelled()) {
            incoming.cancel();
        }
        let cancelled: Vec<_> = self
            .on_elements
            .extract_if(.., |(incoming, _)| incoming.cancelled())
            .collect();
        if !cancelled.is_empty() {
            let mut ui = presentation.ui();
            for (incoming, wait) in cancelled {
                if let Some(ui) = ui.as_deref_mut() {
                    self.elements.cancel(ui, wait);
                }
                incoming.cancel();
            }
        }
        let mut waiting = Vec::new();
        for (incoming, slot) in self.picks.drain(..) {
            // Counted before the answer is looked for: once the presentation let go of it, no
            // answer can come after.
            let alone = Arc::strong_count(&slot) == 1;
            let answer = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
            match answer {
                Some(entity) => incoming.answer(picked(host.sim.world(), entity)),
                // The presentation dropped it: no answer comes.
                None if alone => incoming.answer(failed(
                    "the game gave no answer: its GPU device was lost, or the view went away",
                )),
                None => waiting.push((incoming, slot)),
            }
        }
        self.picks = waiting;
        // The edits that waited, in their order, once they no longer do.
        while !rules.edits_wait()
            && let Some(incoming) = self.edits.pop_front()
        {
            let reply = self.reply(
                host,
                rules,
                presentation,
                &views,
                frames,
                &incoming,
                windowed,
                REQUESTS_BUDGET,
            );
            incoming.answer(reply);
        }
        in_rounds(
            self,
            REQUESTS_BUDGET,
            |channel| channel.listener.round(),
            |channel, incoming, share| {
                channel.take(
                    incoming,
                    host,
                    rules,
                    presentation,
                    &views,
                    frames,
                    windowed,
                    share,
                );
            },
        );
        if let Some(incoming) = self.next_proposal(rules, host) {
            let reply = self.reply(
                host,
                rules,
                presentation,
                &views,
                frames,
                &incoming,
                windowed,
                REQUESTS_BUDGET,
            );
            incoming.answer(reply);
            // The next one runs in a frame of its own, once the simulation takes it.
            if !self.proposals.is_empty() {
                let next = rules.proposals_wait().unwrap_or_else(Instant::now);
                self.proposal_due = Some(next);
                host.context().request_frame_at(next);
            }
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
            self.proposal_due = Some(until);
            host.context().request_frame_at(until);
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

    /// Answers the steps asked for that have all run, `run` being the count of those run, and the
    /// others too once game time ran again, `dropped`, which dropped them.
    fn tell_steps(&mut self, run: u64, dropped: bool) {
        for (incoming, until) in std::mem::take(&mut self.steps) {
            if run >= until {
                incoming.answer(Reply::Done);
            } else if dropped {
                incoming.answer(failed(
                    "game time runs again: the steps not run yet were dropped",
                ));
            } else {
                self.steps.push((incoming, until));
            }
        }
    }

    /// Lets go what the sessions that may no longer act, lowered by the person, detached or gone,
    /// still do: the edits that wait are refused, the keys that they hold down come up, and the
    /// steps that they asked for and that have not run are dropped, those of the others kept
    /// (`docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md`).
    fn let_go(&mut self, host: &mut AppHost) {
        let listener = &self.listener;
        let acts = |session| {
            listener
                .level(session)
                .is_some_and(|level| level >= Level::Act)
        };
        // An edit that asks to look alone, a proposal, waits as those that act.
        let allowed = |incoming: &Incoming| {
            listener
                .level(incoming.session())
                .is_some_and(|level| level >= incoming.request().asks())
        };
        let refuse = |incoming: Incoming| {
            let refused = not_allowed(incoming.request().asks(), incoming.level());
            incoming.answer(Reply::from(refused));
        };
        // One that its tool cancelled is answered as such, by the tick.
        for line in [&mut self.edits, &mut self.proposals] {
            for incoming in std::mem::take(line) {
                if incoming.cancelled() || allowed(&incoming) {
                    line.push_back(incoming);
                } else {
                    refuse(incoming);
                }
            }
        }
        let let_go: Vec<_> = self
            .keys
            .extract_if(.., |(session, _)| !acts(*session))
            .collect();
        for (_, key) in let_go {
            // Another session may hold the same key.
            if !self.keys.iter().any(|(_, held)| *held == key) {
                host.hold(key, false);
            }
        }
        if self
            .steps
            .iter()
            .all(|(incoming, _)| acts(incoming.session()))
        {
            return;
        }
        // The steps run in the order that they were asked: each request's are the last `steps`
        // before its count, and those after it come sooner by what it drops.
        let run = host.sim.control().time().game().steps();
        let mut dropped = 0;
        for (incoming, until) in std::mem::take(&mut self.steps) {
            let until = until.saturating_sub(dropped);
            let Request::Step { steps } = *incoming.request() else {
                unreachable!("only steps wait for steps");
            };
            if until <= run || acts(incoming.session()) {
                self.steps.push((incoming, until));
            } else {
                dropped += (until - run).min(u64::from(steps));
                refuse(incoming);
            }
        }
        let dropped = u32::try_from(dropped).unwrap_or(u32::MAX);
        host.sim.drop_steps(dropped);
    }

    /// Shows the prompt and the mark on the presentation's interface, gives the listener the
    /// person's answers, and asks the system for the person's attention as a prompt opens. While
    /// the interface does not show, as before its first frame, the hellos wait, and a grant lets
    /// no agent in, which no mark would name.
    fn tend_person(
        &mut self,
        host: &mut AppHost,
        rules: &mut Rules<'_>,
        presentation: &mut dyn Presentation,
    ) {
        let ui = if self.windowed {
            presentation.ui()
        } else {
            None
        };
        self.listener.set_marked(ui.is_some());
        let Some(ui) = ui else {
            return;
        };
        for decision in self.person.decisions(ui) {
            let Some(agent) = self.listener.decide(decision) else {
                continue;
            };
            let names = |agent: &Agent| (agent.agent.name.clone(), agent.client.name.clone());
            let others = self.listener.attached().into_iter().filter(|each| {
                each.agent.session != agent.session && names(&each.agent) == names(&agent)
            });
            if let Some(limit) = taken_away(decision, others.map(|each| each.level).max()) {
                rules.limit_agent(&agent.agent, &agent.client, limit);
            }
        }
        let asked = self.listener.asked();
        let attached = self.listener.attached();
        let opened = self
            .person
            .show(ui, &[TargetId::MAIN], asked.as_ref(), &attached);
        if opened.is_some()
            && let Some(window) = host.shell.window()
        {
            window.request_attention();
        }
    }

    /// Takes `incoming`, a request that a tool made: answers it, or keeps it until what it waits
    /// for comes, as [`DevChannel::answer`] says. A page of a list takes at most `share` of time,
    /// past its floor of visits.
    #[expect(
        clippy::too_many_arguments,
        reason = "what a request reaches: the host, the game's two halves, and the frame's views"
    )]
    fn take(
        &mut self,
        incoming: Incoming,
        host: &mut AppHost,
        rules: &mut Rules<'_>,
        presentation: &mut dyn Presentation,
        views: &[ShownView],
        frames: u64,
        windowed: bool,
        share: Duration,
    ) {
        if matches!(
            incoming.request(),
            Request::Edit {
                edit: Edit::Propose { .. }
            }
        ) {
            self.proposals.push_back(incoming);
            return;
        }
        // An edit waits while the simulation says so, and behind those that wait already.
        if changes_an_editor(incoming.request()) && (rules.edits_wait() || !self.edits.is_empty()) {
            self.edits.push_back(incoming);
            return;
        }
        if let Request::Edit { edit } = incoming.request()
            && waits(edit)
        {
            self.wait(incoming, rules, share);
            return;
        }
        if matches!(
            incoming.request(),
            Request::Interface {
                request: interface::Request::Wait { .. }
            }
        ) {
            self.wait_on_interface(incoming, presentation, share);
            return;
        }
        if is_capture(incoming.request()) && windowed {
            // No agent takes anything of the window while the person is asked (ADR-0333).
            if asks_person(presentation) {
                incoming.answer(failed(ASKS_PERSON));
            } else {
                self.captures.push(incoming);
            }
            return;
        }
        if let Request::Pick { view, x, y } = incoming.request() {
            match pick(presentation, views, view, (*x, *y), windowed) {
                Ok(slot) => self.picks.push((incoming, slot)),
                Err(message) => incoming.answer(failed(message)),
            }
            return;
        }
        let reply = self.reply(
            host,
            rules,
            presentation,
            views,
            frames,
            &incoming,
            windowed,
            share,
        );
        if matches!(incoming.request(), Request::Step { .. }) && reply == Reply::Done {
            let control = host.sim.control();
            let until = control.time().game().steps() + u64::from(control.steps_asked());
            self.steps.push((incoming, until));
        } else {
            incoming.answer(reply);
        }
    }

    /// Asks `rules` the request that waits, `incoming`, within `share` of time: answers it,
    /// or holds it while it waits, past [`MAX_WAITS`] of its connection answering it `BUSY`. A
    /// wait cancelled frees its place at once; the tools' turn in the next frame answers it so, or
    /// [`DevChannel::answer_waits`] before it asks it again.
    fn wait(&mut self, incoming: Incoming, rules: &Rules<'_>, share: Duration) {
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

    /// Asks uwui the wait on the presentation's interface that `incoming` makes, within `share` of
    /// time: refuses it on a target that the window does not draw, or without an interface;
    /// answers it when it is met now; holds it otherwise, until a check finds it met
    /// ([`DevChannel::check_interface`]), but past [`MAX_WAITS`] of its connection, where uwui lets
    /// it go at once and it is answered `BUSY`, as the journal's wait is.
    fn wait_on_interface(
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

    /// As the run stops, before `presentation` stops: lets go the waits that uwui holds on its
    /// interface, and the readers of meaning that they hold there; the requests that wait, of both
    /// kinds, are dropped, which answers each that the game has stopped, as every request that the
    /// run holds as it ends.
    pub(crate) fn stop(&mut self, presentation: &mut dyn Presentation) {
        self.elements.clear(presentation.ui());
        self.waits.clear();
        self.on_elements.clear();
    }

    /// How many requests that wait the connection of `incoming` holds, of both kinds, but those
    /// that their tools cancelled, which their next turn answers so: what [`MAX_WAITS`]
    /// bounds.
    fn held_of(&self, incoming: &Incoming) -> usize {
        self.waits
            .iter()
            .chain(self.on_elements.iter().map(|(held, _)| held))
            .filter(|held| held.same_connection(incoming) && !held.cancelled())
            .count()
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
        let mut asked: Vec<(&Edit, slime_channel::page::Page, Option<Reply>)> = Vec::new();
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

    /// At the end of a frame, after its presentation: tells each connection subscribed to
    /// `play/time` how game time stands in `control`, when it changed since the last frame, or when a
    /// subscription started since, whose first value it is; builds nothing while no connection
    /// subscribed. At the end, so that what changed it in the frame, a request, the game's input,
    /// its presentation that lets go of game time, is told without a frame more
    /// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
    pub(crate) fn publish(&mut self, control: &slime_sim::Control) {
        // The count of subscriptions read before whether one wants the event: a subscription
        // counted in it is counted in what `wants` reads.
        let subscriptions = self.listener.subscriptions();
        if !self.listener.wants(Event::TIME) {
            self.published = None;
            return;
        }
        let time = GameTime {
            paused: control.paused(),
            speed: control.speed(),
            held: control.held(),
        };
        if self.published != Some(time) || self.subscriptions != subscriptions {
            self.listener.publish(&Event::Time(time));
            self.published = Some(time);
            self.subscriptions = subscriptions;
        }
    }

    /// Whether a capture waits for this frame's image.
    pub(crate) fn wants_capture(&self) -> bool {
        !self.captures.is_empty()
    }

    /// Whether what a tool asked waits for the next frame: a capture, the steps asked for, a
    /// picking that the presentation answers a frame or more later, an edit that waits for the
    /// rules, a proposal once the simulation's rest is over, for which a hidden window runs no frame
    /// otherwise, or a request that the last frame's budget left; not a request that waits for a
    /// change, which only a frame that runs for something else can bring.
    pub(crate) fn waiting(&self) -> bool {
        !self.captures.is_empty()
            || !self.steps.is_empty()
            || !self.picks.is_empty()
            || !self.edits.is_empty()
            || !self.proposals.is_empty()
                && self.proposal_due.is_some_and(|due| due <= Instant::now())
            || self.listener.waiting()
    }

    /// Answers the captures that wait with `target`, the frame's image, drawn and not yet shown, or
    /// with the part of it that one of `views` draws, or that an element of `ui` shows in; refuses
    /// them while the prompt asks the person. The image holds neither the prompt nor the mark,
    /// drawn over it afterwards (`crate::app::Frames::draw_person`).
    pub(crate) fn capture(
        &mut self,
        gpu: &Gpu,
        target: &RenderTarget,
        views: &[ShownView],
        ui: Option<&Ui>,
    ) {
        if ui.is_some_and(|ui| ui.asks_person(TargetId::MAIN)) {
            for incoming in self.captures.drain(..) {
                incoming.answer(failed(ASKS_PERSON));
            }
            return;
        }
        let image = gpu.read_render_target(target);
        // The whole image, shared by every capture of it.
        let mut whole: Option<Arc<Vec<u8>>> = None;
        for incoming in self.captures.drain(..) {
            let image = match &image {
                Ok(image) => image,
                Err(error) => {
                    incoming.answer(failed(error));
                    continue;
                }
            };
            let part = match incoming.request() {
                Request::Capture { view } if view.is_empty() => {
                    let reply = Reply::Image {
                        width: image.width,
                        height: image.height,
                    };
                    let pixels = whole.get_or_insert_with(|| Arc::new(image.pixels.clone()));
                    incoming.answer_with(reply, Arc::clone(pixels));
                    continue;
                }
                Request::Capture { view } => views
                    .iter()
                    .find(|shown| shown.name == *view)
                    .cloned()
                    .ok_or_else(|| no_view(view, views)),
                Request::Interface {
                    request: interface::Request::CaptureElement { element },
                } => shown_element(ui, element),
                _ => unreachable!("only captures wait for the frame's image"),
            };
            let reply = part.and_then(|part| {
                cropped(image, &part).ok_or_else(|| {
                    format!(
                        "`{}` lies outside the image, of {} × {} pixels",
                        part.name, image.width, image.height
                    )
                })
            });
            match reply {
                Ok((width, height, pixels)) => {
                    let reply = match incoming.request() {
                        Request::Interface { .. } => Reply::Interface {
                            reply: interface::Reply::Image { width, height },
                        },
                        _ => Reply::Image { width, height },
                    };
                    incoming.answer_with(reply, Arc::new(pixels));
                }
                Err(message) => incoming.answer(failed(message)),
            }
        }
    }

    /// The reply to `incoming`'s request, a page of a list taking at most `share` of time past its
    /// floor of visits.
    #[expect(
        clippy::too_many_arguments,
        reason = "what the requests reach: the host, the game's two halves, and the frame's views"
    )]
    fn reply(
        &mut self,
        host: &mut AppHost,
        rules: &mut Rules<'_>,
        presentation: &mut dyn Presentation,
        views: &[ShownView],
        frames: u64,
        incoming: &Incoming,
        windowed: bool,
        share: Duration,
    ) -> Reply {
        let request = incoming.request();
        let control = host.sim.control_mut();
        if asks_a_frame(request) {
            // As a wake, which a hidden window heeds too.
            control.waker().wake();
        }
        // While the person is asked, no agent changes what they look at, whichever way it asks; the
        // editor goes on driving the game that it plays, for the person.
        if (changes_an_editor(request) || changes_the_world(request))
            && !incoming.for_the_person()
            && asks_person(presentation)
        {
            return failed(ASKS_PERSON);
        }
        match request {
            Request::State => Reply::State {
                state: self.state(host, presentation, views, frames),
            },
            Request::Pause => {
                control.pause();
                Reply::Done
            }
            Request::Resume => {
                control.resume();
                // Told at once: paused again in this frame, game time counts the steps asked next
                // from where it stands, before those that wait here.
                let run = control.time().game().steps();
                self.tell_steps(run, true);
                Reply::Done
            }
            Request::Step { steps } => {
                if !control.paused() {
                    return failed("game time runs: pause it first");
                }
                if control.steps_asked().checked_add(*steps).is_none() {
                    return failed("more steps than game time counts are asked already");
                }
                control.ask_steps(*steps);
                Reply::Done
            }
            Request::Speed { speed } => {
                let speeds = Control::SPEEDS;
                if !speeds.contains(speed) {
                    return failed(format!(
                        "{speed} is no speed: a number from {} to {} is",
                        speeds.start(),
                        speeds.end()
                    ));
                }
                control.set_speed(*speed);
                Reply::Done
            }
            Request::Stop => {
                control.request_exit();
                Reply::Done
            }
            // It would hide the question from the person.
            Request::Minimize if asks_person(presentation) => failed(ASKS_PERSON),
            Request::Minimize => match host.shell.window() {
                Some(window) => {
                    window.minimize();
                    Reply::Done
                }
                None => failed("the game runs without a window"),
            },
            // The editor's alone, which plays the game: an agent would limit another.
            Request::LimitAgent { .. } if !incoming.for_the_person() => {
                failed("what an agent may do is the person's to say, at the game's mark")
            }
            Request::LimitAgent { agent, client, to } => {
                let (agent, client) = (Named::new(agent, ""), Named::new(client, ""));
                match to {
                    AgentLimit::LookOnly => self.listener.look_only(&agent, &client),
                    AgentLimit::Detached => self.listener.detach_agent(&agent, &client),
                }
                Reply::Done
            }
            Request::Entities {
                filter,
                cursor,
                limit,
                bytes,
            } => entities(
                host.sim.world(),
                filter,
                cursor.as_deref(),
                incoming.page().within(*limit, *bytes),
                within(share),
            )
            .unwrap_or_else(Reply::from),
            Request::Entity { entity } => {
                entity_text(host.sim.world(), entity).unwrap_or_else(failed)
            }
            Request::SetProperty {
                entity,
                component,
                path,
                value,
            } => {
                let set = set_property(
                    rules,
                    &mut host.sim,
                    &author(incoming),
                    entity,
                    component,
                    path,
                    value,
                );
                if set.is_ok() {
                    self.log(
                        incoming,
                        format_args!("set `{path}` of `{component}` of {entity:?}"),
                    );
                }
                set.map_or_else(failed, |()| Reply::Done)
            }
            Request::Press { .. } if asks_person(presentation) => failed(ASKS_PERSON),
            Request::Press { key } | Request::Release { key } => {
                let Some(code) = KeyCode::from_name(key) else {
                    return failed(format!(
                        "no key `{key}`: keys are named by their position, `KeyW`, `Escape`"
                    ));
                };
                let down = matches!(request, Request::Press { .. });
                let held = (incoming.session(), code);
                self.keys.retain(|key| *key != held);
                if down {
                    self.keys.push(held);
                }
                // Another session may hold the same key.
                if down || !self.keys.iter().any(|(_, key)| *key == code) {
                    host.hold(code, down);
                }
                Reply::Done
            }
            Request::Report { name } => {
                report(presentation, name).map_or_else(failed, |text| Reply::Report { text })
            }
            Request::SetViewSettings { view, path, value } => {
                set_view_settings(host.sim.world(), presentation, views, view, path, value)
                    .map_or_else(failed, |()| Reply::Done)
            }
            Request::Capture { .. }
            | Request::Interface {
                request: interface::Request::CaptureElement { .. },
            } => {
                debug_assert!(!windowed, "a windowed run's capture waits for its image");
                failed("a run without a window shows no image")
            }
            Request::Interface { request } => {
                let act = request.told();
                if act.is_some() {
                    host.shell.acts(incoming.agent());
                }
                let reply = answer_interface(
                    presentation,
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
            Request::Actions { request } => {
                let act = request.told();
                if act.is_some() {
                    host.shell.acts(incoming.agent());
                }
                let reply = answer_actions(
                    host.sim.world_mut(),
                    rules,
                    presentation,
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
            Request::Pick { .. } => unreachable!("`answer` asks the presentation to pick"),
            Request::Logs {
                after,
                limit,
                bytes,
            } => {
                let (lines, partial) =
                    log_lines::page(*after, incoming.page().within(*limit, *bytes));
                Reply::Logs { lines, partial }
            }
            Request::Save { file } => rules
                .save(host.sim.world(), std::path::Path::new(file))
                .map_or_else(
                    |error| failed(crate::error_chain(&*error)),
                    |()| Reply::Done,
                ),
            Request::Load { file } => {
                let file = std::path::Path::new(file);
                match host.sim.load(rules.simulation(), file) {
                    Ok(()) => {
                        self.log(incoming, format_args!("loaded a save into the world"));
                        Reply::Done
                    }
                    Err(error) => failed(crate::error_chain(&*error)),
                }
            }
            Request::Edit { edit } => {
                let reply = rules
                    .edit(
                        host.sim.world_mut(),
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
            Request::Apply { commands } => {
                let (applied, reply) = apply(&mut host.sim, rules, &author(incoming), commands);
                if applied > 0 {
                    self.log(
                        incoming,
                        format_args!("applied {applied} commands to the world"),
                    );
                }
                reply
            }
        }
    }

    /// Says in the engine's log what the agent of `incoming` did, once it is done: a change to the
    /// world or an act on the interface, by what it reached and never by the values or the text
    /// that it gave, as the log is read by every agent. The log says less of the tool that drives
    /// the program for the person, as an editor its played game ([`Incoming::for_the_person`]): at
    /// the level `DEBUG`.
    fn log(&self, incoming: &Incoming, what: std::fmt::Arguments<'_>) {
        let agent = incoming.agent();
        let session = agent.session;
        // Escaped, as the channel logs them: what an agent says it is must not make lines of the log.
        let (agent, client) = (agent.agent.to_string(), agent.client.to_string());
        if incoming.for_the_person() {
            tracing::debug!(?agent, session, "the tool that drives the program {what}");
        } else {
            tracing::info!(?agent, ?client, session, "an agent {what}");
        }
    }

    /// The game's state between two steps, after `frames` frames, the last of which drew
    /// `views`, whose settings `presentation` gives.
    fn state(
        &self,
        host: &AppHost,
        presentation: &dyn Presentation,
        views: &[ShownView],
        frames: u64,
    ) -> GameState {
        let control = host.sim.control();
        let (real, game) = (control.time().real(), control.time().game());
        let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
        let measured = self.frames.len().max(1) as f64;
        GameState {
            frame: frames,
            paused: control.paused(),
            held: control.held(),
            speed: control.speed(),
            steps: game.steps(),
            game_seconds: game.elapsed().as_secs_f64(),
            real_seconds: real.elapsed().as_secs_f64(),
            frame_ms: self.frames.iter().copied().map(milliseconds).sum::<f64>() / measured,
            longest_frame_ms: self
                .frames
                .iter()
                .copied()
                .map(milliseconds)
                .fold(0.0, f64::max),
            entities: host.sim.world().len() as u64,
            views: views
                .iter()
                .map(|shown| ViewSummary {
                    name: shown.name.clone(),
                    settings: presentation
                        .view_settings(&shown.name)
                        .map(|settings| reflected_text(&settings))
                        .unwrap_or_default(),
                })
                .collect(),
            reports: presentation
                .reports()
                .into_iter()
                .map(|(name, _)| name)
                .collect(),
        }
    }
}

/// What `decision` of the person's takes away from its agent in the played game, where its names
/// are all that is known of it; none for one that gives it to act. An agent refused, or let in to
/// look, may hold a pass from a session before. `others` is the widest level of the other sessions
/// of its names that stay attached: what the person answered to a newcomer takes nothing from them.
fn taken_away(decision: Decision, others: Option<Level>) -> Option<AgentLimit> {
    match decision {
        Decision::LookOnly(_) => Some(AgentLimit::LookOnly),
        Decision::Detach(_) | Decision::Forget(_) => Some(AgentLimit::Detached),
        Decision::AllowOnce(_, Level::Look) | Decision::AllowAlways(_, Level::Look)
            if others <= Some(Level::Look) =>
        {
            Some(AgentLimit::LookOnly)
        }
        Decision::Refuse(_) if others.is_none() => Some(AgentLimit::Detached),
        _ => None,
    }
}

/// `reply`, an editor's, as `agent`, of `level`, gets it: the token of the game that the editor
/// plays becomes the pass that lets that agent alone, by its names, in there at its level, so that
/// the game gives it no more than the editor does. The agent learns nothing that would let it in as
/// the editor.
fn passed(reply: Reply, agent: &Agent, level: Level) -> Reply {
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

/// The author of what `incoming` changes: its agent.
fn author(incoming: &Incoming) -> Author {
    Author::Agent(incoming.agent().clone())
}

/// What `edit` does to an editor, as the log says it: none when it only reads.
fn edited(edit: &Edit) -> Option<String> {
    Some(match edit {
        Edit::Step { commands, .. } => format!("made a step of {} commands", commands.len()),
        Edit::Undo => "undid a step".to_owned(),
        Edit::Redo => "did a step again".to_owned(),
        Edit::Select { selection } => format!("selected {} entities", selection.len()),
        Edit::Write => "wrote the level".to_owned(),
        Edit::Propose { commands, .. } => {
            format!("proposed a step of {} commands", commands.len())
        }
        Edit::History | Edit::Journal { .. } | Edit::Played | Edit::Proposal { .. } => return None,
    })
}

/// Whether `edit` waits for a change rather than being answered at once: a page of the journal or a
/// proposal with `wait`, which [`Editing::wait`](crate::Editing::wait) answers.
fn waits(edit: &Edit) -> bool {
    matches!(
        edit,
        Edit::Journal { wait: true, .. } | Edit::Proposal { wait: true, .. }
    )
}

/// The reply of what [`Editing::wait`](crate::Editing::wait) answered: none while it waits, a
/// refusal saying why it cannot answer.
fn waited(answered: Result<Option<Reply>, crate::AppError>) -> Option<Reply> {
    answered.unwrap_or_else(|error| Some(failed(crate::error_chain(&*error))))
}

/// Whether the prompt asks the person on the window's interface.
fn asks_person(presentation: &mut dyn Presentation) -> bool {
    presentation
        .ui()
        .is_some_and(|ui| ui.asks_person(TargetId::MAIN))
}

/// The reply that says why the game refused a request.
fn failed(why: impl ToString) -> Reply {
    Reply::refused(why.to_string())
}

/// Why a request that names `view` fails when the frame drew `views`, none of which is named so.
fn no_view(view: &str, views: &[ShownView]) -> String {
    format!(
        "the frame draws no view `{view}`: it draws {}",
        named(views)
    )
}

/// The names of `views`, as a message gives them.
fn named(views: &[ShownView]) -> String {
    let names: Vec<&str> = views.iter().map(|shown| shown.name.as_str()).collect();
    if names.is_empty() {
        "none by name".to_owned()
    } else {
        format!("`{}`", names.join("`, `"))
    }
}

/// `reflected` as a document in the engine's notation.
fn reflected_text(reflected: &Reflected) -> String {
    let mut composer = Composer::new(&reflected.registry);
    composer
        .put(&[], &reflected.ty, &reflected.value)
        .and_then(|()| composer.finish())
        .unwrap_or_else(|error| format!("# cannot be written: {error}"))
}

/// The report of `presentation`'s named `name`, as a document in the engine's notation.
fn report(presentation: &dyn Presentation, name: &str) -> Result<String, String> {
    let reports = presentation.reports();
    match reports.iter().find(|(named, _)| named == name) {
        Some((_, report)) => Ok(reflected_text(report)),
        None => {
            let names: Vec<&str> = reports.iter().map(|(named, _)| named.as_str()).collect();
            Err(format!(
                "the game gives no report `{name}`: it gives {}",
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    format!("`{}`", names.join("`, `"))
                }
            ))
        }
    }
}

/// Sets the part at `path` of the settings of `presentation`'s view `view`, one of `views`, to
/// `text`, a value in the engine's notation, which the settings' reflection checks; `world` names
/// the entities that a value may refer to.
fn set_view_settings(
    world: &World,
    presentation: &mut dyn Presentation,
    views: &[ShownView],
    view: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    if !views.iter().any(|shown| shown.name == view) {
        return Err(no_view(view, views));
    }
    let mut settings = presentation
        .view_settings(view)
        .ok_or_else(|| format!("the game does not give the settings of its view `{view}`"))?;
    let path: Path = path
        .parse()
        .map_err(|error| format!("`{path}` is no property path: {error}"))?;
    let ty = settings
        .registry
        .type_at(&settings.ty, &settings.value, &path)
        .map_err(|error| error.to_string())?;
    let value = read_value(&settings.registry, &ty, text, &Identities(world))?;
    settings
        .registry
        .set(&settings.ty, &mut settings.value, &path, value)
        .map_err(|error| error.to_string())?;
    presentation.set_view_settings(view, &settings)
}

/// Why a request on the interface fails in a game that has none.
const NO_INTERFACE: &str = "the game has no interface that tools read: its presentation gives \
                            none, or it runs without a window";

/// Whether `request` is a capture, which waits for the frame's image in a windowed run.
fn is_capture(request: &Request) -> bool {
    matches!(
        request,
        Request::Capture { .. }
            | Request::Interface {
                request: interface::Request::CaptureElement { .. }
            }
    )
}

/// What `presentation`'s interface answers to `request` of the agent of the session numbered
/// `agent`, as uwui answers its family
/// (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`),
/// a refusal as a failure; a capture, which waits for the frame's image, is not one of them.
fn answer_interface(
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

/// What `agent` is answered of the actions that the program declares: an editor's, which `rules`
/// run and say what came of; a game's, which its interface declares and is given; none in a game
/// without an interface. What the interface keeps for the person is refused of both
/// ([`barred`]).
fn answer_actions(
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

/// The part of the window's image where the element at `path` of `ui` shows, or why it shows
/// nowhere: the engine draws one target into its window, `TargetId::MAIN`.
fn shown_element(ui: Option<&Ui>, path: &str) -> Result<ShownView, String> {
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

/// The part of `image` that `view` covers, cut at the image's edges, as a presentation's views of
/// an earlier frame may pass them: its width, its height and its pixels, rows from top to bottom,
/// four bytes each; `None` when the view covers none of the image.
fn cropped(image: &Image, view: &ShownView) -> Option<(u32, u32, Vec<u8>)> {
    let right = view.x.saturating_add(view.width).min(image.width);
    let bottom = view.y.saturating_add(view.height).min(image.height);
    if view.x >= right || view.y >= bottom {
        return None;
    }
    let row_bytes = (right - view.x) as usize * 4;
    let pixels = (view.y..bottom)
        .flat_map(|row| {
            let start = (row as usize * image.width as usize + view.x as usize) * 4;
            &image.pixels[start..start + row_bytes]
        })
        .copied()
        .collect();
    Some((right - view.x, bottom - view.y, pixels))
}

/// Asks `presentation` to pick at `(x, y)` of the view named `view` among `views`, or of the whole
/// image when `view` is empty, where the last view drawn there is picked; returns where its answer
/// comes, or why it cannot pick there.
fn pick(
    presentation: &mut dyn Presentation,
    views: &[ShownView],
    view: &str,
    (x, y): (u32, u32),
    windowed: bool,
) -> Result<PickSlot, String> {
    if !windowed {
        return Err("a run without a window shows no image to pick in".to_owned());
    }
    let inside = |shown: &&ShownView| {
        (shown.x..shown.x + shown.width).contains(&x)
            && (shown.y..shown.y + shown.height).contains(&y)
    };
    let (name, at) = if view.is_empty() {
        let shown = views.iter().rev().find(inside).ok_or_else(|| {
            format!(
                "no view of the game is drawn at ({x}, {y}): it draws {}",
                named(views)
            )
        })?;
        (&shown.name, (x - shown.x, y - shown.y))
    } else {
        let shown = views
            .iter()
            .find(|shown| shown.name == view)
            .ok_or_else(|| no_view(view, views))?;
        if x >= shown.width || y >= shown.height {
            return Err(format!(
                "({x}, {y}) lies outside the view `{view}`, of {} × {} pixels",
                shown.width, shown.height
            ));
        }
        (&shown.name, (x, y))
    };
    let (answer, slot) = PickAnswer::new();
    presentation.pick(name, at, answer)?;
    Ok(slot)
}

/// The reply that names `entity` of `world`, found by a picking, or nothing: an entity destroyed
/// since it was drawn is nothing.
fn picked(world: &World, entity: Option<Entity>) -> Reply {
    match entity.filter(|&entity| world.contains(entity)) {
        Some(entity) => Reply::Picked {
            entity: summary(world, entity),
            found: true,
        },
        None => Reply::Picked {
            entity: EntitySummary {
                identity: String::new(),
                name: String::new(),
                cut: Vec::new(),
            },
            found: false,
        },
    }
}

/// The entity of `world` and its name, as a list of entities gives it.
fn summary(world: &World, entity: Entity) -> EntitySummary {
    EntitySummary {
        identity: world
            .persistent_id(entity)
            .map(|id| id.to_string())
            .unwrap_or_default(),
        name: world
            .get::<Name>(entity)
            .map(|name| name.0.clone())
            .unwrap_or_default(),
        cut: Vec::new(),
    }
}

/// A page of the entities of `world` whose name or identity holds `filter`, whatever its case,
/// from `cursor`, none for the list's start, in the order of the world's slots: bounded by `page`
/// and `time_up`, each slot read counted as a visit, its texts cut to fit
/// (`docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md`).
fn entities(
    world: &World,
    filter: &str,
    cursor: Option<&str>,
    page: Page,
    time_up: impl FnMut() -> bool,
) -> Result<Reply, Fault> {
    let filter = filter.to_lowercase();
    let listing = Listing {
        list: "entities",
        filter: &filter,
    };
    let after = match cursor {
        None => None,
        Some(cursor) => match listing.place(cursor, page.program, world.number())?[..] {
            [] => None,
            [slot] => Some(u32::try_from(slot).map_err(|_| {
                Fault::new(
                    Fault::BAD_PARAMS,
                    format!("`{cursor}` is not a cursor of this list"),
                )
            })?),
            _ => {
                return Err(Fault::new(
                    Fault::BAD_PARAMS,
                    format!("`{cursor}` is not a cursor of this list"),
                ));
            }
        },
    };
    let mut pager = Pager::new(page, time_up);
    let mut slots = world.entities_after(after);
    let (mut entities, mut last) = (Vec::new(), after);
    while pager.visit() {
        let Some((slot, entity)) = slots.next() else {
            return Ok(Reply::Entities {
                entities,
                next: None,
            });
        };
        let Some(entity) = entity else {
            last = Some(slot);
            continue;
        };
        let mut found = summary(world, entity);
        if !(found.identity.to_lowercase().contains(&filter)
            || found.name.to_lowercase().contains(&filter))
        {
            last = Some(slot);
            continue;
        }
        for (field, text) in [("identity", &mut found.identity), ("name", &mut found.name)] {
            if cut(text, page.text_bytes()) {
                found.cut.push(field.to_owned());
            }
        }
        if !pager.take(&found) {
            // Left for the next page.
            break;
        }
        entities.push(found);
        last = Some(slot);
    }
    // The page ended before the slots did: the next starts after the last read, or from the
    // first.
    let place: Vec<u64> = last.map(u64::from).into_iter().collect();
    Ok(Reply::Entities {
        entities,
        next: Some(listing.cursor(page.program, world.number(), &place)),
    })
}

/// The entity of `world` whose persistent identity is `identity`, and that identity.
fn find(world: &World, identity: &str) -> Result<(Entity, PersistentId), String> {
    let id: PersistentId = identity
        .parse()
        .map_err(|error| format!("`{identity}` is no persistent identity: {error}"))?;
    let entity = world
        .find(&id)
        .ok_or_else(|| format!("no entity alive has the persistent identity `{identity}`"))?;
    Ok((entity, id))
}

/// The entity of `world` named `identity`, its parent and its components as text.
fn entity_text(world: &World, identity: &str) -> Result<Reply, String> {
    let (entity, _) = find(world, identity)?;
    let names = Identities(world);
    let components = world
        .component_names(entity)
        .into_iter()
        .filter_map(|name| {
            let value = world.component_value(entity, name)?;
            let mut composer = Composer::new(world.registry()).naming(&names);
            let text = composer
                .put(&[], name, &value)
                .and_then(|()| composer.finish())
                .unwrap_or_else(|error| format!("# cannot be written: {error}"));
            Some(ComponentText {
                name: name.to_owned(),
                value: text,
            })
        })
        .collect();
    let parent = world
        .parent(entity)
        .and_then(|parent| world.persistent_id(parent))
        .map(|id| id.to_string())
        .unwrap_or_default();
    Ok(Reply::Entity {
        entity: summary(world, entity),
        parent,
        components,
    })
}

/// Sets the part at `path` of the component of `world`'s entity `identity` to `text`, a value in the
/// engine's notation, as a command of `author` does between two steps, through `rules`
/// ([`Rules::apply_for`]).
fn set_property(
    rules: &mut Rules<'_>,
    host: &mut slime_sim::Host,
    author: &Author,
    identity: &str,
    component: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    let world = host.world();
    let (entity, id) = find(world, identity)?;
    let path: Path = path
        .parse()
        .map_err(|error| format!("`{path}` is no property path: {error}"))?;
    let current = world
        .component_value(entity, component)
        .ok_or_else(|| format!("`{identity}` holds no component `{component}`"))?;
    let registry = world.registry();
    let ty_name = registry
        .get(component)
        .map(|registration| registration.info().name.clone())
        .ok_or_else(|| format!("no component type `{component}`"))?;
    let ty = registry
        .type_at(&ty_name, &current, &path)
        .map_err(|error| error.to_string())?;
    let value = read_value(registry, &ty, text, &Identities(world))?;
    let command = Command::SetProperty {
        entity: id,
        component: ty_name,
        path,
        value,
    };
    rules
        .apply_for(host, command, author)
        .map_err(|error| crate::error_chain(&*error))
}

/// The value of the type named `ty` that `text`, in the engine's notation, writes. An option is
/// given as its value, or as `[]` for none.
fn read_value(
    registry: &Registry,
    ty: &str,
    text: &str,
    names: &Identities<'_>,
) -> Result<Value, String> {
    let read = |ty: &str, text: &str| -> Result<Value, String> {
        let document = format!("value = {text}\n");
        Document::parse(registry, &document, Mode::Strict)
            .and_then(|mut document| document.read(&["value"], ty, Some(names)))
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "no value".to_owned())
    };
    let option = registry
        .get(ty)
        .and_then(|registration| match &registration.info().kind {
            Kind::Option(inner) => Some(inner.clone()),
            _ => None,
        });
    match option {
        // `[]`, or `[value]`, as documents write options elsewhere than in fields; else the value.
        Some(inner) => read(ty, text)
            .or_else(|_| read(&inner, text).map(|value| Value::Option(Some(Box::new(value))))),
        None => read(ty, text),
    }
}

/// Whether `request` changes an editor's level or what it selects, which waits while its simulation
/// says so ([`Editing::edits_wait`](crate::Editing::edits_wait)): an editor's requests, but those
/// that only read, and the values set and commands applied, which an editor makes steps of.
fn changes_an_editor(request: &Request) -> bool {
    match request {
        Request::Edit { edit } => edited(edit).is_some(),
        Request::SetProperty { .. } | Request::Apply { .. } => true,
        // What an editor's action changes is known once it ran: each waits.
        Request::Actions { request } => request.asks() != Level::Look,
        Request::State
        | Request::Pause
        | Request::Resume
        | Request::Step { .. }
        | Request::Speed { .. }
        | Request::Stop
        | Request::Minimize
        | Request::LimitAgent { .. }
        | Request::Entities { .. }
        | Request::Entity { .. }
        | Request::Press { .. }
        | Request::Release { .. }
        | Request::Report { .. }
        | Request::SetViewSettings { .. }
        | Request::Capture { .. }
        | Request::Interface { .. }
        | Request::Pick { .. }
        | Request::Logs { .. }
        | Request::Save { .. }
        | Request::Load { .. } => false,
    }
}

/// Whether `request`, other than those of [`changes_an_editor`], makes the world go on or replaces it,
/// or changes how it shows.
fn changes_the_world(request: &Request) -> bool {
    matches!(
        request,
        Request::Resume
            | Request::Step { .. }
            | Request::Speed { .. }
            | Request::Load { .. }
            | Request::SetViewSettings { .. }
    )
}

/// Whether what `request` does is for another frame to follow, which a run at rest runs then: game
/// time, whose steps are the next frame's, and what the updates, which ran before the tools' turn,
/// read, the world and the interface.
fn asks_a_frame(request: &Request) -> bool {
    match request {
        Request::Pause
        | Request::Resume
        | Request::Step { .. }
        | Request::Speed { .. }
        | Request::Load { .. } => true,
        Request::Interface { request } => request.asks() != Level::Look,
        Request::Edit { .. }
        | Request::SetProperty { .. }
        | Request::Apply { .. }
        | Request::Actions { .. } => changes_an_editor(request),
        Request::State
        | Request::Stop
        | Request::Minimize
        | Request::LimitAgent { .. }
        | Request::Entities { .. }
        | Request::Entity { .. }
        | Request::Press { .. }
        | Request::Release { .. }
        | Request::Report { .. }
        | Request::SetViewSettings { .. }
        | Request::Capture { .. }
        | Request::Pick { .. }
        | Request::Logs { .. }
        | Request::Save { .. } => false,
    }
}

/// Applies `commands` of `author`, the texts of the world's commands, each read as `world` is when
/// it comes, through the library of scenes of `rules` for those that place a prefab, and applied
/// by them ([`Rules::apply_for`]), in their order
/// (`docs/adr/0165-editing-while-playing.md`): it fails at the first that cannot be read or that the
/// rules refuse, those after it not applied. Also how many were applied.
fn apply(
    host: &mut slime_sim::Host,
    rules: &mut Rules<'_>,
    author: &Author,
    commands: &[String],
) -> (usize, Reply) {
    for (index, text) in commands.iter().enumerate() {
        let read = {
            let mut none = SceneLibrary::new();
            let scenes = rules.scenes().unwrap_or(&mut none);
            Command::read(text, host.world(), scenes)
        };
        let applied = read.map_err(|error| error.to_string()).and_then(|command| {
            rules
                .apply_for(host, command, author)
                .map_err(|error| crate::error_chain(&*error))
        });
        if let Err(why) = applied {
            let left = commands.len() - index - 1;
            let why = format!("command {index}: {why}; the commands after it, {left}, not applied");
            return (index, failed(why));
        }
    }
    (commands.len(), Reply::Done)
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::{Editing, Simulation};

    /// [`Editing::edit`] of an editor that edits nothing.
    macro_rules! edits_nothing {
        () => {
            fn edit(
                &mut self,
                _world: &mut World,
                _edit: &Edit,
                _author: &Author,
                _page: Page,
                _time_up: &mut dyn FnMut() -> bool,
            ) -> Result<Reply, crate::AppError> {
                Err("this editor edits nothing".into())
            }
        };
    }

    /// [`Editing::wait`] of an editor for which nothing waits.
    macro_rules! waits_for_nothing {
        () => {
            fn wait(
                &self,
                _edit: &Edit,
                _page: Page,
                _time_up: &mut dyn FnMut() -> bool,
            ) -> Result<Option<Reply>, crate::AppError> {
                Err("nothing waits here".into())
            }
        };
    }

    impl Editing for () {
        edits_nothing!();
        waits_for_nothing!();
    }

    /// A view's part of the image, cut at the image's edges; none for a view beyond them.
    #[test]
    fn a_capture_of_a_view_is_its_part_of_the_image() {
        // 4 × 3 pixels, each holding its column and row.
        let image = Image {
            width: 4,
            height: 3,
            pixels: (0..3_u8)
                .flat_map(|y| (0..4_u8).flat_map(move |x| [x, y, 0, 255]))
                .collect(),
        };
        let view = |x, y, width, height| ShownView {
            name: "map".to_owned(),
            x,
            y,
            width,
            height,
        };
        let (width, height, pixels) = cropped(&image, &view(1, 1, 2, 2)).expect("inside");
        assert_eq!((width, height), (2, 2));
        assert_eq!(
            pixels,
            [
                [1, 1, 0, 255],
                [2, 1, 0, 255],
                [1, 2, 0, 255],
                [2, 2, 0, 255]
            ]
            .concat()
        );
        let (width, height, pixels) = cropped(&image, &view(3, 2, 5, 5)).expect("across");
        assert_eq!((width, height, pixels), (1, 1, vec![3, 2, 0, 255]));
        assert_eq!(cropped(&image, &view(4, 0, 2, 2)), None);
        assert_eq!(cropped(&image, &view(0, 0, 0, 2)), None);
    }

    /// The settings of the view of [`Dials`], as reflection describes them.
    #[derive(Clone, Copy, Debug, PartialEq, slime_reflect::Reflect)]
    #[reflect(name = "test::Dial")]
    struct Dial {
        /// How far it is turned.
        #[reflect(range(min = 0.0, max = 1.0))]
        level: f32,
        /// Whether it is on.
        on: bool,
    }

    /// A presentation that names a view, `dial`, whose settings a tool reads and changes, and gives
    /// them as a report too.
    struct Dials {
        dial: Dial,
    }

    impl Presentation for Dials {
        fn reports(&self) -> Vec<(String, Reflected)> {
            vec![("dial".to_owned(), Reflected::new(&self.dial))]
        }

        fn view_settings(&self, name: &str) -> Option<Reflected> {
            (name == "dial").then(|| Reflected::new(&self.dial))
        }

        fn set_view_settings(&mut self, name: &str, settings: &Reflected) -> Result<(), String> {
            assert_eq!(
                name, "dial",
                "the channel names the views that the frame drew"
            );
            self.dial = settings.get().map_err(|error| error.to_string())?;
            Ok(())
        }
    }

    /// A tool reads a view's settings as text, and sets a part of them, or the whole, within the
    /// ranges of their fields; a view that the frame did not draw, or whose settings the game does
    /// not give, is refused. A report is read by its name.
    #[test]
    fn a_tool_reads_and_changes_the_settings_of_a_view_and_reads_a_report() {
        let world = World::new();
        let mut dials = Dials {
            dial: Dial {
                level: 0.5,
                on: false,
            },
        };
        let views = ["dial", "map"].map(|name| ShownView {
            name: name.to_owned(),
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        });
        let text = reflected_text(&dials.view_settings("dial").expect("given"));
        assert!(text.contains("level = 0.5"), "{text}");
        assert!(text.contains("on = false"), "{text}");
        let mut set = |view: &str, path: &str, value: &str| {
            set_view_settings(&world, &mut dials, &views, view, path, value)
        };
        assert_eq!(set("dial", "level", "0.25"), Ok(()));
        assert_eq!(set("dial", "", "{ level = 1.0, on = true }"), Ok(()));
        // Out of its range, of another type, a part it does not have.
        for (path, value) in [("level", "1.5"), ("on", "\"yes\""), ("speed", "1.0")] {
            assert!(set("dial", path, value).is_err(), "{path} = {value}");
        }
        let refused = set("map", "level", "0.5").expect_err("not given");
        assert_eq!(
            refused,
            "the game does not give the settings of its view `map`"
        );
        let refused = set("yard", "level", "0.5").expect_err("not drawn");
        assert_eq!(
            refused,
            "the frame draws no view `yard`: it draws `dial`, `map`"
        );
        assert_eq!(
            dials.dial,
            Dial {
                level: 1.0,
                on: true
            }
        );
        // Its report, read by name.
        let text = report(&dials, "dial").expect("given");
        assert!(text.contains("level = 1.0"), "{text}");
        assert_eq!(
            report(&dials, "assets").expect_err("not given"),
            "the game gives no report `assets`: it gives `dial`"
        );
        // A presentation that keeps the default refuses every change.
        let refused = set_view_settings(&world, &mut (), &views, "dial", "level", "0.5");
        assert!(refused.is_err());
    }

    /// A presentation that picks, keeping each picking asked for, which the test answers.
    #[derive(Default)]
    struct Clicks {
        asked: Vec<(String, (u32, u32), PickAnswer)>,
    }

    impl Presentation for Clicks {
        fn pick(&mut self, view: &str, at: (u32, u32), answer: PickAnswer) -> Result<(), String> {
            self.asked.push((view.to_owned(), at, answer));
            Ok(())
        }
    }

    /// A tool picks at a pixel of a view, counted from its corner, or of the whole image, where the
    /// last view drawn there is picked; the answer names the entity once the presentation gives
    /// it, and nothing for an entity destroyed since; a pixel outside, a run without a window and a
    /// game that does not pick are refused.
    #[test]
    fn a_tool_picks_at_a_pixel_of_a_view_or_of_the_image() {
        let mut world = World::new();
        let door = world.spawn();
        world.insert(door, Name("door".to_owned()));
        let views =
            [("yard", 0, 0, 100, 50), ("map", 80, 0, 20, 20)].map(|(name, x, y, width, height)| {
                ShownView {
                    name: name.to_owned(),
                    x,
                    y,
                    width,
                    height,
                }
            });
        let mut clicks = Clicks::default();
        let in_map = pick(&mut clicks, &views, "", (85, 10), true).expect("picked");
        let in_yard = pick(&mut clicks, &views, "yard", (85, 10), true).expect("picked");
        let asked: Vec<(&str, (u32, u32))> = clicks
            .asked
            .iter()
            .map(|(view, at, _)| (view.as_str(), *at))
            .collect();
        assert_eq!(asked, [("map", (5, 10)), ("yard", (85, 10))]);
        let mut answers = std::mem::take(&mut clicks.asked)
            .into_iter()
            .map(|(_, _, answer)| answer);
        answers.next().expect("asked").give(Some(door));
        answers.next().expect("asked").give(None);
        let given = |slot: &PickSlot| slot.lock().unwrap().expect("given");
        let Reply::Picked { entity, found } = picked(&world, given(&in_map)) else {
            panic!("a picking answers with what it found");
        };
        assert!(found);
        assert_eq!(entity.name, "door");
        assert_eq!(
            picked(&world, given(&in_yard)),
            Reply::Picked {
                entity: EntitySummary {
                    identity: String::new(),
                    name: String::new(),
                    cut: Vec::new(),
                },
                found: false
            }
        );
        world.despawn(door);
        assert!(matches!(
            picked(&world, Some(door)),
            Reply::Picked { found: false, .. }
        ));
        for (view, at, windowed) in [
            ("map", (20, 0), true),
            ("", (100, 0), true),
            ("minimap", (0, 0), true),
            ("yard", (0, 0), false),
        ] {
            assert!(
                pick(&mut clicks, &views, view, at, windowed).is_err(),
                "{view} at {at:?}, windowed {windowed}"
            );
        }
        assert!(pick(&mut (), &views, "yard", (0, 0), true).is_err());
    }

    /// A presentation whose interface is a button, `open`, 100 logical pixels wide and 40 high, on
    /// the window's target, and another, `help`, on target 2, which the window does not draw.
    struct Panel {
        ui: Ui,
    }

    impl Panel {
        fn new() -> Self {
            use uwui::host::TargetSize;
            use uwui::style::Dimension;
            use uwui::text::Fonts;
            use uwui::tree::{Element, RootSettings};

            let mut ui = Ui::new(Fonts::new());
            for (key, target, button) in [
                ("main", TargetId::MAIN, "open"),
                ("side", TargetId(2), "help"),
            ] {
                let size = TargetSize::new([400, 300], 1.0).expect("a size");
                ui.set_target_size(target, size);
                let settings = RootSettings::on(target);
                let root = ui.add_root(key, settings, |s| s);
                ui.build(root, 0, |children| {
                    let sized = Element::button(button).style(|s| {
                        s.width(Dimension::Pixels(100.0))
                            .height(Dimension::Pixels(40.0))
                    });
                    children.add(button, sized, |_| {});
                });
            }
            ui.frame(TargetId::MAIN);
            ui.frame(TargetId(2));
            Self { ui }
        }
    }

    impl Presentation for Panel {
        fn ui(&mut self) -> Option<&mut Ui> {
            Some(&mut self.ui)
        }
    }

    /// The number of the agent's session that the tests answer, as the listener would give it.
    const AGENT: u64 = 1;

    /// The interface's family is answered by uwui, a refusal as a failure; a capture is cut from
    /// the window's image alone, which draws the window's target; a presentation without an
    /// interface refuses it all.
    #[test]
    fn the_interface_s_family_is_answered_by_uwui() {
        let mut panel = Panel::new();
        let elements = interface::Request::Elements {
            role: "button".to_owned(),
            name: String::new(),
            cursor: None,
            limit: None,
            bytes: None,
        };
        // A page as a tool of a long line asks it, whose time never passes.
        let interfaced = |presentation: &mut dyn Presentation, request: &interface::Request| {
            let page = Page::new(1, usize::MAX);
            answer_interface(presentation, request, AGENT, page, || false)
        };
        let Reply::Interface {
            reply: interface::Reply::Elements {
                elements: found, ..
            },
        } = interfaced(&mut panel, &elements)
        else {
            panic!("no elements");
        };
        let paths: Vec<_> = found.iter().map(|element| element.path.as_str()).collect();
        assert_eq!(paths, ["main/open", "side/help"]);
        let press = |element: &str| interface::Request::Act {
            element: element.to_owned(),
            action: interface::Action::Press,
        };
        assert_eq!(
            interfaced(&mut panel, &press("main/open")),
            Reply::Interface {
                reply: interface::Reply::Done
            }
        );
        let Reply::Failed { code, message } = interfaced(&mut panel, &press("main/nothing")) else {
            panic!("a press on nothing done");
        };
        assert!(message.contains("no element"), "{message}");
        assert_eq!(code, Fault::REFUSED);
        // A cursor of this process, given to another.
        let first = interface::Request::Elements {
            role: String::new(),
            name: String::new(),
            cursor: None,
            limit: Some(1),
            bytes: None,
        };
        let Reply::Interface {
            reply: interface::Reply::Elements {
                next: Some(next), ..
            },
        } = interfaced(&mut panel, &first)
        else {
            panic!("a first page of one");
        };
        let rest = interface::Request::Elements {
            role: String::new(),
            name: String::new(),
            cursor: Some(next),
            limit: Some(1),
            bytes: None,
        };
        let elsewhere = Page::new(2, usize::MAX);
        let Reply::Failed { code, .. } =
            answer_interface(&mut panel, &rest, AGENT, elsewhere, || false)
        else {
            panic!("a cursor of another process read");
        };
        assert_eq!(code, Fault::STALE, "uwui's code kept");
        let shown = shown_element(Some(&panel.ui), "main/open").expect("shown");
        assert_eq!(
            (
                shown.name.as_str(),
                shown.x,
                shown.y,
                shown.width,
                shown.height
            ),
            ("main/open", 0, 0, 100, 40)
        );
        for (path, ui, problem) in [
            ("side/help", Some(&panel.ui), "stands on target 2"),
            ("main/nothing", Some(&panel.ui), "no element"),
            ("main/open", None, "no interface"),
        ] {
            let error = shown_element(ui, path).expect_err(path);
            assert!(error.contains(problem), "{error}");
        }
        assert!(is_capture(&Request::Interface {
            request: interface::Request::CaptureElement {
                element: "main/open".to_owned()
            }
        }));
        assert!(!is_capture(&Request::Interface {
            request: elements.clone()
        }));
        assert_eq!(interfaced(&mut (), &elements), failed(NO_INTERFACE));
    }

    /// A page of `world`'s entities whose names or identities hold `filter`, from `cursor`,
    /// within `page`, whose time passed when `late`: their names and the next cursor.
    fn listed(
        world: &World,
        filter: &str,
        cursor: Option<String>,
        page: Page,
        late: bool,
    ) -> Result<(Vec<String>, Option<String>), Fault> {
        let Reply::Entities { entities, next } =
            entities(world, filter, cursor.as_deref(), page, || late)?
        else {
            panic!("not entities");
        };
        Ok((
            entities.into_iter().map(|entity| entity.name).collect(),
            next,
        ))
    }

    /// Every page of `world`'s list, `between` changing the world after each: the names listed,
    /// and how many pages gave none.
    fn every_page(
        world: &mut World,
        filter: &str,
        page: Page,
        late: bool,
        mut between: impl FnMut(&mut World, usize),
    ) -> (Vec<String>, usize) {
        let (mut names, mut empty, mut cursor) = (Vec::new(), 0, None);
        for count in 0..100_000 {
            let (found, next) = listed(world, filter, cursor, page, late).expect("a page");
            empty += usize::from(found.is_empty());
            names.extend(found);
            let Some(next) = next else {
                return (names, empty);
            };
            between(world, count);
            cursor = Some(next);
        }
        panic!("a list that does not end");
    }

    /// A world of `count` entities named `e0` and on, and their handles.
    fn named(count: usize) -> (World, Vec<Entity>) {
        let mut world = World::new();
        let entities = (0..count)
            .map(|index| {
                let entity = world.spawn();
                world.insert(entity, Name(format!("e{index}")));
                entity
            })
            .collect();
        (world, entities)
    }

    /// Entities read by pages, while others are spawned and despawned between them: each entity
    /// alive throughout is listed once, in the order of the slots.
    #[test]
    fn entities_alive_throughout_are_listed_once_by_pages() {
        let (mut world, spawned) = named(300);
        let page = Page::new(1, usize::MAX).within(Some(7), None);
        let mut gone = Vec::new();
        let (names, _) = every_page(&mut world, "", page, false, |world, count| {
            // An entity before the cursor and one after it go; two come, in their slots.
            for at in [count * 7 % 300, (count * 7 + 150) % 300] {
                if world.despawn(spawned[at]) {
                    gone.push(format!("e{at}"));
                }
            }
            for _ in 0..2 {
                let entity = world.spawn();
                world.insert(entity, Name(format!("new{count}")));
            }
        });
        let throughout: Vec<String> = (0..300)
            .map(|index| format!("e{index}"))
            .filter(|name| !gone.contains(name))
            .collect();
        let listed: Vec<&String> = names.iter().filter(|name| name.starts_with('e')).collect();
        let once: std::collections::HashSet<&String> = listed.iter().copied().collect();
        assert_eq!(once.len(), listed.len(), "none listed twice");
        for name in &throughout {
            assert!(listed.contains(&name), "{name} listed");
        }
    }

    /// A rare match among many empty slots: pages cut short by their time find none and go on,
    /// each past the slots that it read, until the match.
    #[test]
    fn a_rare_match_among_empty_slots_is_found_past_pages_of_none() {
        let (mut world, spawned) = named(1000);
        for &entity in &spawned[..999] {
            world.despawn(entity);
        }
        let page = Page::new(1, usize::MAX);
        let (names, empty) = every_page(&mut world, "e999", page, true, |_, _| {});
        assert_eq!(names, ["e999"]);
        assert!(empty > 10, "{empty} pages of none, each a few slots");
        // The same among entities alive that the filter leaves out.
        let (mut world, _) = named(1000);
        let (names, empty) = every_page(&mut world, "e999", page, true, |_, _| {});
        assert_eq!(names, ["e999"]);
        assert!(empty > 10, "{empty} pages of none, each a few entities");
    }

    /// A page's time passes once its share has.
    #[test]
    fn a_page_s_time_passes_with_its_share() {
        assert!(within(Duration::ZERO)());
        let mut time_up = within(Duration::from_secs(3600));
        assert!(!time_up());
    }

    /// A cursor of a world that another took the place of, or of another process, is stale; one
    /// garbled or of another filter is a bad parameter; a name past a page is cut and marked.
    #[test]
    fn a_cursor_of_a_world_replaced_is_stale() {
        let (world, _) = named(10);
        let page = Page::new(1, usize::MAX).within(Some(3), None);
        let (_, next) = listed(&world, "", None, page, false).expect("a page");
        let next = next.expect("more");
        let (replaced, _) = named(10);
        let code = |world: &World, filter: &str, cursor: &str, page| {
            listed(world, filter, Some(cursor.to_owned()), page, false)
                .expect_err("refused")
                .code
        };
        assert_eq!(code(&replaced, "", &next, page), Fault::STALE);
        let elsewhere = Page::new(2, usize::MAX).within(Some(3), None);
        assert_eq!(code(&world, "", &next, elsewhere), Fault::STALE);
        assert_eq!(code(&world, "e", &next, page), Fault::BAD_PARAMS);
        assert_eq!(
            code(&world, "", &format!("{next}.1"), page),
            Fault::BAD_PARAMS
        );
        assert!(listed(&world, "", Some(next), page, false).is_ok());

        let mut world = World::new();
        let huge = world.spawn();
        world.insert(huge, Name("\u{1}".repeat(1 << 20)));
        let after = world.spawn();
        world.insert(after, Name("after".to_owned()));
        let page = Page::new(1, 64 << 10);
        let Ok(Reply::Entities {
            entities: found, ..
        }) = entities(&world, "", None, page, || false)
        else {
            panic!("entities");
        };
        assert_eq!(found.len(), 2, "past the huge name");
        assert_eq!(found[0].cut, ["name"]);
        assert!(found[0].name.len() <= page.text_bytes());
        assert_eq!((found[1].name.as_str(), found[1].cut.len()), ("after", 0));
    }

    /// An editor that declares three actions and keeps those that it ran, with their agents'
    /// sessions: `file.open`, which takes a path, `view.palette`, which needs the window, and
    /// `agents.listen`, the person's alone.
    struct Acting {
        actions: Actions,
        windowed: bool,
        busy: bool,
        ran: Vec<(String, u64)>,
    }

    impl Acting {
        fn new(windowed: bool) -> Self {
            use uwui::declaration::{Declaration, Parameter};

            let actions = Actions::new([
                Declaration::new("file.open", "Open", "file")
                    .described("Opens a level.")
                    .takes(Parameter::path("path", "The level."))
                    .for_agents(),
                Declaration::new("view.palette", "Palette", "window")
                    .described("Opens the palette.")
                    .for_agents()
                    .in_the_window(),
                Declaration::new("agents.listen", "Listen", "agents"),
            ]);
            Self {
                actions: actions.expect("declared"),
                windowed,
                busy: false,
                ran: Vec::new(),
            }
        }
    }

    impl Simulation for Acting {}

    impl Editing for Acting {
        edits_nothing!();
        waits_for_nothing!();

        fn edits_wait(&self) -> bool {
            self.busy
        }

        fn actions(&self) -> Option<Offer<'_>> {
            Some(Offer {
                actions: &self.actions,
                windowed: self.windowed,
                unavailable: HashMap::new(),
            })
        }

        fn run(
            &mut self,
            _world: &mut World,
            call: uwui::declaration::Call,
            author: &Author,
        ) -> Result<actions::Reply, crate::AppError> {
            if call.name() == "file.open" && call.text("path") == "none" {
                return Err("no such level".into());
            }
            let Author::Agent(agent) = author else {
                panic!("an agent asks: {author:?}");
            };
            self.ran.push((call.name().to_owned(), agent.session));
            Ok(actions::Reply::ran(actions::DONE))
        }
    }

    /// The parameters of `actions/run` for `name` with `arguments`, in JSON.
    fn running<T>(name: &str, arguments: &str) -> T
    where
        T: std::str::FromStr,
        T::Err: std::fmt::Debug,
    {
        format!(r#"{{ "name": "{name}", "arguments": {arguments} }}"#)
            .parse()
            .expect("JSON")
    }

    /// An editor's actions are listed and run by their names through the channel, by the agent that
    /// asks, a frame following a run; what an editor does not run is refused saying why, and logged
    /// no more than what an action was given.
    #[test]
    fn an_editor_s_actions_are_run_by_their_names_for_the_agent_that_asks() {
        let mut bench = Bench::new();
        let (tool, session) = bench.agent("acts", Level::Act);
        let mut editor = Acting::new(false);
        let mut ask = |editor: &mut Acting, method: &str, params| {
            let sent = tool.send_call(method, params).expect("sent");
            let _ = bench.host.sim.take_wake();
            let lines = logged(|| bench.take(editor, &mut ()));
            let (told, _) = outcome(sent).expect("answered");
            (told, lines, bench.host.sim.take_wake())
        };
        let (listed, _, frame) = ask(
            &mut editor,
            "actions/list",
            r#"{ "text": "" }"#.parse().expect("JSON"),
        );
        let listed = listed.expect("listed").to_string();
        assert!(!frame, "a list changes nothing");
        for held in ["file.open", "view.palette", "agents.listen", "window"] {
            assert!(listed.contains(held), "{held}: {listed}");
        }

        let secret = "hunter2";
        let given = running("file.open", &format!(r#"{{ "path": "{secret}" }}"#));
        let (ran, lines, frame) = ask(&mut editor, "actions/run", given);
        assert!(ran.expect("ran").to_string().contains("done"));
        assert!(frame, "what it changed is for the next frame");
        assert_eq!(editor.ran, [("file.open".to_owned(), session)]);
        let said = |lines: &[String], text: &str| lines.iter().any(|line| line.contains(text));
        assert!(said(&lines, r#"asked for "file.open""#), "{lines:?}");
        assert!(!said(&lines, secret), "{lines:?}");

        for (name, arguments, why) in [
            ("file.open", r#"{ "path": "none" }"#, "no such level"),
            ("file.open", "{}", "path"),
            ("file.none", "{}", "file.none"),
            ("view.palette", "{}", "window"),
            ("agents.listen", "{}", "person"),
        ] {
            let (ran, lines, _) = ask(&mut editor, "actions/run", running(name, arguments));
            let fault = ran.expect_err("refused");
            assert_eq!(fault.code, Fault::REFUSED, "{name}: {fault:?}");
            assert!(fault.message.contains(why), "{name}: {fault:?}");
            assert!(!said(&lines, "asked for"), "{name}: {lines:?}");
        }
        let elsewhere = r#"{ "name": "file.open", "arguments": { "path": "a" }, "target": 0 }"#;
        let elsewhere = elsewhere.parse().expect("JSON");
        let (ran, ..) = ask(&mut editor, "actions/run", elsewhere);
        assert_eq!(ran.expect_err("no window").message, NO_INTERFACE);
        assert_eq!(editor.ran.len(), 1);
    }

    /// A game's actions are those that its interface declares, given to it as the agent's; a game
    /// without an interface lists none and runs none.
    #[test]
    fn a_game_s_actions_are_those_of_its_interface() {
        use uwui::action::{ActionKind, Origin};

        let mut panel = Panel::new();
        panel.ui.set_actions(Acting::new(true).actions);
        let _ = panel.ui.take_actions();
        let mut world = World::new();
        let mut game = ();
        let mut rules = Rules::Game(&mut game);
        let agent = Agent {
            agent: Named::new("plays", ""),
            client: Named::new("slime-app's tests", ""),
            executable: None,
            session: 7,
        };
        let page = Page::new(1, usize::MAX);
        let mut ask = |presentation: &mut dyn Presentation, request: &actions::Request| {
            answer_actions(
                &mut world,
                &mut rules,
                presentation,
                request,
                &agent,
                page,
                || false,
            )
        };
        let run = actions::Request::Run {
            name: "view.palette".to_owned(),
            arguments: [].into(),
            target: None,
        };
        let list = actions::Request::List {
            text: String::new(),
            cursor: None,
            limit: None,
            bytes: None,
        };
        assert_eq!(
            ask(&mut panel, &run),
            Ok(actions::Reply::ran(actions::GIVEN))
        );
        let given = panel.ui.take_actions();
        assert_eq!(given.len(), 1);
        assert_eq!(given[0].origin, Origin::Agent(7));
        assert!(matches!(&given[0].kind, ActionKind::Run(call) if call.name() == "view.palette"));
        for (presentation, count) in [(&mut panel as &mut dyn Presentation, 3), (&mut (), 0)] {
            let Ok(actions::Reply::Actions { actions, .. }) = ask(presentation, &list) else {
                panic!("listed");
            };
            assert_eq!(actions.len(), count);
        }
        let refused = ask(&mut (), &run).expect_err("refused");
        assert_eq!(refused.code, Fault::REFUSED);
        assert!(refused.message.contains("view.palette"), "{refused:?}");
    }

    /// Opens a dialog in [`Panel`]'s window, on a root of its own, which the test frames and
    /// removes.
    fn open_dialog(panel: &mut Panel) -> uwui::tree::ElementId {
        use uwui::tree::{Element, Role, RootSettings};

        let ui = &mut panel.ui;
        let root = ui.add_root("dialog", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 0, |children| {
            let dialog = Element::container()
                .role(Role::Dialog)
                .named("Open a level");
            children.add("open a level", dialog, |dialog| {
                dialog.add("cancel", Element::button("Cancel"), |_| {});
            });
        });
        root
    }

    /// A simulation whose journal's waits are held until the test ends them, but a page from the
    /// journal's start, given at once.
    struct Journal;

    impl Simulation for Journal {}

    impl Editing for Journal {
        edits_nothing!();

        fn wait(
            &self,
            edit: &Edit,
            _page: Page,
            _time_up: &mut dyn FnMut() -> bool,
        ) -> Result<Option<Reply>, crate::AppError> {
            Ok(matches!(edit, Edit::Journal { cursor: None, .. }).then_some(Reply::Done))
        }
    }

    /// A channel on a listener of the test's own, a tool connected to it, and a host: frames whose
    /// points the test runs by hand. `listening` neither prints where it listens nor watches the
    /// standard input, which `open` does for the whole process.
    struct Bench {
        channel: DevChannel,
        /// The token that the run was started with.
        token: Token,
        /// The tool that drives the run for the person.
        tool: slime_channel::Client,
        host: AppHost,
    }

    /// How long a test waits for what a thread of the listener does, past which it fails.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// What the listener answers a request that the game drops as it stops.
    const STOPPED: &str = "the program has stopped";

    /// What an agent that comes without a pass gets: its connection, and the grant that the person
    /// may give it.
    type Attached =
        Result<(slime_channel::Client, Option<slime_channel::Token>), slime_channel::ChannelError>;

    impl Bench {
        fn new() -> Self {
            Self::granting(Grants::for_the_run())
        }

        /// A bench whose listener keeps `grants`.
        fn granting(grants: Grants) -> Self {
            let token = Token::generate().expect("a token");
            let listener = Listener::open(
                Some(token.clone()),
                Door::closed(),
                grants,
                "slime-app's tests",
                || {},
            )
            .expect("it listens");
            let named = slime_channel::Named::new("slime-app's tests", "");
            let pass = token.for_the_person();
            let tool = slime_channel::Client::connect(listener.address(), &pass, &named, &named)
                .expect("connected");
            Self {
                channel: DevChannel::listening_with(listener, "slime-app's tests".to_owned()),
                token,
                tool,
                host: AppHost::new(&crate::AppConfig::default()),
            }
        }

        /// An agent named `name` that comes without a pass, once the channel holds it for the
        /// person's answer, and what lets it in or not.
        fn asks_the_person(&self, name: &'static str) -> std::thread::JoinHandle<Attached> {
            let address = self.channel.listener.address().clone();
            let attaching = std::thread::spawn(move || {
                let agent = slime_channel::Named::new(name, "1");
                let server = slime_channel::Named::new("an MCP server", "1");
                slime_channel::Client::attach(&address, None, &agent, &server, |_| {})
            });
            self.until(|channel| channel.listener.asked().is_some());
            attaching
        }

        /// Connects an agent named `name`, which the token's pass lets in at `level`, and gives
        /// its session.
        fn agent(&self, name: &str, level: Level) -> (slime_channel::Client, u64) {
            let named = slime_channel::Named::new(name, "1");
            let pass = self.token.for_agent(level, &named, &named);
            let address = self.channel.listener.address();
            let client =
                slime_channel::Client::connect(address, &pass, &named, &named).expect("connected");
            let session = || {
                let attached = self.channel.listener.attached();
                let mut agents = attached.into_iter().map(|attached| attached.agent);
                agents.next_back().filter(|agent| agent.agent.name == name)
            };
            self.until(|_| session().is_some());
            (client, session().expect("attached").session)
        }

        /// Sends `request` from `client`, and runs the point of a frame that takes it.
        fn ask(
            &mut self,
            client: &slime_channel::Client,
            request: &Request,
            simulation: &mut dyn Editing,
        ) -> slime_channel::Pending {
            let sent = client.send(request).expect("sent");
            self.take(simulation, &mut ());
            sent
        }

        /// Sends `interface/wait` with `params`, in JSON, at the core's level, as uwui's MCP
        /// library does.
        fn interface(&self, params: &str) -> slime_channel::Pending {
            let params = params.parse().expect("JSON");
            self.tool.send_call("interface/wait", params).expect("sent")
        }

        /// Sends a page of the journal that waits: from its end, which the simulation holds, or
        /// from its start, which it answers at once.
        fn journal(&self, at_the_end: bool) -> slime_channel::Pending {
            let edit = Edit::Journal {
                cursor: at_the_end.then(|| "the end".to_owned()),
                bytes: None,
                wait: true,
            };
            self.tool.send(&Request::Edit { edit }).expect("sent")
        }

        /// Waits until a request came to the listener, then runs the point of a frame which takes
        /// those that came.
        fn take(&mut self, simulation: &mut dyn Editing, presentation: &mut dyn Presentation) {
            let until = Instant::now() + PATIENCE;
            while !self.channel.listener.waiting() {
                assert!(Instant::now() < until, "no request came");
                std::thread::sleep(Duration::from_millis(1));
            }
            self.start(simulation, presentation);
        }

        /// Runs the point of a frame where the tools' requests are taken.
        fn start(&mut self, simulation: &mut dyn Editing, presentation: &mut dyn Presentation) {
            let host = &mut self.host;
            self.channel.answer(
                host,
                &mut Rules::Editor(simulation),
                presentation,
                0,
                Duration::ZERO,
                true,
            );
        }

        /// How many waits the channel holds, of the journal and of the interface.
        fn held(&self) -> (usize, usize) {
            (self.channel.waits.len(), self.channel.on_elements.len())
        }

        /// Waits until the tool's cancel of the interface's wait held at `at` reached the
        /// listener.
        fn until_cancelled(&self, at: usize) {
            self.until(|channel| channel.on_elements[at].0.cancelled());
        }

        /// Waits until `holds` holds of the channel, as a thread of the listener makes it.
        fn until(&self, holds: impl Fn(&DevChannel) -> bool) {
            let until = Instant::now() + PATIENCE;
            while !holds(&self.channel) {
                assert!(Instant::now() < until, "what the test waits for never came");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    /// The parameters of a wait on the role Dialog, named `Open a level`, present or `absent`,
    /// after `after`, on `target`.
    fn dialog_wait(absent: bool, after: Option<&str>, target: u32) -> String {
        let after = after.map_or_else(String::new, |after| format!(r#", "after": "{after}""#));
        format!(
            r#"{{ "target": {target}, "role": "Dialog", "name": "open a level", "absent": {absent}{after} }}"#
        )
    }

    /// The answer of `pending`, a request of the core's level, within [`PATIENCE`]: the client's
    /// own bound is ten minutes.
    fn outcome(pending: slime_channel::Pending) -> slime_channel::Outcome {
        let (sent, answered) = std::sync::mpsc::channel();
        std::thread::spawn(move || sent.send(pending.wait_outcome()));
        answered
            .recv_timeout(PATIENCE)
            .expect("answered within the test's patience")
    }

    /// The paths of the elements and the `after` of a wait's answer.
    fn waited(pending: slime_channel::Pending) -> (Vec<String>, String) {
        let reply = match outcome(pending) {
            Ok((Ok(reply), _)) => reply,
            other => panic!("no wait met: {other:?}"),
        };
        assert_eq!(reply["reply"], "waited", "{reply}");
        let paths = reply["elements"]
            .as_array()
            .expect("elements")
            .iter()
            .map(|element| element["path"].as_str().expect("a path").to_owned())
            .collect();
        (paths, reply["after"].as_str().expect("after").to_owned())
    }

    /// The fault of a request's answer.
    fn fault_of(outcome: slime_channel::Outcome) -> Fault {
        match outcome {
            Ok((Err(fault), _)) => fault,
            other => panic!("no fault: {other:?}"),
        }
    }

    /// The reply of a request of the channel's own, within [`PATIENCE`].
    fn replied(pending: slime_channel::Pending) -> Result<Reply, slime_channel::ChannelError> {
        pending.wait_for(PATIENCE).map(|(reply, _)| reply)
    }

    /// The code and the message of a refusal of the channel's own.
    fn refused(pending: slime_channel::Pending) -> (i64, String) {
        match replied(pending) {
            Ok(Reply::Failed { code, message }) => (code, message),
            other => panic!("not refused: {other:?}"),
        }
    }

    /// Whether `ui` gives as many readers of meaning as an interface holds: none is left by waits.
    fn readers_free(ui: &mut Ui) -> bool {
        (0..uwui::tree::MEANING_READERS).all(|_| ui.add_meaning_reader(TargetId::MAIN).is_some())
    }

    /// What is logged on the test's thread while `run` runs, a line an event.
    fn logged(run: impl FnOnce()) -> Vec<String> {
        #[derive(Clone, Default)]
        struct Lines(Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Lines {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().expect("whole").extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        // While one subscriber alone exists, tracing asks the thread that first reaches a line
        // whether anyone reads it, and keeps the answer: a thread of another test, without one,
        // would silence it.
        static OTHER: std::sync::LazyLock<tracing::Dispatch> = std::sync::LazyLock::new(|| {
            tracing::Dispatch::new(
                tracing_subscriber::fmt()
                    .with_writer(std::io::sink)
                    .finish(),
            )
        });
        std::sync::LazyLock::force(&OTHER);
        let lines = Lines::default();
        let writer = lines.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_ansi(false)
            .without_time()
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, run);
        let bytes = lines.0.lock().expect("whole").clone();
        let text = String::from_utf8(bytes).expect("text");
        text.lines().map(str::to_owned).collect()
    }

    /// A command that the world refuses for its value is logged without it: the program is told why
    /// by [`Context::refused`](crate::Context::refused).
    #[test]
    fn a_command_refused_for_its_value_is_logged_without_it() {
        let mut host = AppHost::new(&crate::AppConfig::default());
        host.sim.start(&mut ()).expect("started");
        let entity = host.sim.world_mut().spawn_keyed("hero").expect("spawned");
        host.sim
            .world_mut()
            .insert(entity, slime_world::Transform::IDENTITY);
        host.sim
            .control_mut()
            .send(slime_world::Command::SetProperty {
                entity: "hero".parse().expect("an identity"),
                component: "Transform".to_owned(),
                path: "rotation.x".parse().expect("a path"),
                value: slime_reflect::Value::F32(4321.0),
            })
            .expect("room");
        let lines = logged(|| host.sim.frame(&mut (), Duration::from_millis(16)));
        let refused = lines
            .iter()
            .find(|line| line.contains("a command is refused"));
        assert!(
            refused.is_some_and(|line| line.contains("hero")),
            "{lines:?}"
        );
        assert!(!lines.iter().any(|line| line.contains("4321")), "{lines:?}");
        let [refused] = host.sim.control().refused() else {
            panic!("one command refused");
        };
        assert!(
            refused.error.to_string().contains("4321"),
            "{}",
            refused.error
        );
    }

    /// The commands that the queue refused are counted in the next frame's log, once.
    #[test]
    fn the_commands_refused_past_the_bound_are_counted_in_the_log() {
        let mut host = AppHost::new(&crate::AppConfig::default());
        let command = || slime_world::Command::Delete {
            entity: "nobody".parse().expect("an identity"),
        };
        let refused = (0..slime_sim::MAX_COMMANDS + 3)
            .filter(|_| host.sim.control_mut().send(command()).is_err())
            .count();
        assert_eq!(refused, 3);
        let mut told = || -> Vec<String> {
            logged(|| host.sim.frame(&mut (), Duration::from_millis(16)))
                .into_iter()
                .filter(|line| line.contains("commands are refused"))
                .collect()
        };
        let lines = told();
        assert!(
            matches!(&lines[..], [line] if line.contains("refused=3")),
            "{lines:?}"
        );
        assert!(told().is_empty(), "told once");
    }

    /// A save loaded, an edit and an act are logged once they are done, and none that is refused.
    #[test]
    fn what_a_tool_changes_is_logged_and_what_is_refused_is_not() {
        /// Loads any save but `none`, and undoes a step but does none again.
        struct Changing;
        impl Simulation for Changing {
            fn load(
                &mut self,
                _ctx: &mut slime_sim::SimulationContext<'_>,
                _world: &mut World,
                file: &std::path::Path,
            ) -> Result<(), crate::AppError> {
                match file.to_str() {
                    Some("none") => Err("no such save".into()),
                    _ => Ok(()),
                }
            }
        }

        impl Editing for Changing {
            waits_for_nothing!();

            fn edit(
                &mut self,
                _world: &mut World,
                edit: &Edit,
                _author: &Author,
                _page: Page,
                _time_up: &mut dyn FnMut() -> bool,
            ) -> Result<Reply, crate::AppError> {
                match edit {
                    Edit::Undo => Ok(Reply::Done),
                    _ => Err("no step is undone".into()),
                }
            }
        }

        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let load = |file: &str| Request::Load {
            file: file.to_owned(),
        };
        let edit = |edit| Request::Edit { edit };
        for (request, line) in [
            (load("a save"), Some("loaded a save into the world")),
            (load("none"), None),
            (edit(Edit::Undo), Some("undid a step")),
            (edit(Edit::Redo), None),
        ] {
            let sent = bench.tool.send(&request).expect("sent");
            let lines = logged(|| bench.take(&mut Changing, &mut panel));
            match (replied(sent).expect("answered"), line) {
                (Reply::Done, Some(line)) => {
                    assert!(lines.iter().any(|said| said.contains(line)), "{lines:?}");
                }
                (Reply::Failed { .. }, None) => {
                    assert!(
                        !lines
                            .iter()
                            .any(|said| said.contains("the tool that drives")),
                        "{lines:?}"
                    );
                }
                (reply, _) => panic!("{request:?}: {reply:?}"),
            }
        }
        for (element, line) in [
            ("main/open", Some(r#"pressed "main/open" in the interface"#)),
            ("main/none", None),
        ] {
            let params = format!(r#"{{"element": "{element}", "action": {{"kind": "press"}}}}"#);
            let params = params.parse().expect("JSON");
            let sent = bench.tool.send_call("interface/act", params).expect("sent");
            let lines = logged(|| bench.take(&mut (), &mut panel));
            let said = lines.iter().any(|said| said.contains("in the interface"));
            assert_eq!(said, line.is_some(), "{lines:?}");
            if let Some(line) = line {
                assert!(lines.iter().any(|said| said.contains(line)), "{lines:?}");
            }
            drop(replied(sent));
        }
    }

    /// An action that an agent's act makes on the interface names the agent's session, of which the
    /// context gives the author; a session that did nothing there is no one's, never the person's.
    #[test]
    fn the_author_of_an_agent_s_act_on_the_interface_is_known_from_its_action() {
        use uwui::action::{ActionKind, Origin};

        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let params = r#"{"element": "main/open", "action": {"kind": "press"}}"#;
        let params = params.parse().expect("JSON");
        let pressed = bench.tool.send_call("interface/act", params).expect("sent");
        bench.take(&mut (), &mut panel);
        assert_eq!(replied(pressed).expect("done"), Reply::Done);
        let actions = panel.ui.take_actions();
        let action = actions
            .iter()
            .find(|action| action.kind == ActionKind::Press)
            .expect("pressed");
        let Origin::Agent(session) = action.origin else {
            panic!("{:?}", action.origin);
        };
        let ctx = bench.host.context();
        let Some(Author::Agent(agent)) = ctx.author(action.origin) else {
            panic!("the agent known");
        };
        assert_eq!(agent.session, session);
        assert_eq!(agent.agent.name, "slime-app's tests");
        assert_eq!(ctx.author(Origin::Person), Some(Author::Person));
        assert_eq!(ctx.author(Origin::Agent(session + 1)), None);
    }

    /// The context keeps the names of the agents that acted last alone.
    #[test]
    fn the_agents_that_acted_last_are_known_and_the_first_forgotten_past_the_bound() {
        use uwui::action::Origin;

        let mut host = AppHost::new(&crate::AppConfig::default());
        let agent = |session| slime_channel::Agent {
            agent: slime_channel::Named::new("claude", "1"),
            client: slime_channel::Named::new("an MCP server", "1"),
            executable: None,
            session,
        };
        let shell = &mut host.shell;
        for session in 1..=64 {
            shell.acts(&agent(session));
        }
        // The first acts again: the second is then the one that acted the longest ago.
        shell.acts(&agent(1));
        shell.acts(&agent(65));
        let ctx = host.context();
        let known =
            |session| ctx.author(Origin::Agent(session)) == Some(Author::Agent(agent(session)));
        assert!(known(1) && !known(2) && known(3) && known(65));
    }

    /// A wait on the window's interface is held by uwui while what it waits for has not come, a
    /// change not framed yet reading nothing, and answered by the check after the frame that shows
    /// it: a dialog opened, then closed, seen once; a wait cancelled before its check is answered
    /// so, whatever the check found; the run's end drops what waits, and its readers.
    #[test]
    fn a_wait_on_the_interface_is_answered_by_the_check_after_its_frame_and_seen_once() {
        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let opened = bench.interface(&dialog_wait(false, None, 0));
        bench.take(&mut (), &mut panel);
        assert_eq!(bench.held(), (0, 1), "held: no dialog yet");
        // A still frame reads nothing, and a change not yet framed nothing either.
        bench.channel.check_interface(&mut panel);
        let dialog = open_dialog(&mut panel);
        bench.channel.check_interface(&mut panel);
        assert_eq!(bench.held(), (0, 1), "the dialog is not framed yet");
        panel.ui.frame(TargetId::MAIN);
        bench.channel.check_interface(&mut panel);
        assert_eq!(bench.held(), (0, 0));
        let (elements, after) = waited(opened);
        assert_eq!(elements, ["dialog/open a level"]);
        // Its absence, from that answer, held until it closes.
        let closed = bench.interface(&dialog_wait(true, Some(&after), 0));
        bench.take(&mut (), &mut panel);
        assert_eq!(bench.held(), (0, 1), "held: the dialog stands");
        panel.ui.remove(dialog);
        panel.ui.frame(TargetId::MAIN);
        bench.channel.check_interface(&mut panel);
        let (elements, after) = waited(closed);
        assert!(elements.is_empty(), "{elements:?}");
        // Seen once: from that answer, the absence is held.
        let again = bench.interface(&dialog_wait(true, Some(&after), 0));
        bench.take(&mut (), &mut panel);
        panel.ui.frame(TargetId::MAIN);
        bench.channel.check_interface(&mut panel);
        assert_eq!(bench.held(), (0, 1), "seen once");
        // Cancelled, then met in the same frame: answered cancelled.
        let reopened = bench.interface(&dialog_wait(false, Some(&after), 0));
        bench.take(&mut (), &mut panel);
        assert_eq!(bench.held(), (0, 2));
        reopened.cancel();
        bench.until_cancelled(1);
        open_dialog(&mut panel);
        panel.ui.frame(TargetId::MAIN);
        bench.channel.check_interface(&mut panel);
        assert_eq!(fault_of(outcome(reopened)).code, Fault::CANCELLED);
        assert_eq!(bench.held(), (0, 1));
        // The run's end drops it, which answers it, and lets its reader of the interface go.
        bench.channel.stop(&mut panel);
        assert_eq!(bench.held(), (0, 0));
        let fault = fault_of(outcome(again));
        assert!(fault.message.contains(STOPPED), "{}", fault.message);
        assert!(readers_free(&mut panel.ui), "a reader left");
    }

    /// A simulation that answers every page that waits.
    struct Answering;

    impl Simulation for Answering {}

    impl Editing for Answering {
        edits_nothing!();

        fn wait(
            &self,
            _edit: &Edit,
            _page: Page,
            _time_up: &mut dyn FnMut() -> bool,
        ) -> Result<Option<Reply>, crate::AppError> {
            Ok(Some(Reply::Done))
        }
    }

    /// A journal's wait that its tool cancelled after the tools' turn is answered cancelled
    /// when the simulation is asked it again, whatever it would answer: a wait changes nothing.
    #[test]
    fn a_journal_s_wait_cancelled_during_its_frame_is_answered_cancelled() {
        let mut bench = Bench::new();
        let waiting = bench.journal(true);
        bench.take(&mut Journal, &mut ());
        assert_eq!(bench.held(), (1, 0));
        waiting.cancel();
        bench.until(|channel| channel.waits[0].cancelled());
        bench.channel.answer_waits(&Rules::Editor(&mut Answering));
        assert!(matches!(
            replied(waiting),
            Err(slime_channel::ChannelError::Cancelled)
        ));
        assert_eq!(bench.held(), (0, 0));
    }

    /// A wait on the interface that its tool cancelled is answered so at the tools' turn in
    /// the next frame, and uwui lets it go: no reader of the interface is left before the run ends.
    #[test]
    fn a_wait_on_the_interface_cancelled_is_let_go_at_the_frame_s_start() {
        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let waiting = bench.interface(&dialog_wait(false, None, 0));
        bench.take(&mut (), &mut panel);
        assert_eq!(bench.held(), (0, 1));
        waiting.cancel();
        bench.until_cancelled(0);
        bench.start(&mut (), &mut panel);
        assert_eq!(fault_of(outcome(waiting)).code, Fault::CANCELLED);
        assert_eq!(bench.held(), (0, 0));
        assert!(readers_free(&mut panel.ui), "uwui holds the wait cancelled");
    }

    /// A wait on the interface that would be held past [`MAX_WAITS`] is `BUSY`, and uwui holds
    /// nothing of it: no reader of the interface is left.
    #[test]
    fn a_wait_on_the_interface_past_the_count_holds_nothing() {
        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let journal: Vec<_> = (0..MAX_WAITS).map(|_| bench.journal(true)).collect();
        let until = Instant::now() + PATIENCE;
        while bench.held() != (MAX_WAITS, 0) {
            assert!(Instant::now() < until, "held {:?}", bench.held());
            bench.start(&mut Journal, &mut panel);
            std::thread::sleep(Duration::from_millis(1));
        }
        let busy = bench.interface(&dialog_wait(false, None, 0));
        bench.take(&mut Journal, &mut panel);
        assert_eq!(fault_of(outcome(busy)).code, Fault::BUSY);
        assert!(readers_free(&mut panel.ui), "uwui holds the wait refused");
        drop(journal);
    }

    /// A wait on a target that the window does not draw, on a game without an interface, or for a
    /// role that the family does not name, is refused, saying why; none is held.
    #[test]
    fn a_wait_on_another_target_or_without_an_interface_is_refused() {
        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let side = bench.interface(&dialog_wait(false, None, 2));
        bench.take(&mut (), &mut panel);
        let fault = fault_of(outcome(side));
        assert_eq!(fault.code, Fault::REFUSED, "{}", fault.message);
        assert!(
            fault.message.contains("draws target 0 alone"),
            "{}",
            fault.message
        );
        let none = bench.interface(&dialog_wait(false, None, 0));
        bench.take(&mut (), &mut ());
        assert_eq!(fault_of(outcome(none)).message, NO_INTERFACE);
        let unknown = bench.interface(r#"{ "target": 0, "role": "Dialogue", "name": "" }"#);
        bench.take(&mut (), &mut panel);
        assert_eq!(fault_of(outcome(unknown)).code, Fault::BAD_PARAMS);
        assert_eq!(bench.held(), (0, 0));
        assert!(readers_free(&mut panel.ui), "a reader left");
    }

    /// The journal's waits and the interface's share a connection's count: past [`MAX_WAITS`], a
    /// wait of either kind that would be held is `BUSY`, uwui's let go, and one met at once is
    /// answered; a cancel that came before a new wait frees its place in the frame that takes
    /// both, of either kind, and a cancel not yet answered counts no more; the run's end drops
    /// every wait held, which answers it.
    #[test]
    fn waits_of_both_kinds_share_a_count_which_a_cancel_frees_in_its_frame() {
        let (mut bench, mut panel) = (Bench::new(), Panel::new());
        let mut journal: Vec<_> = (0..MAX_WAITS / 2).map(|_| bench.journal(true)).collect();
        let mut on_interface: Vec<_> = (MAX_WAITS / 2..MAX_WAITS)
            .map(|_| bench.interface(&dialog_wait(false, None, 0)))
            .collect();
        let until = Instant::now() + PATIENCE;
        while bench.held() != (MAX_WAITS / 2, MAX_WAITS - MAX_WAITS / 2) {
            assert!(Instant::now() < until, "held {:?}", bench.held());
            bench.start(&mut Journal, &mut panel);
            std::thread::sleep(Duration::from_millis(1));
        }
        // Full: a wait of either kind that would be held is refused, one met at once answered.
        let busy = bench.journal(true);
        bench.take(&mut Journal, &mut panel);
        assert_eq!(refused(busy).0, Fault::BUSY);
        let busy = bench.interface(&dialog_wait(false, None, 0));
        bench.take(&mut Journal, &mut panel);
        assert_eq!(fault_of(outcome(busy)).code, Fault::BUSY);
        let at_once = bench.journal(false);
        bench.take(&mut Journal, &mut panel);
        assert_eq!(replied(at_once).expect("answered"), Reply::Done);
        let at_once = bench.interface(r#"{ "target": 0, "role": "Button", "name": "open" }"#);
        bench.take(&mut Journal, &mut panel);
        assert_eq!(waited(at_once).0, ["main/open"]);
        assert_eq!(bench.held(), (MAX_WAITS / 2, MAX_WAITS / 2));
        // A journal's wait cancelled, then a wait on the interface, taken in one frame.
        let cancelled = journal.remove(0);
        cancelled.cancel();
        on_interface.push(bench.interface(&dialog_wait(false, None, 0)));
        bench.take(&mut Journal, &mut panel);
        assert!(matches!(
            replied(cancelled),
            Err(slime_channel::ChannelError::Cancelled)
        ));
        assert_eq!(bench.held(), (MAX_WAITS / 2 - 1, MAX_WAITS / 2 + 1));
        // And the other way.
        let cancelled = on_interface.remove(0);
        cancelled.cancel();
        journal.push(bench.journal(true));
        bench.take(&mut Journal, &mut panel);
        assert_eq!(fault_of(outcome(cancelled)).code, Fault::CANCELLED);
        assert_eq!(bench.held(), (MAX_WAITS / 2, MAX_WAITS / 2));
        // A cancel that came after the tools' turn, not answered yet, counts no more.
        on_interface[0].cancel();
        bench.until_cancelled(0);
        let late = bench.journal(true);
        let until = Instant::now() + PATIENCE;
        let incoming = loop {
            if let Some(incoming) = bench.channel.listener.next() {
                break incoming;
            }
            assert!(Instant::now() < until, "the wait never came");
            std::thread::sleep(Duration::from_millis(1));
        };
        let views = Vec::new();
        bench.channel.take(
            incoming,
            &mut bench.host,
            &mut Rules::Editor(&mut Journal),
            &mut panel,
            &views,
            0,
            true,
            REQUESTS_BUDGET,
        );
        assert_eq!(bench.held(), (MAX_WAITS / 2 + 1, MAX_WAITS / 2));
        // The run's end drops every wait held, of both kinds, which answers each.
        bench.channel.stop(&mut panel);
        assert_eq!(bench.held(), (0, 0));
        for pending in journal.into_iter().chain([late]) {
            assert_eq!(refused(pending).1, STOPPED);
        }
        for pending in on_interface {
            let fault = fault_of(outcome(pending));
            assert!(fault.message.contains(STOPPED), "{}", fault.message);
        }
        assert!(readers_free(&mut panel.ui), "a reader left");
    }

    /// A person's click on the element at `path` of `ui`, through the host's events, a second
    /// after a frame at `at` past the interface's start.
    fn person_clicks(ui: &mut Ui, path: &str, at: Duration) {
        use slime_platform::{ButtonState, MouseButton, Pointer};
        use uwui::host::{Event, Input};

        use uwui::time::{EventTime, FrameShown, Instant as UiInstant};

        // A frame that shows what was added, then one past its half second.
        let mut when = UiInstant::ZERO;
        for at in [at, at + Duration::from_secs(1)] {
            when = UiInstant::from_nanos(u64::try_from(at.as_nanos()).expect("a time"));
            ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(when));
            ui.frame(TargetId::MAIN);
        }
        let element = ui.element_by_path(path).expect("the element");
        let rect = ui.rect(element).expect("laid out");
        let time = EventTime::simulated(when);
        let inputs = [
            Input::PointerMoved {
                pointer: Pointer::MOUSE,
                x: rect.x + rect.width / 2.0,
                y: rect.y + rect.height / 2.0,
            },
            Input::PointerButton {
                pointer: Pointer::MOUSE,
                button: MouseButton::Left,
                state: ButtonState::Pressed,
            },
            Input::PointerButton {
                pointer: Pointer::MOUSE,
                button: MouseButton::Left,
                state: ButtonState::Released,
            },
        ];
        for input in inputs {
            let _ = ui.event(Event::new(TargetId::MAIN, time, input));
        }
    }

    /// While the person is asked whether an agent may enter, nothing that another one asks reaches
    /// the level, by whichever family.
    #[test]
    fn no_edit_of_an_agent_s_reaches_the_editor_while_the_person_is_asked() {
        let mut bench = Bench::new();
        let (agent, _) = bench.agent("acts", Level::Act);
        let (every, _) = bench.agent("everything", Level::Everything);
        bench.channel.set_listening(true);
        let mut panel = Panel::new();
        bench.start(&mut Journal, &mut panel);
        let attaching = bench.asks_the_person("another");
        bench.start(&mut Journal, &mut panel);
        assert!(panel.ui.asks_person(TargetId::MAIN), "the prompt shows");
        let selection = vec!["yard/well".to_owned()];
        let edits = [
            Edit::Undo,
            Edit::Redo,
            Edit::Write,
            Edit::Select { selection },
        ];
        let applied = Request::Apply {
            commands: vec!["[Delete]\nentity = \"yard/well\"\n".to_owned()],
        };
        let set = Request::SetProperty {
            entity: "yard/well".to_owned(),
            component: "Name".to_owned(),
            path: "0".to_owned(),
            value: "\"dry\"".to_owned(),
        };
        let edits = edits.map(|edit| Request::Edit { edit }).into_iter();
        let world = [
            Request::Resume,
            Request::Step { steps: 1 },
            Request::Speed { speed: 2.0 },
        ];
        for request in edits.chain([applied, set]).chain(world) {
            let sent = agent.send(&request).expect("sent");
            bench.take(&mut Journal, &mut panel);
            match sent.wait() {
                Ok((Reply::Failed { message, .. }, _)) => assert!(
                    message.contains("asks the person"),
                    "{request:?}: {message}"
                ),
                other => panic!("refused, not {other:?}"),
            }
        }
        // Nor may one of every right, as the tool that started the program, load another world.
        let file = "yard.save".to_owned();
        let load = every.send(&Request::Load { file }).expect("sent");
        bench.take(&mut Journal, &mut panel);
        assert!(format!("{:?}", load.wait()).contains("asks the person"));
        // What only reads is answered.
        let read = agent
            .send(&Request::Edit {
                edit: Edit::History,
            })
            .expect("sent");
        bench.take(&mut Journal, &mut panel);
        assert!(!format!("{:?}", read.wait()).contains("asks the person"));
        person_clicks(
            &mut panel.ui,
            "agents-prompt/panel/buttons/refuse",
            Duration::from_secs(5),
        );
        bench.start(&mut Journal, &mut panel);
        assert!(attaching.join().expect("it ends").is_err(), "refused");
    }

    /// An agent without a token waits for the person: the prompt opens on the interface at the
    /// tools' turn; meanwhile an agent's keys are refused, and its `Accept` leaves the prompt as
    /// it is; the person's click on *Allow this time* welcomes it, and the mark names it until the
    /// person detaches it from there.
    #[test]
    fn the_person_answers_the_prompt_and_detaches_from_the_mark() {
        let mut bench = Bench::new();
        bench.channel.set_listening(true);
        let mut panel = Panel::new();
        // The door opens at the frame that finds the interface.
        bench.start(&mut Journal, &mut panel);
        // An action asked before the prompt waits, as the person's gesture is under way.
        let mut editor = Acting::new(true);
        editor.busy = true;
        let waited = running("view.palette", "{}");
        let waited = bench.tool.send_call("actions/run", waited).expect("sent");
        bench.take(&mut editor, &mut panel);
        assert_eq!(bench.channel.edits.len(), 1);
        let attaching = bench.asks_the_person("claude");
        bench.start(&mut editor, &mut panel);
        assert!(panel.ui.asks_person(TargetId::MAIN), "the prompt shows");
        editor.busy = false;
        bench.start(&mut editor, &mut panel);
        let refused = fault_of(outcome(waited));
        assert!(refused.message.contains("asks the person"), "{refused:?}");
        assert_eq!(editor.ran, [], "nothing ran under the prompt");
        // The tool that started the program, driving it, is refused its keys meanwhile, and its
        // `Accept` answers nothing.
        // Nor is the window that asks minimized under the person's eyes.
        let press = Request::Press {
            key: "KeyW".to_owned(),
        };
        for request in [press, Request::Minimize] {
            let sent = bench.tool.send(&request).expect("sent");
            bench.take(&mut Journal, &mut panel);
            match sent.wait() {
                Ok((Reply::Failed { message, .. }, _)) => {
                    assert!(
                        message.contains("asks the person"),
                        "{request:?}: {message}"
                    );
                }
                other => panic!("refused, not {other:?}"),
            }
        }
        let params = r#"{ "element": "", "action": { "kind": "accept" } }"#
            .parse()
            .expect("JSON");
        let accepted = bench.tool.send_call("interface/act", params).expect("sent");
        bench.take(&mut Journal, &mut panel);
        match outcome(accepted) {
            Ok((Err(fault), _)) => assert!(fault.message.contains("person"), "{fault:?}"),
            other => panic!("refused, not {other:?}"),
        }
        assert!(panel.ui.asks_person(TargetId::MAIN), "the prompt stays");
        let capture = bench.tool.send(&Request::Capture {
            view: String::new(),
        });
        bench.take(&mut Journal, &mut panel);
        match capture.expect("sent").wait() {
            Ok((Reply::Failed { message, .. }, _)) => assert!(message.contains("asks the person")),
            other => panic!("refused, not {other:?}"),
        }
        person_clicks(
            &mut panel.ui,
            "agents-prompt/panel/buttons/allow-once",
            Duration::from_secs(5),
        );
        bench.start(&mut Journal, &mut panel);
        assert!(!panel.ui.asks_person(TargetId::MAIN), "answered");
        let (client, grant) = attaching
            .join()
            .expect("joined")
            .expect("welcomed by the person");
        assert!(grant.is_none());
        assert!(
            panel.ui.element_by_path("agents-mark").is_some(),
            "the mark names the agent"
        );
        let session = bench.channel.listener.attached()[0].agent.session;
        person_clicks(
            &mut panel.ui,
            &format!("agents-mark/panel/#{session}/detach"),
            Duration::from_secs(10),
        );
        bench.start(&mut Journal, &mut panel);
        let until = Instant::now() + PATIENCE;
        while !client.is_broken() {
            assert!(Instant::now() < until, "detached");
            std::thread::sleep(Duration::from_millis(1));
        }
        let until = Instant::now() + PATIENCE;
        while panel.ui.element_by_path("agents-mark").is_some() {
            assert!(Instant::now() < until, "the mark goes");
            bench.start(&mut Journal, &mut panel);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// A simulation whose edits wait, and that plays a game whose token it gives.
    struct Held(String);

    impl Simulation for Held {}

    impl Editing for Held {
        waits_for_nothing!();

        fn edits_wait(&self) -> bool {
            true
        }

        fn edit(
            &mut self,
            _world: &mut World,
            _edit: &Edit,
            _author: &Author,
            _page: Page,
            _time_up: &mut dyn FnMut() -> bool,
        ) -> Result<Reply, crate::AppError> {
            Ok(Reply::Played {
                address: "an address".to_owned(),
                token: self.0.clone(),
            })
        }
    }

    /// An agent that the person lets look alone stops there: the keys that it holds come up, but
    /// one that another agent holds too, the steps that it asked for and that have not run are
    /// dropped, those of another agent kept, and its edit that waits is refused; so are the keys
    /// of one that leaves.
    #[test]
    fn an_agent_lowered_or_gone_lets_go_what_it_still_does() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let press = |key: &str| Request::Press {
            key: key.to_owned(),
        };
        for (client, key) in [(&one, "KeyW"), (&one, "KeyA"), (&two, "KeyA")] {
            let sent = bench.ask(client, &press(key), held);
            assert!(matches!(replied(sent), Ok(Reply::Done)));
        }
        let down = |bench: &mut Bench, key: KeyCode| bench.host.hands.holds(key);
        assert!(down(&mut bench, KeyCode::KeyW) && down(&mut bench, KeyCode::KeyA));
        let paused = bench.ask(&two, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let first = bench.ask(&two, &Request::Step { steps: 3 }, held);
        let dropped = bench.ask(&one, &Request::Step { steps: 5 }, held);
        let last = bench.ask(&two, &Request::Step { steps: 2 }, held);
        let waits = bench.ask(&one, &Request::Edit { edit: Edit::Undo }, held);
        let run = bench.host.sim.control().time().game().steps();
        let ends = |bench: &Bench| -> Vec<u64> {
            let steps = bench.channel.steps.iter();
            steps.map(|(_, until)| until - run).collect()
        };
        assert_eq!(ends(&bench), [3, 8, 10]);
        assert_eq!(bench.channel.edits.len(), 1);

        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        for refused_now in [dropped, waits] {
            assert_eq!(refused(refused_now).0, Fault::NOT_ALLOWED);
        }
        assert_eq!(ends(&bench), [3, 5], "the others' steps are kept");
        assert_eq!(bench.host.sim.control().steps_asked(), 5);
        assert!(!down(&mut bench, KeyCode::KeyW), "let go");
        assert!(down(&mut bench, KeyCode::KeyA), "another agent holds it");
        drop(two);
        bench.until(|channel| channel.listener.attached().len() == 1);
        bench.start(held, &mut ());
        assert!(!down(&mut bench, KeyCode::KeyA), "it left");
        assert_eq!(bench.host.sim.control().steps_asked(), 0);
        drop((first, last));
    }

    /// An editor that is busy or not, that rests from checking proposals or not, which notes the
    /// edits that reach it, each with its session, and which of the sessions `known` are there.
    #[derive(Default)]
    struct Proposed {
        busy: bool,
        rests: Option<Instant>,
        edits: Vec<(u64, Edit)>,
        known: Vec<u64>,
        here: Vec<u64>,
    }

    impl Simulation for Proposed {}

    impl Editing for Proposed {
        waits_for_nothing!();

        fn edits_wait(&self) -> bool {
            self.busy
        }

        fn edit(
            &mut self,
            _world: &mut World,
            edit: &Edit,
            author: &Author,
            _page: Page,
            _time_up: &mut dyn FnMut() -> bool,
        ) -> Result<Reply, crate::AppError> {
            let Author::Agent(agent) = author else {
                panic!("an agent's");
            };
            let session = agent.session;
            self.edits.push((session, edit.clone()));
            Ok(Reply::Proposed { proposal: 1 })
        }

        fn proposals_wait(&self) -> Option<Instant> {
            self.rests
        }

        fn sessions(&mut self, here: &dyn Fn(u64) -> bool) {
            let known = self.known.iter().copied();
            self.here = known.filter(|&session| here(session)).collect();
        }
    }

    /// What an agent that looks proposes waits behind the edits that wait, and stays when the
    /// person lets its agent look alone, whose other edit is refused; the editor is told of the
    /// sessions that are there, at each frame.
    #[test]
    fn a_proposal_waits_as_an_edit_and_stays_with_an_agent_that_looks() {
        let mut bench = Bench::new();
        let (one, looks) = bench.agent("one", Level::Look);
        let (two, lowered) = bench.agent("two", Level::Act);
        let mut editor = Proposed {
            busy: true,
            known: vec![looks, lowered],
            ..Proposed::default()
        };
        let propose = Edit::Propose {
            title: "Light the gate".to_owned(),
            words: String::new(),
            commands: Vec::new(),
        };
        let asked = Request::Edit {
            edit: propose.clone(),
        };
        let first = bench.ask(&one, &asked, &mut editor);
        let undo = bench.ask(&two, &Request::Edit { edit: Edit::Undo }, &mut editor);
        let second = bench.ask(&two, &asked, &mut editor);
        let kept = |bench: &Bench| (bench.channel.edits.len(), bench.channel.proposals.len());
        assert_eq!((kept(&bench), editor.edits.len()), ((1, 2), 0));
        assert!(bench.host.sim.take_frame_request());
        assert_eq!(editor.here, [looks, lowered]);
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(&mut editor, &mut ());
        assert_eq!(refused(undo).0, Fault::NOT_ALLOWED);
        assert_eq!(kept(&bench), (0, 2), "the proposals wait on");
        editor.busy = false;
        bench.start(&mut editor, &mut ());
        assert_eq!(kept(&bench), (0, 1), "one a frame");
        let due = bench.host.shell.take_frame_due();
        assert!(due.is_some(), "a frame for the next");
        bench.start(&mut editor, &mut ());
        for answered in [first, second] {
            assert!(matches!(replied(answered), Ok(Reply::Proposed { .. })));
        }
        assert_eq!(editor.edits, [(looks, propose.clone()), (lowered, propose)]);
        drop(one);
        bench.until(|channel| channel.listener.attached().len() == 1);
        bench.start(&mut editor, &mut ());
        assert_eq!(editor.here, [lowered]);
    }

    /// An agent that only looks, by all the requests that it may have in flight, holds up neither
    /// the edits of the agents that act nor the proposals of the others, which take turns with
    /// its own; and an editor that rests from a check is asked again at the end of its rest alone.
    #[test]
    fn proposals_hold_up_no_edit_and_the_sessions_take_turns() {
        let mut bench = Bench::new();
        let (floods, many) = bench.agent("floods", Level::Look);
        let (looks, few) = bench.agent("looks", Level::Look);
        let (acts, acting) = bench.agent("acts", Level::Act);
        let until = Instant::now() + Duration::from_secs(3600);
        let mut editor = Proposed {
            rests: Some(until),
            ..Proposed::default()
        };
        let asked = Request::Edit {
            edit: Edit::Propose {
                title: "again".to_owned(),
                words: String::new(),
                commands: Vec::new(),
            },
        };
        let mut waiting = Vec::new();
        for asks in [&floods, &floods, &floods, &floods, &looks, &looks] {
            waiting.push(bench.ask(asks, &asked, &mut editor));
        }
        assert_eq!(bench.channel.proposals.len(), 6);
        assert_eq!(bench.host.shell.take_frame_due(), Some(until));
        assert!(!bench.channel.waiting(), "at rest until then");
        let over = Instant::now();
        assert_eq!(bench.channel.proposal_due.replace(over), Some(until));
        assert!(bench.channel.waiting(), "a hidden window's too, once over");
        let undo = bench.ask(&acts, &Request::Edit { edit: Edit::Undo }, &mut editor);
        assert_eq!(editor.edits, [(acting, Edit::Undo)], "at once");
        drop(undo);
        editor.rests = None;
        editor.edits.clear();
        for _ in 0..6 {
            bench.start(&mut editor, &mut ());
        }
        let order: Vec<u64> = editor.edits.iter().map(|(session, _)| *session).collect();
        assert_eq!(order, [many, few, many, few, many, many]);
        for answered in waiting {
            assert!(matches!(replied(answered), Ok(Reply::Proposed { .. })));
        }
    }

    /// The steps of an agent that acts still are kept, whatever another one asked for
    /// before them and dropped, every step that a count holds included.
    #[test]
    fn steps_kept_beside_a_request_of_every_step() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let paused = bench.ask(&two, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let dropped = bench.ask(&one, &Request::Step { steps: u32::MAX }, held);
        let kept = bench.ask(&two, &Request::Step { steps: 2 }, held);
        let run = bench.host.sim.control().time().game().steps();
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        assert_eq!(refused(dropped).0, Fault::NOT_ALLOWED);
        assert_eq!(
            bench.host.sim.control().time().game().steps(),
            run,
            "no step ran"
        );
        // It still waits for its 2 steps, or was refused as it asked them.
        let answered = kept.wait_for(Duration::from_millis(300));
        assert!(
            !matches!(answered, Ok((Reply::Done, _))),
            "none of its 2 steps ran"
        );
    }

    /// Sends `requests` from `client` together, and runs the point of a frame that takes them all.
    fn together(
        bench: &mut Bench,
        client: &slime_channel::Client,
        requests: &[Request],
        simulation: &mut dyn Editing,
    ) -> Vec<slime_channel::Pending> {
        let sent = requests
            .iter()
            .map(|request| client.send(request).expect("sent"))
            .collect();
        // Read by the listener's thread meanwhile.
        std::thread::sleep(Duration::from_millis(300));
        bench.take(simulation, &mut ());
        sent
    }

    /// An agent that leaves with steps not run, asked for after game time ran and
    /// paused again in one frame, ends no game.
    #[test]
    fn an_agent_that_leaves_after_time_ran_and_paused_again() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, _) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let paused = bench.ask(&two, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let first = bench.ask(&one, &Request::Step { steps: 600 }, held);
        let asked = [
            Request::Resume,
            Request::Pause,
            Request::Step { steps: 100 },
        ];
        let sent = together(&mut bench, &two, &asked, held);
        assert_eq!(bench.host.sim.control().steps_asked(), 100);
        drop(two);
        bench.until(|channel| channel.listener.attached().len() == 1);
        bench.start(held, &mut ());
        drop((first, sent));
    }

    /// The same, the first agent lowered: the second's steps, which it was not told dropped,
    /// run before it is answered.
    #[test]
    fn steps_kept_after_time_ran_and_paused_again() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let paused = bench.ask(&two, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let first = bench.ask(&one, &Request::Step { steps: 600 }, held);
        let asked = [
            Request::Resume,
            Request::Pause,
            Request::Step { steps: 100 },
        ];
        let mut sent = together(&mut bench, &two, &asked, held);
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        let asked = bench.host.sim.control().steps_asked();
        let waiting = bench.channel.steps.len();
        let last = sent.pop().expect("the steps");
        assert_eq!((waiting, asked), (1, 100), "its answer: {:?}", {
            last.wait_for(Duration::from_millis(300))
                .map(|(reply, _)| reply)
        });
        drop(first);
    }

    /// An agent lowered as part of its steps ran drops those left alone: the steps of
    /// another, asked for after them, are kept whole.
    #[test]
    fn only_the_steps_left_of_an_agent_lowered_are_dropped() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let paused = bench.ask(&two, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let first = bench.ask(&one, &Request::Step { steps: 600 }, held);
        let kept = bench.ask(&two, &Request::Step { steps: 100 }, held);
        bench.host.sim.start(&mut ()).expect("started");
        bench.host.sim.frame(&mut (), Duration::from_millis(16));
        let run = bench.host.sim.control().time().game().steps();
        assert!(run > 0 && run < 600, "part of them ran: {run}");
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        assert_eq!(refused(first).0, Fault::NOT_ALLOWED);
        assert_eq!(bench.host.sim.control().steps_asked(), 100);
        let [(_, until)] = bench.channel.steps[..] else {
            panic!("the other's alone");
        };
        assert_eq!(until - run, 100);
        drop(kept);
    }

    /// A key that two agents hold stays down as one of them lets it go.
    #[test]
    fn a_key_that_another_agent_holds_stays_down() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, _) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Act);
        let key = || "KeyW".to_owned();
        for (agent, request, down) in [
            (&one, Request::Press { key: key() }, true),
            (&two, Request::Press { key: key() }, true),
            (&one, Request::Release { key: key() }, true),
            (&two, Request::Release { key: key() }, false),
        ] {
            let sent = bench.ask(agent, &request, held);
            assert!(matches!(replied(sent), Ok(Reply::Done)));
            assert_eq!(bench.host.hands.holds(KeyCode::KeyW), down, "{request:?}");
        }
    }

    /// A request whose steps all ran is done, though its agent is lowered before it is
    /// told.
    #[test]
    fn steps_that_ran_are_done_though_their_agent_is_lowered() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let paused = bench.ask(&one, &Request::Pause, held);
        assert!(matches!(replied(paused), Ok(Reply::Done)));
        let ran = bench.ask(&one, &Request::Step { steps: 1 }, held);
        bench.host.sim.start(&mut ()).expect("started");
        bench.host.sim.frame(&mut (), Duration::from_millis(16));
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        assert!(matches!(replied(ran), Ok(Reply::Done)));
    }

    /// A key that an agent put down and let go is its no more: as the agent leaves, the
    /// same key held by the person stays down.
    #[test]
    fn a_key_let_go_is_the_agent_s_no_more() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, _) = bench.agent("one", Level::Act);
        for request in [
            Request::Press {
                key: "KeyW".to_owned(),
            },
            Request::Release {
                key: "KeyW".to_owned(),
            },
        ] {
            let sent = bench.ask(&one, &request, held);
            assert!(matches!(replied(sent), Ok(Reply::Done)));
        }
        assert!(bench.channel.keys.is_empty());
        bench.host.hold(KeyCode::KeyW, true);
        drop(one);
        bench.until(|channel| channel.listener.attached().is_empty());
        bench.start(held, &mut ());
        assert!(bench.host.hands.holds(KeyCode::KeyW), "the person's");
    }

    /// An edit that waits and that its tool cancelled is answered so, though its agent is lowered
    /// before the frame that answers it.
    #[test]
    fn an_edit_cancelled_is_answered_so_though_its_agent_is_lowered() {
        let mut bench = Bench::new();
        let held = &mut Held(String::new());
        let (one, lowered) = bench.agent("one", Level::Act);
        let waits = bench.ask(&one, &Request::Edit { edit: Edit::Undo }, held);
        waits.cancel();
        bench.until(|channel| channel.edits[0].cancelled());
        let listener = &bench.channel.listener;
        assert!(
            listener
                .decide(slime_channel::Decision::LookOnly(lowered))
                .is_some()
        );
        bench.start(held, &mut ());
        assert!(matches!(
            replied(waits),
            Err(slime_channel::ChannelError::Cancelled)
        ));
    }

    /// The game that an editor plays lets an agent in at the level that it has in the editor: it
    /// is given a pass, never the token, which would let it act there, or pass for the editor.
    #[test]
    fn an_agent_is_given_a_pass_into_the_played_game_at_its_own_level() {
        let mut bench = Bench::new();
        let played = Token::generate().expect("a token");
        let held = &mut Held(played.to_string());
        for level in [Level::Look, Level::Act, Level::Everything] {
            let (client, _) = bench.agent("an agent", level);
            let edit = Edit::Played;
            let sent = bench.ask(&client, &Request::Edit { edit }, held);
            let Ok(Reply::Played { token, .. }) = replied(sent) else {
                panic!("the played game");
            };
            let named = Named::new("an agent", "1");
            let pass = played.for_agent(level, &named, &named);
            assert_eq!(token, pass.to_string());
        }
    }

    /// The pass is for the agent and the client as each is named, not one for the other.
    #[test]
    fn a_pass_is_for_the_agent_and_its_client_as_each_is_named() {
        let played = Token::generate().expect("a token");
        let agent = Agent {
            agent: Named::new("an agent", "1"),
            client: Named::new("an MCP server", "1"),
            executable: None,
            session: 1,
        };
        let reply = Reply::Played {
            address: "an address".to_owned(),
            token: played.to_string(),
        };
        let Reply::Played { token, .. } = passed(reply, &agent, Level::Look) else {
            panic!("the played game");
        };
        let pass = played.for_agent(Level::Look, &agent.agent, &agent.client);
        assert_eq!(token, pass.to_string());
    }

    /// A simulation that keeps what the person took away from agents, by the agent's name.
    #[derive(Default)]
    struct Limits(Vec<(String, AgentLimit)>);

    impl Simulation for Limits {}

    impl Editing for Limits {
        edits_nothing!();
        waits_for_nothing!();

        fn limit_agent(&mut self, agent: &Named, client: &Named, limit: AgentLimit) {
            assert_eq!(client.name, "an MCP server");
            self.0.push((agent.name.clone(), limit));
        }
    }

    /// The simulation, an editor's, is told what the person takes away at the prompt and the mark,
    /// for the game that it plays, and never what they give.
    #[test]
    fn the_simulation_is_told_what_the_person_takes_away() {
        let mut bench = Bench::new();
        bench.channel.set_listening(true);
        let mut panel = Panel::new();
        let mut limits = Limits::default();
        bench.start(&mut limits, &mut panel);
        let mut after = 0;
        let mut clicks = |bench: &mut Bench, panel: &mut Panel, limits: &mut Limits, path: &str| {
            after += 5;
            person_clicks(&mut panel.ui, path, Duration::from_secs(after));
            bench.start(limits, panel);
        };
        for (act, let_in) in [(false, Some(AgentLimit::LookOnly)), (true, None)] {
            let attaching = asking(&mut bench, &mut panel);
            if act {
                let act = "agents-prompt/panel/texts/may/level/act";
                clicks(&mut bench, &mut panel, &mut limits, act);
            }
            let allow = "agents-prompt/panel/buttons/allow-once";
            clicks(&mut bench, &mut panel, &mut limits, allow);
            let (client, _) = attaching.join().expect("joined").expect("welcomed");
            let told: Vec<AgentLimit> = limits.0.drain(..).map(|(_, limit)| limit).collect();
            assert_eq!(told, Vec::from_iter(let_in));
            let session = bench.channel.listener.attached()[0].agent.session;
            let row = format!("agents-mark/panel/#{session}");
            for (button, limit) in [
                ("level/act", None),
                ("level/look", Some(AgentLimit::LookOnly)),
                ("detach", Some(AgentLimit::Detached)),
            ] {
                let path = format!("{row}/{button}");
                clicks(&mut bench, &mut panel, &mut limits, &path);
                let told = Vec::from_iter(limit.map(|limit| ("claude".to_owned(), limit)));
                assert_eq!(std::mem::take(&mut limits.0), told, "{button}");
            }
            bench.until(|channel| channel.listener.attached().is_empty());
            assert!(client.is_broken() || client.request(&Request::State).is_err());
            bench.start(&mut limits, &mut panel);
        }
    }

    /// Each answer of the person's that takes from an agent alone reaches the game: *Refuse*,
    /// *Look*, this time or always, and *Forget this agent*.
    #[test]
    fn the_simulation_is_told_of_each_answer_that_takes_away() {
        let mut bench = Bench::new();
        bench.channel.set_listening(true);
        let mut panel = Panel::new();
        let mut limits = Limits::default();
        bench.start(&mut limits, &mut panel);
        let mut after = 0;
        let mut clicked = |bench: &mut Bench, panel: &mut Panel, path: &str| {
            after += 5;
            let mut limits = Limits::default();
            person_clicks(&mut panel.ui, path, Duration::from_secs(after));
            bench.start(&mut limits, panel);
            let told: Vec<AgentLimit> = limits.0.into_iter().map(|(_, limit)| limit).collect();
            told
        };
        let button = |key: &str| format!("agents-prompt/panel/buttons/{key}");
        let always = asking(&mut bench, &mut panel);
        assert_eq!(
            clicked(&mut bench, &mut panel, &button("allow-always")),
            [AgentLimit::LookOnly]
        );
        let (client, _) = always.join().expect("joined").expect("welcomed");
        let session = bench.channel.listener.attached()[0].agent.session;
        assert_eq!(
            clicked(
                &mut bench,
                &mut panel,
                &format!("agents-mark/panel/#{session}/forget")
            ),
            [AgentLimit::Detached]
        );
        drop(client);
        bench.until(|channel| channel.listener.attached().is_empty());
        bench.start(&mut limits, &mut panel);
        let refused = asking(&mut bench, &mut panel);
        assert_eq!(
            clicked(&mut bench, &mut panel, &button("refuse")),
            [AgentLimit::Detached]
        );
        assert!(refused.join().expect("joined").is_err());
    }

    /// An agent named as one attached already, another terminal's, that the person refuses or lets
    /// look, takes nothing from the first in the game, which acts there as in the editor.
    #[test]
    fn a_newcomer_refused_or_let_look_takes_nothing_from_the_first_in_the_game() {
        for answer in ["refuse", "allow-once"] {
            let mut bench = Bench::new();
            bench.channel.set_listening(true);
            let mut panel = Panel::new();
            let mut limits = Limits::default();
            bench.start(&mut limits, &mut panel);
            let first = asking(&mut bench, &mut panel);
            for (after, path) in [
                (5, "agents-prompt/panel/texts/may/level/act"),
                (10, "agents-prompt/panel/buttons/allow-once"),
            ] {
                person_clicks(&mut panel.ui, path, Duration::from_secs(after));
                bench.start(&mut limits, &mut panel);
            }
            let (client, _) = first.join().expect("joined").expect("welcomed");
            let second = asking(&mut bench, &mut panel);
            let path = format!("agents-prompt/panel/buttons/{answer}");
            person_clicks(&mut panel.ui, &path, Duration::from_secs(15));
            bench.start(&mut limits, &mut panel);
            let second = second.join().expect("joined");
            assert_eq!(second.is_err(), answer == "refuse");
            assert_eq!(bench.channel.listener.attached()[0].level, Level::Act);
            assert!(!client.is_broken());
            assert_eq!(limits.0, [], "{answer}");
        }
    }

    /// Attaches an agent as [`attaching`] does, and shows its prompt on `panel`.
    fn asking(
        bench: &mut Bench,
        panel: &mut Panel,
    ) -> std::thread::JoinHandle<
        Result<(slime_channel::Client, Option<Token>), slime_channel::ChannelError>,
    > {
        let attach = attaching(bench, None);
        let until = Instant::now() + PATIENCE;
        while bench.channel.listener.asked().is_none() {
            assert!(Instant::now() < until, "no agent asked");
            std::thread::sleep(Duration::from_millis(1));
        }
        bench.start(&mut Limits::default(), panel);
        attach
    }

    /// The editor that plays the game limits an agent there, attached or not yet, by the names that
    /// it gives itself: it acts no more, its keys come up, or it is let go and comes back by no
    /// pass; no agent limits another, whatever let it in.
    #[test]
    fn the_editor_alone_limits_an_agent_in_the_game_that_it_plays() {
        let mut bench = Bench::new();
        let limit = |agent: &str, to| Request::LimitAgent {
            agent: agent.to_owned(),
            client: agent.to_owned(),
            to,
        };
        let (one, _) = bench.agent("one", Level::Act);
        let (two, _) = bench.agent("two", Level::Everything);
        let pressed = Request::Press {
            key: "KeyW".to_owned(),
        };
        let sent = bench.ask(&one, &pressed, &mut Journal);
        assert!(matches!(replied(sent), Ok(Reply::Done)));
        let sent = bench.ask(&two, &limit("one", AgentLimit::Detached), &mut Journal);
        let (code, message) = refused(sent);
        assert_eq!(code, Fault::REFUSED, "{message}");
        assert!(message.contains("the person's"), "{message}");

        let told = |bench: &mut Bench, request: &Request| {
            let sent = bench.tool.send(request).expect("sent");
            bench.take(&mut Journal, &mut ());
            assert!(matches!(replied(sent), Ok(Reply::Done)));
            bench.start(&mut Journal, &mut ());
        };
        told(&mut bench, &limit("one", AgentLimit::LookOnly));
        assert!(!bench.host.hands.holds(KeyCode::KeyW));
        let levels = |bench: &Bench| -> Vec<Level> {
            let attached = bench.channel.listener.attached();
            attached.iter().map(|attached| attached.level).collect()
        };
        assert_eq!(levels(&bench), [Level::Look, Level::Everything]);
        told(&mut bench, &limit("one", AgentLimit::Detached));
        bench.until(|channel| channel.listener.attached().len() == 1);
        told(&mut bench, &limit("later", AgentLimit::Detached));
        for name in ["one", "later"] {
            let named = Named::new(name, "2");
            let pass = bench.token.for_agent(Level::Act, &named, &named);
            let address = bench.channel.listener.address();
            assert!(matches!(
                slime_channel::Client::connect(address, &pass, &named, &named),
                Err(slime_channel::ChannelError::Refused(_))
            ));
        }
        drop(two);
    }

    /// Attaches an agent named `claude`, carried by `an MCP server`, with `grant`, on a thread.
    fn attaching(
        bench: &Bench,
        grant: Option<Token>,
    ) -> std::thread::JoinHandle<
        Result<(slime_channel::Client, Option<Token>), slime_channel::ChannelError>,
    > {
        let address = bench.channel.listener.address().clone();
        std::thread::spawn(move || {
            let agent = slime_channel::Named::new("claude", "1");
            let server = slime_channel::Named::new("an MCP server", "1");
            slime_channel::Client::attach(&address, grant.as_ref(), &agent, &server, |_| {})
        })
    }

    /// A run without a window asks no one: an agent is refused, even one that the person granted
    /// always.
    #[test]
    fn a_run_without_a_window_asks_no_one() {
        let (grant, grants) = granted();
        let mut bench = Bench::granting(grants);
        bench.channel.windowed = false;
        bench.channel.set_listening(true);
        assert!(matches!(
            attaching(&bench, Some(grant)).join().expect("joined"),
            Err(slime_channel::ChannelError::Refused(_))
        ));
    }

    /// A grant lets an agent in only once the interface shows the mark: an agent that gives one
    /// before waits, even through a frame without an interface; the frame that shows the mark
    /// lets it in, without a prompt, and the mark names it.
    #[test]
    fn a_grant_lets_an_agent_in_only_once_the_mark_shows() {
        let (grant, grants) = granted();
        let mut bench = Bench::granting(grants);
        bench.channel.set_listening(true);
        let early = attaching(&bench, Some(grant));
        let until = Instant::now() + PATIENCE;
        while bench.channel.listener.asked().is_none() {
            assert!(Instant::now() < until, "the early agent waits");
            std::thread::sleep(Duration::from_millis(1));
        }
        struct Bare;
        impl Presentation for Bare {}
        bench.start(&mut Journal, &mut Bare);
        assert!(bench.channel.listener.asked().is_some(), "still waits");
        let mut panel = Panel::new();
        bench.start(&mut Journal, &mut panel);
        let (client, _) = early
            .join()
            .expect("joined")
            .expect("the grant welcomed it");
        assert!(!panel.ui.asks_person(TargetId::MAIN), "no prompt");
        bench.start(&mut Journal, &mut panel);
        assert!(panel.ui.element_by_path("agents-mark").is_some(), "marked");
        drop(client);
    }

    /// A grant of `claude`, carried by `an MCP server`, to the tests' executable, and the grants
    /// that keep it.
    fn granted() -> (Token, Grants) {
        let grant = Token::generate().expect("a token");
        let executable = std::env::current_exe()
            .expect("the tests' executable")
            .to_string_lossy()
            .into_owned();
        let mut grants = Grants::for_the_run();
        grants
            .grant(&grant, &executable, "claude", "an MCP server", Level::Act)
            .expect("kept");
        (grant, grants)
    }
}
