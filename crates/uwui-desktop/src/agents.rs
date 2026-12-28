//! The host's channel for agents, behind the feature `agents`: the listener that agents attach to
//! once the person turned listening on, the requests of uwui's families, the interface's and the
//! declared actions', served at each turn, and the prompt and the mark shown to the person
//! (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`,
//! `docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
//! Part of the host's core, tested without a window.
//!
//! At each turn, `crate::host` calls it in this order: [`Agents::serve`] after the person's input
//! and before the application's step, so that the step reads what an agent did as it reads the
//! person's; [`Agents::tend`] once the windows that the step opened or closed are known, before
//! their requests are made; [`Agents::check`] after each frame of the interface;
//! [`Agents::window_closed`] before a window's target goes; [`Agents::stop`] before the
//! application's last call. It costs nothing while the program does not listen, and a turn wakes
//! for it only when a connection has something for it.

use std::ffi::OsStr;
use std::path::PathBuf;
use std::task::Waker;
use std::time::Duration;

use uwui::agents::consent::{self, Person};
use uwui::agents::{Answer, WaitId, Waiting, Waits};
use uwui::host::TargetId;
use uwui::tree::Ui;
use uwui_agent::interface::{Reply, Request};
use uwui_agent::{Door, Fault, Level};
use uwui_agent_channel::{
    AGENTS_ENV_VAR, AGENTS_LISTEN, Families, Grants, Incoming, Listener, MAX_WAITS, Uwui,
    UwuiReply, UwuiRequest, busy, in_rounds, within,
};

use crate::app::Windows;

/// How long a turn spends taking the agents' requests, past one of each connection: the rest wait
/// for the next turn, which runs at once, so that a busy agent does not drop the frames of a person
/// who uses the program. The engine's own, a little over a tenth of a frame at 240 Hz
/// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
const REQUESTS_BUDGET: Duration = Duration::from_micros(500);

/// What an agent's act is refused with while the prompt asks the person.
const ASKS_PERSON: &str = "the program asks the person whether an agent may drive it: no agent's \
                           act is taken until the person answered";

/// What an agent's act is refused with while no window shows the mark of the agents attached.
const NO_WINDOW: &str = "no window of the program shows now that an agent is attached: no agent's \
                         act is taken until one does";

/// What a capture is refused with.
const NO_CAPTURE: &str = "a program on uwui's desktop host gives no capture of its windows yet";

/// What a turn did for the agents ([`Agents::serve`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Served {
    /// Whether it took a request, whose answer may wait for a frame, a hidden window's too: the
    /// host has each window run one, as an event from outside does, whichever turn took it.
    pub(crate) took: bool,
    /// Whether an agent acted, on the interface or by a declared action, whose outputs the host then serves as after the
    /// person's input.
    pub(crate) acted: bool,
}

/// The channel for agents of a run.
pub(crate) struct Agents {
    /// The program, as the prompt and its address name it: its executable's file, without its
    /// extension.
    program: String,
    /// Where the person's grants are kept, in the application's directory; none where the
    /// environment names no state directory, and they last the run.
    grants: Option<PathBuf>,
    /// Wakes the host's loop from a connection's thread.
    waker: Waker,
    /// Whether the person or the application turned listening on.
    wanted: bool,
    /// The listener, from the first time that listening was turned on.
    listener: Option<Listener<Uwui>>,
    /// The prompt and the marks.
    person: Person,
    /// The waits on the interface that uwui holds, and their requests in the order that they came,
    /// each with its target.
    waits: Waits,
    held: Vec<(Incoming<Uwui>, WaitId, TargetId)>,
    /// The window that last took the keyboard's focus, where a prompt opens first.
    active: Option<TargetId>,
    /// Whether a window showed at the last turn, with the mark of the agents attached.
    marked: bool,
}

