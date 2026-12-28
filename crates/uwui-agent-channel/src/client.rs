//! A tool's end: it starts a program with a token, connects to it, and asks.

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader};
use std::marker::PhantomData;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use uwui_agent::{
    AgentError, CORE_VERSION, Family, Fault, FromProgram, Hello, Level, Limits, Named, Reader,
    Refusal, ToolSession, Value, Welcome,
};

use crate::address::Address;
use crate::error::ChannelError;
use crate::families::Families;
use crate::locked;
use crate::sys::{self, Stream, User};
use crate::token::Token;
use crate::wire::{MAX_BYTES, MAX_LINE, receive, send, why};
use crate::{AGENTS_ENV_VAR, ANNOUNCEMENT, TOKEN_ENV_VAR};

/// How long a request waits for a place in flight, then for the program's answer, before it gives up
/// and cancels it: a program answers at its next frame, which takes seconds on a CPU's renderer, and
/// a step of many fixed steps once the frames have run them all.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(600);

/// How long a connection waits while every instance of a program's pipe is taken, on Windows.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// What a request's answer is: the reply, and the bytes that follow it.
type Answer<F> = Result<(<F as Families>::Reply, Vec<u8>), ChannelError>;

/// An answer as the core's session read it, before a family reads it: its outcome, a result or the
/// program's fault, and the bytes that follow it ([`Pending::wait_outcome`]).
pub type Outcome = Result<(Result<Value, Fault>, Vec<u8>), ChannelError>;

/// What a client tells its owner, on the thread that reads the connection
/// ([`Client::connect_with`]).
#[derive(Debug)]
#[non_exhaustive]
pub enum Notice<E> {
    /// An event that the program sent, of a subscription ([`Client::subscribe`]).
    Event(E),
    /// The connection closed or broke, and why: told once, the last notice, as when the program
    /// ended or the client was dropped.
    Closed(ChannelError),
}

/// What a client's reader calls with each notice.
type Notify<E> = Box<dyn Fn(Notice<E>) + Send + Sync>;

/// A connection to a program's channel for agents, open once the program welcomed its hello: it carries
/// the tool's end of the session of uwui's core for agents (`uwui_agent::ToolSession`).
///
/// Several threads may ask through one client at once: each request is in flight until its answer
/// comes, in any order, and a thread of the client's own reads the answers and hands each to its
/// request (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
/// A request past those in flight that the program takes waits for an answer to be read.
pub struct Client<F: Families> {
    shared: Arc<Shared>,
    /// A clone of the connection, which the client shuts down when dropped, so that its reader
    /// ends.
    stream: Stream,
    reader: Option<JoinHandle<()>>,
    program: String,
    /// The events that the program declares, as its welcome listed them.
    events: Vec<String>,
    /// The families that the tool spoke and the program does not serve, as its welcome listed them.
    refused: Vec<Refusal>,
    /// The level at which its session started, as its welcome told it.
    level: Option<Level>,
    families: PhantomData<fn() -> F>,
}

/// What the client's callers and its reader share.
struct Shared {
    state: Mutex<State>,
    /// Told when an answer came, which frees a place in flight, or the connection broke.
    answered: Condvar,
    /// The connection, written under its own lock so that no line is cut by another, and so that
    /// the reader, which never takes it, reads on while a caller's write waits for the program.
    /// None once the client is dropped, so that a request still pending holds no connection open:
    /// a pipe ends only as its last clone is closed.
    writer: Mutex<Option<Stream>>,
}

struct State {
    session: ToolSession,
    /// Where each request in flight waits for its answer, by number; a request given up is no
    /// longer here, and its answer, which still comes, is dropped.
    waiting: HashMap<u64, mpsc::Sender<Outcome>>,
    /// Why the connection broke, once it did.
    broken: Option<Broken>,
}

/// Why a connection broke, which each request that waited is told.
#[derive(Clone)]
enum Broken {
    /// Reading or writing failed, of this kind, as the system said.
    Io(io::ErrorKind, String),
    /// The program sent what is not a message of the protocol, or said that it could not read the
    /// tool's.
    Malformed(String),
}