impl Agents {
    /// The channel of the run of the application `app_id`, which wakes the host through `waker`:
    /// it listens at once where the environment says `UWUI_AGENTS=listen`, as the person starts
    /// it, else once the application asks ([`Windows::listen_for_agents`]).
    pub(crate) fn new(app_id: &str, waker: Waker) -> Self {
        let program = std::env::current_exe()
            .ok()
            .and_then(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let grants = crate::crash::application_directory(app_id)
            .map(|directory| directory.join("agent-grants.kdl"));
        let mut agents = Self::listening_as(program, grants, waker);
        if listens_from_the_start(std::env::var_os(AGENTS_ENV_VAR).as_deref()) {
            agents.set_listening(true);
        }
        agents
    }

    /// The channel of the program `program`, its grants kept at `grants`, which does not listen
    /// yet.
    fn listening_as(program: String, grants: Option<PathBuf>, waker: Waker) -> Self {
        Self {
            person: Person::new(program.as_str()),
            program,
            grants,
            waker,
            wanted: false,
            listener: None,
            waits: Waits::default(),
            held: Vec::new(),
            active: None,
            marked: false,
        }
    }

    /// Listens for the agents that the person allows, or asks no one from now on: the agents
    /// attached stay. A program that cannot listen says so in the log, and tries again the next
    /// time that it is asked.
    fn set_listening(&mut self, listen: bool) {
        self.wanted = listen;
        if let Some(listener) = &self.listener {
            listener.set_asks(listen);
        } else if listen {
            let waker = self.waker.clone();
            let opened = Listener::open(
                None,
                Door::asking(),
                self.open_grants(),
                &self.program,
                move || waker.wake_by_ref(),
            );
            match opened {
                Ok(listener) => {
                    tracing::info!(address = %listener.address(), "the program listens for agents");
                    self.listener = Some(listener);
                }
                Err(error) => {
                    tracing::error!(%error, "the program cannot listen for agents");
                }
            }
        }
    }

    /// The grants that the person gave agents on this application; for the run alone where they
    /// cannot be kept or read, which the log says.
    fn open_grants(&self) -> Grants {
        let Some(path) = &self.grants else {
            tracing::warn!("no state directory: the grants of agents last this run");
            return Grants::for_the_run();
        };
        Grants::open(path.clone()).unwrap_or_else(|error| {
            tracing::warn!(%error, "the grants of agents are not read, and last this run");
            Grants::for_the_run()
        })
    }

    /// Whether it listens for agents, and asks the person about each that comes.
    pub(crate) fn listening(&self) -> bool {
        self.wanted && self.listener.is_some()
    }

    /// Whether a request waits for the next turn, which the last one's budget left.
    pub(crate) fn waiting(&self) -> bool {
        self.listener.as_ref().is_some_and(Listener::waiting)
    }

    /// The window of `target` took the keyboard's focus.
    pub(crate) fn focused(&mut self, target: TargetId) {
        self.active = Some(target);
    }

    /// After the person's input: does what the person decided at the prompt and the marks of `ui`,
    /// answers the waits that their tools cancelled, then takes the requests that came, within the
    /// budget, on the windows of `windows` that stay open; gives what it did.
    pub(crate) fn serve(&mut self, ui: &mut Ui, windows: &Windows) -> Served {
        let mut served = Served::default();
        let Some(listener) = &self.listener else {
            return served;
        };
        for decision in self.person.decisions(ui) {
            listener.decide(decision);
        }
        for (incoming, wait, _) in self
            .held
            .extract_if(.., |(incoming, ..)| incoming.cancelled())
        {
            self.waits.cancel(ui, wait);
            incoming.cancel();
        }
        in_rounds(
            self,
            REQUESTS_BUDGET,
            |agents| {
                let listener = agents.listener.as_ref();
                listener.map(Listener::round).unwrap_or_default()
            },
            |agents, incoming, share| {
                served.took = true;
                served.acted |= Uwui::asks(incoming.request()) != Level::Look;
                agents.take(ui, windows, incoming, share);
            },
        );
        served
    }

    /// Answers `incoming`, or holds it while it waits; a list's page takes at most `share` of
    /// time, past its floor.
    fn take(&mut self, ui: &mut Ui, windows: &Windows, incoming: Incoming<Uwui>, share: Duration) {
        let reply = match incoming.request() {
            UwuiRequest::Interface(Request::Wait { .. }) => {
                self.wait(ui, windows, incoming, share);
                return;
            }
            request => self.answer(ui, request, &incoming, share),
        };
        if reply.is_ok() {
            log(&incoming);
        }
        incoming.answer(reply);
    }

    /// The answer to `request`, that of `incoming`, which waits for nothing.
    fn answer(
        &self,
        ui: &mut Ui,
        request: &UwuiRequest,
        incoming: &Incoming<Uwui>,
        share: Duration,
    ) -> Result<UwuiReply, Fault> {
        let refused = |why: &str| Err(Fault::new(Fault::REFUSED, why));
        if Uwui::asks(request) != Level::Look {
            // On every window, the one that asks or not: the person's answer comes first.
            if self.person.asks() {
                return refused(ASKS_PERSON);
            }
            if !self.marked {
                return refused(NO_WINDOW);
            }
        }
        let (agent, page) = (incoming.session(), incoming.page());
        match request {
            UwuiRequest::Interface(Request::CaptureElement { .. }) => refused(NO_CAPTURE),
            UwuiRequest::Interface(request) => {
                match uwui::agents::answer(ui, request, agent, page, within(share))? {
                    Answer::Reply(reply) => Ok(reply.into()),
                    _ => refused(NO_CAPTURE),
                }
            }
            UwuiRequest::Actions(request) => {
                Ok(uwui::agents::actions::answer(ui, request, agent, page, within(share))?.into())
            }
        }
    }

    /// Asks uwui the wait on a window's elements that `incoming` makes: answers it when it is met
    /// now, or refused, on a target that no window of `windows` shows, whose frames would never
    /// check it; else holds it until [`Agents::check`] finds it met, but past [`MAX_WAITS`] of its
    /// connection, answered `BUSY`.
    fn wait(&mut self, ui: &mut Ui, windows: &Windows, incoming: Incoming<Uwui>, share: Duration) {
        let UwuiRequest::Interface(request @ Request::Wait { target, .. }) = incoming.request()
        else {
            unreachable!("only waits are asked of uwui's waits");
        };
        let target = TargetId(*target);
        if windows.get(target).is_none() {
            let message = format!("no window of the program shows target {}", target.0);
            incoming.answer(Err(Fault::new(Fault::REFUSED, message)));
            return;
        }
        let page = incoming.page();
        match uwui::agents::wait(ui, &mut self.waits, request, page, within(share)) {
            Ok(Waiting::Reply(reply)) => incoming.answer(Ok(reply.into())),
            Ok(Waiting::Held(wait)) => {
                let holds = self.held.iter().map(|(held, ..)| held);
                let holds = holds.filter(|held| held.same_connection(&incoming));
                if holds.filter(|held| !held.cancelled()).count() >= MAX_WAITS {
                    self.waits.cancel(ui, wait);
                    incoming.answer(Err(busy()));
                } else {
                    self.held.push((incoming, wait, target));
                }
            }
            // A way of waiting that uwui gained and that the host does not hold yet.
            Ok(_) => incoming.answer(Err(Fault::new(
                Fault::NO_METHOD,
                "the host does not hold this wait of the interface yet",
            ))),
            Err(fault) => incoming.answer(Err(fault)),
        }
    }

    /// Before a turn's frames, `shown` the targets of the windows that the platform sized: turns
    /// listening on or off as the application asked of `windows`, and tells it whether it listens;
    /// then shows the person the prompt on the window that they last used, for which it asks the
    /// system for their attention, and a mark on each window while an agent is attached. While no
    /// window shows, a grant lets no agent in, which no mark would name, and the agents wait; those
    /// attached read the interface, but act on nothing.
    pub(crate) fn tend(&mut self, ui: &mut Ui, windows: &mut Windows, shown: &[TargetId]) {
        if let Some(listen) = windows.take_agents_asked() {
            self.set_listening(listen);
        }
        windows.set_agents_listening(self.listening());
        let Some(listener) = &self.listener else {
            return;
        };
        self.marked = !shown.is_empty();
        listener.set_marked(self.marked);
        let mut targets = shown.to_vec();
        // The window last used first, the others in their order.
        targets.sort_by_key(|&target| self.active != Some(target));
        let (asked, attached) = (listener.asked(), listener.attached());
        if let Some(target) = self.person.show(ui, &targets, asked.as_ref(), &attached)
            && let Some(window) = windows.get_mut(target)
        {
            window.request_attention();
        }
    }

    /// After `target`'s frame: answers the waits on its elements that uwui finds met.
    pub(crate) fn check(&mut self, ui: &mut Ui, target: TargetId) {
        if self.held.is_empty() {
            return;
        }
        let met = self.waits.check(ui, target).met;
        let share = REQUESTS_BUDGET / u32::try_from(met.len().max(1)).unwrap_or(u32::MAX);
        for met in met {
            let Some(at) = self.held.iter().position(|(_, wait, _)| *wait == met.wait) else {
                continue;
            };
            let (incoming, ..) = self.held.remove(at);
            // A wait changes nothing: cancelled, it is answered so, whatever it found.
            if incoming.cancelled() {
                incoming.cancel();
                continue;
            }
            let UwuiRequest::Interface(request) = incoming.request() else {
                unreachable!("only waits on the interface are held");
            };
            let page = incoming.page();
            let reply: Result<Reply, Fault> =
                uwui::agents::met(ui, request, &met, page, within(share));
            incoming.answer(reply.map(UwuiReply::from));
        }
    }

    /// The window of `target` closes, its target whole still: the waits on it are refused, which
    /// no frame would check again.
    pub(crate) fn window_closed(&mut self, ui: &mut Ui, target: TargetId) {
        for (incoming, wait, _) in self.held.extract_if(.., |(.., on)| *on == target) {
            self.waits.cancel(ui, wait);
            incoming.answer(Err(Fault::new(
                Fault::REFUSED,
                format!("the window of target {} closed", target.0),
            )));
        }
        if self.active == Some(target) {
            self.active = None;
        }
    }

    /// The run ends: lets go the waits that uwui holds on `ui`, and stops listening, each request
    /// held or to come answered that the program stopped.
    pub(crate) fn stop(mut self, ui: &mut Ui) {
        self.waits.clear(Some(ui));
        self.held.clear();
    }
}

/// Logs what the agent of `incoming` did, once it did it: its act on the interface, or the declared
/// action that it asked for, by its name; never what it gave them, as agents read logs.
fn log(incoming: &Incoming<Uwui>) {
    let did = match incoming.request() {
        UwuiRequest::Interface(request) => request.told(),
        UwuiRequest::Actions(request) => request.told(),
    };
    if let Some(did) = did {
        let agent = incoming.agent();
        tracing::info!(agent = %consent::shown_name(&agent.agent.name), session = agent.session, "an agent {did}");
    }
}

/// Whether `value`, that of `UWUI_AGENTS` in the environment, has the program listen as it starts:
/// `listen`, and no other.
fn listens_from_the_start(value: Option<&OsStr>) -> bool {
    value.is_some_and(|value| value == AGENTS_LISTEN)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::task::Wake;
    use std::thread::{self, JoinHandle};
    use std::time::Instant;

    use uwui::action::{ActionKind, Origin};
    use uwui::declaration::{Actions, Declaration};
    use uwui::host::{Event, Input, TargetSize};
    use uwui::input::{ButtonState, MouseButton, Pointer};
    use uwui::text::Fonts;
    use uwui::time::{EventTime, FrameShown, Instant as UiInstant};
    use uwui::tree::{Element, RootSettings};
    use uwui_agent::actions;
    use uwui_agent::interface::Action;
    use uwui_agent::{Level, Named};
    use uwui_agent_channel::{ChannelError, Client, Pending, Token};
    use uwui_windowing::Activation;

    use super::*;
    use crate::app::WindowSettings;

    /// How long a test waits for what a thread of the listener does, past which it fails.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// Wakes the thread that made it, as a connection wakes the host's loop.
    struct Unparks(thread::Thread);

    impl Wake for Unparks {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    /// An agent's connection, or why it has none, with the grant that the person gave.
    type Attached = Result<(Client<Uwui>, Option<Token>), ChannelError>;

    /// The host's turns, run by hand, over an interface of a button, `open`, on each window.
    struct Bench {
        agents: Agents,
        ui: Ui,
        windows: Windows,
        now: Duration,
    }

    impl Bench {
        /// A program that the person turned listening on, its grants for the run, of one window.
        /// None where the environment gives no directory for sockets: the channel cannot listen
        /// there.
        fn new() -> Option<Self> {
            if cfg!(target_os = "linux") && std::env::var_os("XDG_RUNTIME_DIR").is_none() {
                return None;
            }
            let waker = Waker::from(Arc::new(Unparks(thread::current())));
            let mut ui = Ui::new(Fonts::new());
            let save = Declaration::new("file.save", "Save", "file").described("Saves.");
            let declared = Actions::new([
                save.for_agents(),
                Declaration::new("file.listen", "Let agents in", "file"),
            ]);
            ui.set_actions(declared.expect("a set"));
            let mut bench = Self {
                agents: Agents::listening_as("a test of uwui-desktop".to_owned(), None, waker),
                ui,
                windows: Windows::new(WindowSettings::new("a window", "org.example.Test")),
                now: Duration::from_secs(1),
            };
            bench.shows(TargetId::MAIN);
            assert!(!bench.windows.listens_for_agents());
            bench.windows.listen_for_agents(true);
            bench.turn();
            assert!(bench.windows.listens_for_agents(), "it listens");
            Some(bench)
        }

        /// Adds the button on `target`.
        fn shows(&mut self, target: TargetId) {
            let size = TargetSize::new([400, 300], 1.0).expect("a size");
            self.ui.set_target_size(target, size);
            let settings = RootSettings::on(target);
            let root = self.ui.add_root("main", settings, |s| s);
            self.ui.build(root, 0, |children| {
                children.add("open", Element::button("Open"), |_| {});
            });
        }

        /// One turn of the host, as `crate::host` runs it, each window drawn.
        fn turn(&mut self) -> Served {
            let served = self.agents.serve(&mut self.ui, &self.windows);
            let shown: Vec<TargetId> = self.windows.iter().map(|window| window.target()).collect();
            self.agents.tend(&mut self.ui, &mut self.windows, &shown);
            for target in shown {
                self.ui.set_frame_shown(target, self.frame());
                self.ui.frame(target);
                self.agents.check(&mut self.ui, target);
            }
            served
        }

        fn at(&self) -> UiInstant {
            UiInstant::from_nanos(u64::try_from(self.now.as_nanos()).expect("a time"))
        }

        fn frame(&self) -> FrameShown {
            FrameShown::simulated(self.at())
        }

        /// Runs turns, woken as the connections wake the host, until `done` holds.
        fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
            let deadline = Instant::now() + PATIENCE;
            loop {
                self.turn();
                if done(self) {
                    return;
                }
                assert!(Instant::now() < deadline, "{what}");
                thread::park_timeout(Duration::from_millis(5));
            }
        }

        /// Asks to attach, on a thread of its own, which waits for the person.
        fn attaching(&self) -> JoinHandle<Attached> {
            self.attaching_with(None)
        }

        /// Asks to attach with `grant`.
        fn attaching_with(&self, grant: Option<Token>) -> JoinHandle<Attached> {
            let listener = self.agents.listener.as_ref().expect("listening");
            let address = listener.address().clone();
            let named = Named::new("claude", "1");
            thread::spawn(move || Client::attach(&address, grant.as_ref(), &named, &named, |_| {}))
        }

        /// The person's click on the element at `path`, on `target`, a second later.
        fn click(&mut self, path: &str, target: TargetId) {
            self.now += Duration::from_secs(1);
            self.turn();
            let element = self.ui.element_by_path(path).expect("the element");
            let rect = self.ui.rect(element).expect("laid out");
            let moved = Input::PointerMoved {
                pointer: Pointer::MOUSE,
                x: rect.x + rect.width / 2.0,
                y: rect.y + rect.height / 2.0,
            };
            let button = |state| Input::PointerButton {
                pointer: Pointer::MOUSE,
                button: MouseButton::Left,
                state,
            };
            let time = EventTime::simulated(self.at());
            for input in [
                moved,
                button(ButtonState::Pressed),
                button(ButtonState::Released),
            ] {
                let _ = self.ui.event(Event::new(target, time, input));
            }
        }

        /// An agent attached, as the person allows it to act this time.
        fn attached(&mut self) -> Client<Uwui> {
            let attaching = self.attaching();
            self.until("no agent asked", |bench| bench.agents.person.asks());
            self.click("agents-prompt/panel/texts/may/level/act", TargetId::MAIN);
            self.click("agents-prompt/panel/buttons/allow-once", TargetId::MAIN);
            self.until("the prompt stays", |bench| !bench.agents.person.asks());
            let (client, grant) = attaching.join().expect("joined").expect("let in");
            assert!(grant.is_none(), "this time alone");
            client
        }

        /// The agent that waits for the person's answer.
        fn asked(&self) -> Option<uwui_agent::Agent> {
            self.agents.listener.as_ref().expect("listening").asked()
        }

        /// Waits until a request came, which the next turn takes.
        fn came(&self) {
            let deadline = Instant::now() + PATIENCE;
            while !self.agents.waiting() {
                assert!(Instant::now() < deadline, "no request came");
                thread::park_timeout(Duration::from_millis(5));
            }
        }

        /// Sends `request`, and runs turns until the host took it.
        fn sent(
            &mut self,
            client: &Client<Uwui>,
            request: &(impl Clone + Into<UwuiRequest>),
        ) -> Pending<Uwui> {
            let pending = client.send(&request.clone().into()).expect("sent");
            self.came();
            self.turn();
            pending
        }

        /// What the host answers `request`.
        fn answer(&mut self, client: &Client<Uwui>, request: &Request) -> Result<Reply, Fault> {
            outcome(self.sent(client, request))
        }

        /// What the host answers an agent that asks the declared action `name`.
        fn run(&mut self, client: &Client<Uwui>, name: &str) -> Result<actions::Reply, Fault> {
            let run = actions::Request::Run {
                name: name.to_owned(),
                arguments: BTreeMap::new(),
                target: None,
            };
            self.actions(client, &run)
        }

        /// What the host answers `request`, of the declared actions.
        fn actions(
            &mut self,
            client: &Client<Uwui>,
            request: &actions::Request,
        ) -> Result<actions::Reply, Fault> {
            let answered = self.sent(client, request).wait_for(PATIENCE);
            match answered.expect("answered").0? {
                UwuiReply::Actions(reply) => Ok(reply),
                other => panic!("another family's: {other:?}"),
            }
        }
    }

    fn outcome(pending: Pending<Uwui>) -> Result<Reply, Fault> {
        match pending.wait_for(PATIENCE).expect("answered").0? {
            UwuiReply::Interface(reply) => Ok(reply),
            other => panic!("another family's: {other:?}"),
        }
    }

    fn refused(reply: Result<impl std::fmt::Debug, Fault>) -> String {
        let fault = reply.expect_err("refused");
        assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
        fault.message
    }

    fn press() -> Request {
        Request::Act {
            element: "main/open".to_owned(),
            action: Action::Press,
        }
    }

    /// A wait for a button named `name` on `target`.
    fn wait_for(name: &str, target: TargetId) -> Request {
        Request::Wait {
            target: target.0,
            role: "button".to_owned(),
            name: name.to_owned(),
            holding: Vec::new(),
            lacking: Vec::new(),
            absent: false,
            after: None,
            limit: None,
            bytes: None,
        }
    }

    /// An agent waits for the person, whose click lets it in; it then drives the interface, is
    /// refused a capture, and is let go from the mark, which goes with it.
    #[test]
    fn an_agent_drives_the_interface_once_the_person_allowed_it() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        assert_eq!(bench.answer(&client, &press()), Ok(Reply::Done));
        assert_eq!(bench.ui.take_actions().len(), 1, "the program reads it");
        let capture = Request::CaptureElement {
            element: "main/open".to_owned(),
        };
        assert_eq!(refused(bench.answer(&client, &capture)), NO_CAPTURE);

        let listener = bench.agents.listener.as_ref().expect("listening");
        let session = listener.attached()[0].agent.session;
        bench.click(
            &format!("agents-mark/panel/#{session}/detach"),
            TargetId::MAIN,
        );
        bench.until("still marked", |bench| {
            bench.ui.element_by_path("agents-mark").is_none()
        });
        let deadline = Instant::now() + PATIENCE;
        while !client.is_broken() {
            assert!(Instant::now() < deadline, "still attached");
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// The first page of every declared action.
    fn every() -> actions::Request {
        actions::Request::List {
            text: String::new(),
            cursor: None,
            limit: None,
            bytes: None,
        }
    }

    /// An agent reads the actions that the program declares and runs one by its name, which the
    /// program takes at the same turn as the agent's; the person's alone and one that it does not
    /// declare are refused for what they are, not for the agent's level.
    #[test]
    fn an_agent_runs_the_declared_actions_but_the_person_s() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let listed = bench.actions(&client, &every());
        let Ok(actions::Reply::Actions { actions, .. }) = listed else {
            panic!("{listed:?}");
        };
        let asks: Vec<_> = actions
            .iter()
            .map(|action| (action.name.as_str(), action.asks.as_str()))
            .collect();
        assert_eq!(asks, [("file.save", "act"), ("file.listen", "person")]);

        let run = actions::Request::Run {
            name: "file.save".to_owned(),
            arguments: BTreeMap::new(),
            target: Some(0),
        };
        let pending = client.send(&run.into()).expect("sent");
        bench.came();
        assert!(bench.turn().acted, "the host serves what it did");
        let ran = pending.wait_for(PATIENCE).expect("answered").0;
        assert_eq!(ran, Ok(actions::Reply::ran(actions::GIVEN).into()));
        let given = bench.ui.take_actions();
        assert_eq!(given.len(), 1, "{given:?}");
        assert!(matches!(&given[0].kind, ActionKind::Run(call) if call.name() == "file.save"));
        assert!(matches!(given[0].origin, Origin::Agent(_)));

        let why = refused(bench.run(&client, "file.listen"));
        assert!(why.contains("the person's alone"), "{why}");
        let why = refused(bench.run(&client, "file.erase"));
        assert!(why.contains("declares no action"), "{why}");
        assert_eq!(bench.ui.take_actions(), []);
    }

    /// An agent let in to look, as the prompt has it unless the person chooses otherwise, reads the
    /// interface and changes nothing of it: the mark says that it asked, no prompt opens, and it
    /// acts once the person lets it from there, until they take that back.
    #[test]
    fn an_agent_let_in_to_look_acts_once_the_person_lets_it() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let attaching = bench.attaching();
        bench.until("no agent asked", |bench| bench.agents.person.asks());
        bench.click("agents-prompt/panel/buttons/allow-once", TargetId::MAIN);
        bench.until("the prompt stays", |bench| !bench.agents.person.asks());
        let (client, _) = attaching.join().expect("joined").expect("let in");
        assert_eq!(client.level(), Some(Level::Look));
        let read = bench.answer(&client, &wait_for("Open", TargetId::MAIN));
        assert!(matches!(read, Ok(Reply::Waited { .. })), "{read:?}");

        let listener = bench.agents.listener.as_ref().expect("listening");
        let session = listener.attached()[0].agent.session;
        let asked = format!("agents-mark/panel/#{session}/asked");
        let marked = |bench: &Bench| bench.ui.element_by_path(&asked).is_some();
        let denied = |bench: &mut Bench| {
            let fault = bench.answer(&client, &press()).expect_err("it looks alone");
            assert_eq!(fault.code, Fault::NOT_ALLOWED, "{fault:?}");
            let fault = bench.run(&client, "file.save").expect_err("nor runs");
            assert_eq!(fault.code, Fault::NOT_ALLOWED, "{fault:?}");
            assert_eq!(bench.ui.take_actions(), [], "nothing reached the program");
        };
        assert!(!marked(&bench));
        denied(&mut bench);
        bench.until("the mark says nothing", marked);
        assert!(!bench.agents.person.asks(), "no prompt opens");

        let level = |key: &str| format!("agents-mark/panel/#{session}/level/{key}");
        bench.click(&level("act"), TargetId::MAIN);
        bench.until("it still says so", |bench| !marked(bench));
        assert_eq!(bench.answer(&client, &press()), Ok(Reply::Done));
        assert_eq!(bench.ui.take_actions().len(), 1, "the program reads it");
        bench.click(&level("look"), TargetId::MAIN);
        bench.turn();
        denied(&mut bench);
    }