impl Broken {
    fn error(&self) -> ChannelError {
        match self {
            Broken::Io(kind, why) => ChannelError::Io(io::Error::new(*kind, why.clone())),
            Broken::Malformed(why) => ChannelError::Malformed(why.clone()),
        }
    }
}

/// A request in flight, whose answer comes later ([`Pending::wait`]).
pub struct Pending<F: Families> {
    id: u64,
    answer: mpsc::Receiver<Outcome>,
    shared: Arc<Shared>,
    families: PhantomData<fn() -> F>,
}

impl<F: Families> Client<F> {
    /// Connects to the program that listens at `address`, with `token`, for `agent`, whose
    /// requests `client` carries, an MCP server, as they name themselves: the program logs both.
    /// It speaks every family of `F`. A program that runs as another user is refused before the
    /// hello, which holds the token.
    ///
    /// # Errors
    ///
    /// [`ChannelError::Refused`] with the program's reason when it refuses the token or the
    /// version of the core, or serves as many connections as it takes; [`ChannelError::Io`] when
    /// no program listens there, of the kind `PermissionDenied` when it runs as another user, or
    /// when the connection breaks; [`ChannelError::Malformed`] or [`ChannelError::Session`] when
    /// what answers does not speak the protocol.
    pub fn connect(
        address: &Address,
        token: &Token,
        agent: &Named,
        client: &Named,
    ) -> Result<Self, ChannelError> {
        Self::connect_with(address, token, agent, client, |_| {})
    }

    /// Connects as [`Client::connect`] does, and tells `notify` each event that the program sends
    /// and the connection's end ([`Notice`]), on the thread that reads the connection: `notify`
    /// must not wait, as for an answer of this client, which that thread would read.
    ///
    /// # Errors
    ///
    /// As [`Client::connect`].
    pub fn connect_with(
        address: &Address,
        token: &Token,
        agent: &Named,
        client: &Named,
        notify: impl Fn(Notice<F::Event>) + Send + Sync + 'static,
    ) -> Result<Self, ChannelError> {
        Self::connect_speaking(
            address,
            token,
            agent,
            client,
            F::families(),
            Box::new(notify),
        )
        .map(|(connection, _)| connection)
    }

    /// Connects as [`Client::connect_with`] does, speaking `families` alone, each at its version,
    /// rather than every family of `F`: the client, and the program's welcome, with the families
    /// that it serves and those that it refuses.
    pub(crate) fn connect_speaking(
        address: &Address,
        token: &Token,
        agent: &Named,
        client: &Named,
        families: Vec<Family>,
        notify: Notify<F::Event>,
    ) -> Result<(Self, Welcome), ChannelError> {
        Self::connect_for(
            &sys::user()?,
            address,
            &token.to_string(),
            agent,
            client,
            families,
            notify,
        )
    }

    /// Attaches to a program that listens at `address`, which no token of this tool's opens: with
    /// `grant`, one that the person gave this agent on that program, it is welcomed at once where
    /// the grant holds; otherwise, or where it holds no more, the program asks the person, and the
    /// call waits for the answer, ten minutes at most. Gives the client and, where the person
    /// allowed the agent always, the new grant, which the tool keeps for the next time
    /// ([`Keys`](crate::Keys)). It speaks every family of `F`, and tells `notify` what
    /// [`Client::connect_with`] does.
    ///
    /// A tool never attaches again by itself once the connection is lost: the person consented to
    /// this session alone
    /// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    ///
    /// # Errors
    ///
    /// As [`Client::connect`]: [`ChannelError::Refused`] when the person refuses, refused this
    /// agent before in the program's run, or the program asks no one; [`ChannelError::Io`] of the
    /// kind `TimedOut` when the person did not answer in time.
    pub fn attach(
        address: &Address,
        grant: Option<&Token>,
        agent: &Named,
        client: &Named,
        notify: impl Fn(Notice<F::Event>) + Send + Sync + 'static,
    ) -> Result<(Self, Option<Token>), ChannelError> {
        let secret = grant.map(Token::to_string).unwrap_or_default();
        let (connection, welcome) = Self::connect_for(
            &sys::user()?,
            address,
            &secret,
            agent,
            client,
            F::families(),
            Box::new(notify),
        )?;
        let grant = welcome.grant.and_then(|grant| grant.parse().ok());
        Ok((connection, grant))
    }

    /// Connects as [`Client::connect_speaking`] does, to a program of `user` alone, giving `secret`,
    /// a token, a grant or nothing.
    pub(crate) fn connect_for(
        user: &User,
        address: &Address,
        secret: &str,
        agent: &Named,
        client: &Named,
        families: Vec<Family>,
        notify: Notify<F::Event>,
    ) -> Result<(Self, Welcome), ChannelError> {
        let mut stream = Stream::connect(address.as_str(), CONNECT_TIMEOUT)?;
        if stream.peer()?.user != *user {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("the program at {address} runs as another user"),
            )
            .into());
        }
        stream.set_read_timeout(Some(ANSWER_TIMEOUT))?;
        let limits = Limits {
            line: MAX_LINE,
            bytes: MAX_BYTES,
        };
        let mut reader = Reader::new(limits);
        let mut session = ToolSession::new();
        let hello = session.hello(&Hello {
            core: CORE_VERSION,
            agent: agent.clone(),
            client: client.clone(),
            secret: secret.to_owned(),
            families,
            limits,
        })?;
        send(&mut stream, &hello, &[])?;
        let frame = receive(&mut stream, &mut reader)?;
        let welcome = match session.receive(frame)? {
            FromProgram::Welcomed(welcome) => welcome,
            FromProgram::Refused(reason) => return Err(ChannelError::Refused(reason)),
            FromProgram::Unreadable(fault) => return Err(ChannelError::Refused(fault.message)),
            other => {
                return Err(ChannelError::Malformed(format!(
                    "the program answered {other:?} to a hello"
                )));
            }
        };
        // Events may not come for hours: each request keeps its own time instead.
        stream.set_read_timeout(None)?;
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                session,
                waiting: HashMap::new(),
                broken: None,
            }),
            answered: Condvar::new(),
            writer: Mutex::new(Some(stream.try_clone()?)),
        });
        let reading = stream.try_clone()?;
        let reader = {
            let shared = Arc::clone(&shared);
            thread::Builder::new()
                .name("uwui agent channel client".to_owned())
                .spawn(move || read_answers::<F>(reading, reader, &shared, &notify))?
        };
        let program = welcome.program.clone();
        let events = welcome.events.clone();
        let refused = welcome.refused.clone();
        let level = welcome.starts_at();
        Ok((
            Self {
                shared,
                stream,
                reader: Some(reader),
                program,
                events,
                refused,
                level,
                families: PhantomData,
            },
            welcome,
        ))
    }

    /// The program's name, as its welcome gave it.
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The level at which the session started, which the person may have changed since: a request
    /// past it is refused, [`Fault::NOT_ALLOWED`](uwui_agent::Fault::NOT_ALLOWED). None where the
    /// program told none, as one of before levels.
    pub fn level(&self) -> Option<Level> {
        self.level
    }

    /// The families that the client speaks and the program does not serve, each with the program's
    /// reason and the version that it serves, if any, as its welcome listed them: a request of one of them is refused as it is sent,
    /// [`ChannelError::Session`]. None while the tool and the program speak each family at one version.
    pub fn refused(&self) -> &[Refusal] {
        &self.refused
    }

    /// The events that the program declares, which [`Client::subscribe`] may name: `play/time`; none
    /// for a program of before them.
    pub fn events(&self) -> &[String] {
        &self.events
    }

    /// Subscribes to `events`, each `family/name`, and waits for the answer, within the time that a
    /// request has: then each event comes, its current value first, to the notices given at
    /// [`Client::connect_with`].
    ///
    /// # Errors
    ///
    /// [`ChannelError::Session`] for an event that the program does not declare, which sends
    /// nothing; [`ChannelError::Refused`] when the program refuses it, as once it stopped; and as
    /// [`Client::send`] and [`Pending::wait`].
    pub fn subscribe(&self, events: &[&str]) -> Result<(), ChannelError> {
        subscribed(
            self.send_with(|session| session.subscribe(events))?
                .wait_raw(ANSWER_TIMEOUT),
        )
    }

    /// Ends the subscriptions to `events`, and waits for the answer: none of them comes after it.
    ///
    /// # Errors
    ///
    /// As [`Client::subscribe`].
    pub fn unsubscribe(&self, events: &[&str]) -> Result<(), ChannelError> {
        subscribed(
            self.send_with(|session| session.unsubscribe(events))?
                .wait_raw(ANSWER_TIMEOUT),
        )
    }

    /// Whether the connection is given up: it broke, or the program sent what is not a message of
    /// the protocol. Every request fails with [`ChannelError::Broken`] then.
    pub fn is_broken(&self) -> bool {
        locked(&self.shared.state).broken.is_some()
    }

    /// Sends `request`, and waits for the program's answer: the reply, and the bytes that follow it,
    /// the pixels of an image. A request holds at most 1 MiB; an answer at most 16 MiB, and its
    /// bytes 1 GiB, past which the program answers that it is too large. A request that finds no
    /// place in flight, or no answer, within ten minutes, fails then, and is cancelled.
    ///
    /// # Errors
    ///
    /// As [`Client::send`], and [`Pending::wait`]. A request that the program refuses is answered
    /// with a reply that says so, which is no error.
    pub fn request(&self, request: &F::Request) -> Answer<F> {
        self.send(request)?.wait()
    }

    /// Sends `request` without waiting for its answer: it is in flight until [`Pending::wait`]
    /// reads it. It waits first, at most ten minutes, while the requests in flight are as many as
    /// the program takes.
    ///
    /// # Errors
    ///
    /// [`ChannelError::Session`] when the program does not serve the request's family on this
    /// connection, or the request is larger than 1 MiB, or is of a family that the program's own
    /// requests only carry, as the interface's and the declared actions', which
    /// [`Client::send_call`] sends, each of which sends nothing and leaves the connection usable;
    /// [`ChannelError::Io`] of the kind `TimedOut` when no place freed in time, which sends
    /// nothing either; [`ChannelError::Broken`] once the connection broke; [`ChannelError::Io`]
    /// when it breaks now.
    pub fn send(&self, request: &F::Request) -> Result<Pending<F>, ChannelError> {
        let (method, params) = F::write_request(request)?;
        self.send_with(|session| session.request(&method, params.clone()))
    }

    /// Sends a request of the core, `method`, `family/name`, with `params`, as [`Client::send`]
    /// does, for a tool that speaks a family at the core's level, as uwui's MCP library does: its
    /// answer is read by [`Pending::wait_outcome`].
    ///
    /// # Errors
    ///
    /// As [`Client::send`], but that it sends a request of any family, the interface's and the
    /// declared actions' included.
    pub fn send_call(&self, method: &str, params: Value) -> Result<Pending<F>, ChannelError> {
        self.send_with(|session| session.request(method, params.clone()))
    }

    /// Sends the request that `numbered` makes of the session, once a place in flight is free, as
    /// [`Client::send`] says.
    fn send_with(
        &self,
        mut numbered: impl FnMut(&mut ToolSession) -> Result<(u64, Vec<u8>), AgentError>,
    ) -> Result<Pending<F>, ChannelError> {
        let until = Instant::now() + ANSWER_TIMEOUT;
        let mut state = locked(&self.shared.state);
        let (id, line) = loop {
            if state.broken.is_some() {
                return Err(ChannelError::Broken);
            }
            match numbered(&mut state.session) {
                Err(AgentError::Full) => {
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Err(io::Error::from(io::ErrorKind::TimedOut).into());
                    }
                    state = self
                        .shared
                        .answered
                        .wait_timeout(state, left)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                }
                sent => break sent?,
            }
        };
        let (answer, answered) = mpsc::channel();
        state.waiting.insert(id, answer);
        drop(state);
        let written = match &mut *locked(&self.shared.writer) {
            Some(writer) => send(writer, &line, &[]),
            None => Err(io::ErrorKind::NotConnected.into()),
        };
        if let Err(error) = written {
            let mut state = locked(&self.shared.state);
            state.waiting.remove(&id);
            state.broken = Some(Broken::Io(error.kind(), error.to_string()));
            self.shared.answered.notify_all();
            return Err(error.into());
        }
        Ok(Pending {
            id,
            answer: answered,
            shared: Arc::clone(&self.shared),
            families: PhantomData,
        })
    }
}