    /// While the prompt asks the person, on the window that they last used, the agent attached
    /// reads and waits but does nothing, on the other window neither; refused, the one that asked
    /// comes in no more, and the other acts again. A program that stopped listening keeps it.
    #[test]
    fn no_agent_acts_while_the_prompt_asks_the_person() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let side = bench
            .windows
            .open(WindowSettings::new("another", "org.example.Test"));
        bench.shows(side);
        bench.agents.focused(side);
        let asking = bench.attaching();
        bench.until("no prompt", |bench| bench.ui.asks_person(side));
        assert!(!bench.ui.asks_person(TargetId::MAIN), "one prompt alone");
        assert_eq!(refused(bench.answer(&client, &press())), ASKS_PERSON);
        assert_eq!(refused(bench.run(&client, "file.save")), ASKS_PERSON);
        assert_eq!(bench.ui.take_actions(), []);
        assert!(bench.actions(&client, &every()).is_ok(), "it lists nothing");
        let met = bench.answer(&client, &wait_for("Open", TargetId::MAIN));
        assert!(matches!(met, Ok(Reply::Waited { .. })), "{met:?}");

        bench.click("agents-prompt/panel/buttons/refuse", side);
        bench.until("the prompt stays", |bench| !bench.agents.person.asks());
        assert!(asking.join().expect("joined").is_err(), "refused");
        bench.windows.listen_for_agents(false);
        bench.turn();
        assert!(!bench.windows.listens_for_agents());
        assert_eq!(bench.answer(&client, &press()), Ok(Reply::Done));
    }

    /// A wait held is answered after the frame that meets it; one on a window that closes, or that
    /// no window shows, is refused, and the run's end answers those that stay.
    #[test]
    fn a_wait_is_answered_by_its_window_s_frames_and_refused_as_it_closes() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let side = bench
            .windows
            .open(WindowSettings::new("another", "org.example.Test"));
        bench.shows(side);
        let met = bench.sent(&client, &wait_for("Save", TargetId::MAIN));
        let closed = bench.sent(&client, &wait_for("Save", side));
        let stopped = bench.sent(&client, &wait_for("Never", TargetId::MAIN));
        assert_eq!(bench.agents.held.len(), 3);
        let absent = bench.answer(&client, &wait_for("Save", TargetId(9)));
        assert!(refused(absent).contains("target 9"));

        let root = bench.ui.element_by_path("main").expect("the root");
        bench.ui.build(root, 1, |children| {
            children.add("save", Element::button("Save"), |_| {});
        });
        bench.turn();
        let Ok(Reply::Waited { elements, .. }) = outcome(met) else {
            panic!("not met");
        };
        assert_eq!(elements.len(), 1, "{elements:?}");
        bench.agents.window_closed(&mut bench.ui, side);
        assert!(refused(outcome(closed)).contains("closed"));
        assert_eq!(bench.agents.held.len(), 1);
        let Bench { agents, mut ui, .. } = bench;
        agents.stop(&mut ui);
        let fault = outcome(stopped).expect_err("the program stopped");
        assert!(fault.message.contains("stopped"), "{fault:?}");
    }

    /// A turn that takes a request says so, the one that takes what the last left too, so that the
    /// host has a hidden window run the frame that answers it; one that takes none says nothing.
    #[test]
    fn every_turn_that_takes_a_request_says_so() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        assert_eq!(bench.turn(), Served::default());
        // More than one turn takes: each page reads the whole list, whose name matches nothing.
        let root = bench.ui.element_by_path("main").expect("the root");
        bench.ui.build(root, 1, |children| {
            for at in 0..4_000_u64 {
                children.add(at, Element::button(format!("Row {at}")), |_| {});
            }
        });
        bench.turn();
        let page = Request::Elements {
            role: String::new(),
            name: "no such name".to_owned(),
            cursor: None,
            limit: None,
            bytes: None,
        };
        let page = page.into();
        let mut sent = Vec::new();
        for _ in 0..4 {
            sent.push(client.send(&page).expect("sent"));
        }
        let press = Request::Act {
            element: "main/#1".to_owned(),
            action: Action::Press,
        };
        let pressed = client.send(&press.into()).expect("sent");
        let deadline = Instant::now() + PATIENCE;
        let mut acted = false;
        while !acted {
            bench.came();
            let served = bench.turn();
            assert!(served.took, "a request waited");
            acted = served.acted;
            assert!(Instant::now() < deadline, "the act is never taken");
        }
        assert_eq!(outcome(pressed), Ok(Reply::Done));
        for page in sent {
            assert!(outcome(page).is_ok());
        }
        assert_eq!(bench.turn(), Served::default(), "at rest again");
    }

    /// While no window shows a mark, a grant lets no agent in: it waits, and comes in without a
    /// prompt once one shows.
    #[test]
    fn a_grant_lets_an_agent_in_only_where_a_window_shows_the_mark() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let attaching = bench.attaching();
        bench.until("no agent asked", |bench| bench.agents.person.asks());
        bench.click("agents-prompt/panel/buttons/allow-always", TargetId::MAIN);
        bench.until("the prompt stays", |bench| !bench.agents.person.asks());
        let (client, grant) = attaching.join().expect("joined").expect("let in");
        let grant = grant.expect("always");
        drop(client);
        bench.until("still attached", |bench| {
            let listener = bench.agents.listener.as_ref().expect("listening");
            listener.attached().is_empty()
        });

        bench.agents.tend(&mut bench.ui, &mut bench.windows, &[]);
        let again = bench.attaching_with(Some(grant));
        let deadline = Instant::now() + PATIENCE;
        while bench.asked().is_none() {
            assert!(!again.is_finished(), "let in, no window marked");
            assert!(Instant::now() < deadline, "it never came");
            thread::sleep(Duration::from_millis(1));
        }
        bench.agents.tend(&mut bench.ui, &mut bench.windows, &[]);
        assert!(bench.asked().is_some(), "it waits while none shows");
        bench.turn();
        assert!(!bench.agents.person.asks(), "no prompt");
        let (_client, _) = again.join().expect("joined").expect("its grant holds");
        bench.turn();
        assert!(bench.ui.element_by_path("agents-mark").is_some(), "marked");
    }

    /// While no window shows its mark, an agent attached reads, and acts on nothing, until one does.
    #[test]
    fn an_agent_attached_acts_only_while_a_window_shows_its_mark() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let cancel = Request::Act {
            element: String::new(),
            action: Action::Cancel,
        };
        assert_eq!(bench.answer(&client, &cancel), Ok(Reply::Done));
        let _ = bench.ui.take_actions();
        bench.windows.remove(TargetId::MAIN);
        bench.agents.window_closed(&mut bench.ui, TargetId::MAIN);
        bench.ui.remove_target(TargetId::MAIN);
        bench.turn();
        assert_eq!(refused(bench.answer(&client, &cancel)), NO_WINDOW);
        assert_eq!(refused(bench.run(&client, "file.save")), NO_WINDOW);
        assert!(bench.actions(&client, &every()).is_ok(), "it lists nothing");
        assert!(bench.ui.take_actions().is_empty(), "the program reads it");
        let reads = Request::Elements {
            role: String::new(),
            name: String::new(),
            cursor: None,
            limit: None,
            bytes: None,
        };
        assert!(bench.answer(&client, &reads).is_ok(), "it reads nothing");

        let settings = WindowSettings::new("another", "org.example.Test");
        let target = bench.windows.open(settings);
        bench.shows(target);
        bench.turn();
        assert_eq!(bench.answer(&client, &cancel), Ok(Reply::Done));
    }

    /// A prompt asks the system for the person's attention on its window, once; its window closed,
    /// it opens on another in the same turn, where no agent acts either, and the person's click
    /// there lets the agent in.
    #[test]
    fn a_prompt_asks_for_attention_and_follows_the_windows() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let side = bench
            .windows
            .open(WindowSettings::new("another", "org.example.Test"));
        bench.shows(side);
        bench.agents.focused(side);
        let attention = |bench: &mut Bench, target| {
            let window = bench.windows.get_mut(target).expect("open");
            matches!(
                window.take_requests().activation,
                Some(Activation::Attention)
            )
        };
        let _ = attention(&mut bench, TargetId::MAIN);
        let asking = bench.attaching();
        bench.until("no prompt", |bench| bench.ui.asks_person(side));
        assert!(attention(&mut bench, side), "asked for as it opens");
        assert!(!attention(&mut bench, TargetId::MAIN));
        bench.turn();
        assert!(!attention(&mut bench, side), "once");

        bench.windows.remove(side);
        bench.agents.window_closed(&mut bench.ui, side);
        bench.ui.remove_target(side);
        assert_eq!(bench.agents.active, None);
        assert_eq!(refused(bench.answer(&client, &press())), ASKS_PERSON);
        assert!(bench.ui.asks_person(TargetId::MAIN), "on the other window");
        assert!(attention(&mut bench, TargetId::MAIN));
        bench.click("agents-prompt/panel/buttons/allow-once", TargetId::MAIN);
        bench.until("the prompt stays", |bench| !bench.agents.person.asks());
        assert!(asking.join().expect("joined").is_ok(), "let in");
        assert_eq!(bench.answer(&client, &press()), Ok(Reply::Done));
    }

    /// A wait that its tool cancels is answered so at the next turn, and gives its place to
    /// another; one past what a connection may hold is answered busy.
    #[test]
    fn waits_are_cancelled_and_bounded() {
        let Some(mut bench) = Bench::new() else {
            return;
        };
        let client = bench.attached();
        let never = wait_for("Never", TargetId::MAIN);
        let held: Vec<_> = (0..MAX_WAITS)
            .map(|_| bench.sent(&client, &never))
            .collect();
        assert_eq!(bench.agents.held.len(), MAX_WAITS);
        let past = bench.answer(&client, &never).expect_err("past the bound");
        assert_eq!(past.code, Fault::BUSY, "{past:?}");

        held[0].cancel();
        bench.until("still held", |bench| bench.agents.held.len() < MAX_WAITS);
        let first = held.into_iter().next().expect("held");
        assert!(matches!(
            first.wait_for(PATIENCE),
            Err(ChannelError::Cancelled)
        ));
        let _again = bench.sent(&client, &never);
        assert_eq!(bench.agents.held.len(), MAX_WAITS, "its place is taken");
    }

    #[test]
    fn listen_alone_opens_the_door_as_the_program_starts() {
        assert!(listens_from_the_start(Some(OsStr::new("listen"))));
        for value in [None, Some(""), Some("1"), Some("Listen"), Some("listen ")] {
            assert!(!listens_from_the_start(value.map(OsStr::new)), "{value:?}");
        }
    }
}