impl<F: Families> Drop for Client<F> {
    fn drop(&mut self) {
        // The reader, blocked on the connection, ends.
        self.stream.shutdown();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        *locked(&self.shared.writer) = None;
    }
}

impl<F: Families> Pending<F> {
    /// The request's number.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Waits for the program's answer, at most ten minutes, after which the request is cancelled.
    ///
    /// # Errors
    ///
    /// [`ChannelError::Io`] when the connection breaks, with the system's reason, or the program does
    /// not answer in time, of the kind `TimedOut`; [`ChannelError::Malformed`] when the program sent
    /// what is not a message of the protocol, after which the connection is given up and every
    /// later request fails with [`ChannelError::Broken`], or when this answer alone is not a reply
    /// of the channel, the connection kept; [`ChannelError::Cancelled`] for a request cancelled
    /// before the program did it.
    pub fn wait(self) -> Answer<F> {
        self.wait_for(ANSWER_TIMEOUT)
    }

    /// Waits for the program's answer as [`Pending::wait`] does, at most `timeout`; past it, it cancels
    /// the request unless another thread is writing on the connection.
    ///
    /// # Errors
    ///
    /// As [`Pending::wait`].
    pub fn wait_for(self, timeout: Duration) -> Answer<F> {
        self.wait_raw(timeout)
            .and_then(|(outcome, bytes)| read_reply::<F>(outcome).map(|reply| (reply, bytes)))
    }

    /// Waits for the answer as [`Pending::wait`] does, and gives it as the core's session read it,
    /// for a request of [`Client::send_call`]: a fault of the program, `CANCELLED` included, is its
    /// outcome, not an error.
    ///
    /// # Errors
    ///
    /// As [`Pending::wait`], but for [`ChannelError::Cancelled`] and the replies that do not read.
    pub fn wait_outcome(self) -> Outcome {
        self.wait_raw(ANSWER_TIMEOUT)
    }

    /// What cancels the request from another thread, while one waits for its answer
    /// ([`Canceller::cancel`]).
    pub fn canceller(&self) -> Canceller {
        Canceller {
            id: self.id,
            shared: Arc::clone(&self.shared),
        }
    }

    /// Waits for the answer as the core's session read it, as [`Pending::wait_for`] does.
    fn wait_raw(self, timeout: Duration) -> Outcome {
        match self.answer.recv_timeout(timeout) {
            Ok(answer) => answer,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Given up: an answer that came meanwhile is taken still, and one that comes later
                // dropped.
                locked(&self.shared.state).waiting.remove(&self.id);
                if let Ok(answer) = self.answer.try_recv() {
                    return answer;
                }
                // Not waiting for another thread's write, which may be blocked on a program that
                // reads nothing: the cancel is given up then, and the answer dropped when it comes.
                if let Ok(mut writer) = self.shared.writer.try_lock()
                    && let Some(writer) = writer.as_mut()
                {
                    self.send_cancel(writer);
                }
                Err(io::Error::from(io::ErrorKind::TimedOut).into())
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(ChannelError::Broken),
        }
    }

    /// Asks the program to cancel the request: it still answers it, with its result if it had changed
    /// something, [`ChannelError::Cancelled`] if it had not. Nothing is sent once the answer came,
    /// nor on a connection broken.
    pub fn cancel(&self) {
        self.canceller().cancel();
    }

    /// Sends the cancel on `writer`, the connection, locked.
    fn send_cancel(&self, writer: &mut Stream) {
        send_cancel(&self.shared, self.id, writer);
    }
}

/// What cancels a request in flight from any thread, apart from its [`Pending`], which a thread
/// may hold while it waits for the answer ([`Pending::canceller`]).
pub struct Canceller {
    id: u64,
    shared: Arc<Shared>,
}

impl Canceller {
    /// Asks the program to cancel the request, as [`Pending::cancel`] does.
    pub fn cancel(&self) {
        if let Some(writer) = locked(&self.shared.writer).as_mut() {
            send_cancel(&self.shared, self.id, writer);
        }
    }
}

/// Sends the cancel of the request `id` on `writer`, the connection, locked: nothing once its answer
/// came, nor on a connection broken.
fn send_cancel(shared: &Shared, id: u64, writer: &mut Stream) {
    let line = {
        let state = locked(&shared.state);
        if state.broken.is_some() {
            return;
        }
        match state.session.cancel(id) {
            Ok(Some(line)) => line,
            _ => return,
        }
    };
    if let Err(error) = send(writer, &line, &[]) {
        locked(&shared.state).broken = Some(Broken::Io(error.kind(), error.to_string()));
        shared.answered.notify_all();
    }
}

/// Reads the program's answers until the connection closes or breaks, and hands each to the request
/// that waits for it, and each event to `notify`, then the connection's end. It never takes the
/// writer's lock, nor calls `notify` while it holds the client's.
fn read_answers<F: Families>(
    mut stream: Stream,
    mut reader: Reader,
    shared: &Shared,
    notify: &Notify<F::Event>,
) {
    let broken = loop {
        let frame = match receive(&mut stream, &mut reader) {
            Ok(frame) => frame,
            Err(ChannelError::Io(error)) => break Broken::Io(error.kind(), error.to_string()),
            Err(error) => break Broken::Malformed(why(&error)),
        };
        let mut state = locked(&shared.state);
        let (id, answer) = match state.session.receive(frame) {
            Ok(FromProgram::Response { id, outcome, bytes }) => (id, Ok((outcome, bytes))),
            Ok(FromProgram::Event { method, params, .. }) => {
                drop(state);
                // An event of a later version of its family is not one of this client's.
                if let Ok(event) = F::read_event(&method, params) {
                    notify(Notice::Event(event));
                }
                continue;
            }
            Ok(FromProgram::Unreadable(fault)) => break Broken::Malformed(fault.message),
            Ok(other) => break Broken::Malformed(format!("the program answered {other:?}")),
            Err(error) => break Broken::Malformed(why(&error)),
        };
        if let Some(waiting) = state.waiting.remove(&id) {
            let _ = waiting.send(answer);
        }
        shared.answered.notify_all();
    };
    {
        let mut state = locked(&shared.state);
        for (_, waiting) in state.waiting.drain() {
            let _ = waiting.send(Err(broken.error()));
        }
        state.broken = Some(broken.clone());
        shared.answered.notify_all();
    }
    notify(Notice::Closed(broken.error()));
}

/// The outcome of a subscription's answer, or of its end's.
fn subscribed(answer: Outcome) -> Result<(), ChannelError> {
    match answer?.0 {
        Ok(_) => Ok(()),
        Err(fault) if fault.code == Fault::CANCELLED => Err(ChannelError::Cancelled),
        Err(fault) => Err(ChannelError::Refused(fault.message)),
    }
}

/// The reply of an answer's outcome, to a request of the program's own families: a request cancelled
/// before the program did it is [`ChannelError::Cancelled`].
fn read_reply<F: Families>(outcome: Result<Value, Fault>) -> Result<F::Reply, ChannelError> {
    match outcome {
        Err(fault) if fault.code == Fault::CANCELLED => Err(ChannelError::Cancelled),
        outcome => F::read_reply(outcome),
    }
}

/// A program started with a token, and where it listens.
pub struct Launched {
    /// The program's process. A thread of the tool reads its standard output to its end, looking for
    /// the announcement, and keeps none of it; its standard error is as the command set it. Its
    /// standard input is a pipe that `child` holds (`Child::stdin`): the program ends once it closes,
    /// as when the tool drops it or ends, crashed or not.
    pub child: Child,
    /// Where it listens.
    pub address: Address,
    /// The token that it asks.
    pub token: Token,
}

/// Starts the program that `command` runs, with a new token in its environment
/// ([`TOKEN_ENV_VAR`]), and waits, at most `timeout`, for it to say on its standard output where it
/// listens ([`ANNOUNCEMENT`]). The token is in the program's environment only, never on its command
/// line, which other users of the machine can read; and without [`AGENTS_ENV_VAR`], so that it listens
/// to its tool alone, whatever the person turned on for the tool. Its standard input is a pipe that the tool
/// holds, whatever `command` set: a program started with a token ends once it closes, so that a tool
/// that ends leaves no program behind ([`Launched::child`]).
///
/// # Errors
///
/// [`ChannelError::Randomness`] when no token can be drawn; [`ChannelError::Io`] when the program
/// cannot be started; [`ChannelError::NotListening`] when it ends, or does not say where it listens,
/// within `timeout`: a program built without the channel for agents never does. The program is
/// stopped then.
pub fn launch(command: &mut Command, timeout: Duration) -> Result<Launched, ChannelError> {
    launch_unless(command, timeout, || false)
}

/// Starts the program that `command` runs, as [`launch`] does, but gives up once `cancelled` says so,
/// which it asks every twentieth of a second while it waits: what an editor that plays a program
/// does, whose user stops the program before it said where it listens
/// (`docs/adr/0164-play.md`).
///
/// # Errors
///
/// As [`launch`]; [`ChannelError::NotListening`] too once `cancelled` gave up. The program is stopped
/// then.
pub fn launch_unless(
    command: &mut Command,
    timeout: Duration,
    cancelled: impl Fn() -> bool,
) -> Result<Launched, ChannelError> {
    let token = Token::generate()?;
    let mut child = command
        .env(TOKEN_ENV_VAR, token.to_string())
        .env_remove(AGENTS_ENV_VAR)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(ChannelError::NotListening(
            "its output cannot be read".to_owned(),
        ));
    };
    let (found, address) = mpsc::channel();
    // Reads the program's output until it ends, so that the program never waits on a full pipe: as
    // bytes, which need not be text.
    let reader = thread::Builder::new()
        .name("uwui agent channel launch".to_owned())
        .spawn(move || {
            let mut found = Some(found);
            for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line);
                // Anywhere in the line: what the program wrote before it may lack its line's end.
                // The address is the rest of the line, which may hold spaces.
                let at = line
                    .split_once(ANNOUNCEMENT)
                    .and_then(|(_, rest)| rest.trim_end().parse::<Address>().ok());
                if let (Some(at), Some(sender)) = (at, &found) {
                    let _ = sender.send(at);
                    found = None;
                }
            }
        });
    if let Err(error) = reader {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error.into());
    }
    let until = Instant::now() + timeout;
    let error = loop {
        let left = until.saturating_duration_since(Instant::now());
        match address.recv_timeout(left.min(Duration::from_millis(50))) {
            Ok(address) => {
                return Ok(Launched {
                    child,
                    address,
                    token,
                });
            }
            Err(mpsc::RecvTimeoutError::Timeout) if cancelled() => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(ChannelError::NotListening(
                    "it was stopped before it said where it listens".to_owned(),
                ));
            }
            Err(mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {}
            Err(error) => break error,
        }
    };
    let _ = child.kill();
    let why = match child.wait() {
        Ok(status) if error == mpsc::RecvTimeoutError::Disconnected => {
            format!("it ended ({status}) without saying where it listens")
        }
        _ => format!("it did not say where it listens within {timeout:?}"),
    };
    Err(ChannelError::NotListening(why))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A program that a tool starts listens to its tool alone: `launch` takes `UWUI_AGENTS` from
    /// its environment, whatever the tool's or the command's said. The program here announces the
    /// variable's value as its address, `/none` where it has none.
    #[test]
    fn launch_takes_listening_out_of_the_program_s_environment() {
        let mut command = Command::new("sh");
        command
            .args([
                "-c",
                r#"printf 'uwui-agent-channel /%s\n' "${UWUI_AGENTS:-none}"; cat >/dev/null"#,
            ])
            .env(AGENTS_ENV_VAR, "listen");
        let mut launched = launch(&mut command, Duration::from_secs(10)).expect("announced");
        assert_eq!(launched.address.as_str(), "/none");
        let _ = launched.child.kill();
        let _ = launched.child.wait();
    }
}
