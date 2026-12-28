//! The program's end: it listens, checks each connection, and hands the requests to its host.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use uwui_agent::page::Page;
use uwui_agent::{
    Agent, Attached, Decision, Door, Fault, FromTool, InFlight, Level, Limits, Named,
    ProgramSession, Proof, Reader, Value,
};

use crate::address::Address;
use crate::error::ChannelError;
use crate::families::Families;
use crate::grants::{Granted, Grants};
use crate::sys::{Place, Socket, Stream, User};
use crate::token::{Holder, Token};
use crate::wire::{MAX_REQUEST, receive, send, why};
use crate::{locked, waited};

/// How long a connection has to send its whole first message: one that does not is closed then,
/// and its thread ends.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// How many connections may wait for their first message at once: more are closed unread, so that
/// who has no token cannot make the program start threads without end.
const MAX_WAITING: usize = 16;
/// How many connections the program serves at once, those whose hello waits for the person's answer
/// among them: a hello past them is refused, with the reason.
/// The editor's Play holds one to the program it plays, and an MCP server one to each program
/// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
const MAX_WELCOMED: usize = 8;
/// The most bytes that a connection's answers and refusals hold unwritten before the program takes
/// none of its requests, and reads none, until its writer wrote: a tool that stops reading stops
/// being served. What the program took already is answered still, one answer larger than this alone
/// among them.
const MAX_UNWRITTEN: u64 = 64 << 20;
/// The most bytes that every connection's answers hold unwritten together before the program takes
/// requests only of the connections that hold none: those that read what they are sent are served
/// on.
const MAX_UNWRITTEN_ALL: u64 = 256 << 20;
/// How long the thread that accepts connections waits after the system failed to give one, as when
/// the process has no file left: the failure would come back at once otherwise.
const ACCEPT_PAUSE: Duration = Duration::from_millis(100);
/// How long a listener dropped waits for its own pipe to take the connection that ends its thread
/// of accepts, while every instance is taken.
const WAKE_TIMEOUT: Duration = Duration::from_secs(1);
/// How long a listener dropped waits, for every connection together, for the answers left to be
/// written: far more than a tool that reads needs on a loaded machine, and little for a person who
/// closes a program whose tool reads no more.
const LAST_ANSWERS: Duration = Duration::from_millis(500);
/// What a request that reaches no program is answered.
const STOPPED: &str = "the program has stopped";

/// The most requests that wait for a change, as a page of the journal from its end with `wait` or a
/// wait on the interface's elements, of every family together, that a program holds of one
/// connection: half its places in flight ([`InFlight::DEFAULT`]), so that its other requests still
/// pass. A program answers one more that would wait `BUSY`, the connection kept
/// (`docs/adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md`,
/// `docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`).
pub const MAX_WAITS: usize = InFlight::DEFAULT.requests / 2;

/// A program's end of its channel for agents: it listens at a Unix socket or a named pipe of the
/// user's own ([`Address`]), accepts the connections of the user's processes alone, then those
/// whose hello gives its token and speaks its version of the core, serves them the families `F`
/// that they speak at the same versions, and hands their requests to the program, which answers
/// each (`docs/adr/0110-how-the-editor-runs-a-games-code.md`,
/// `docs/adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md`,
/// `docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
///
/// It carries the session of uwui's core for agents (`uwui_agent::ProgramSession`): a thread
/// accepts the connections, and each connection has a thread that reads its requests and one that
/// writes its answers, threads that wait rather than compute, as the engine allows threads of their
/// own (`docs/adr/0107-the-execution-model.md`). A connection may have
/// [`InFlight::DEFAULT`] requests in flight; the program takes them in their order, one of each
/// connection in turn ([`Listener::round`]), and answers each when it is done, in any order
/// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
/// The program's thread never writes to a connection, waits on one, nor waits for a lock that a
/// thread holds while it does: it leaves each answer to the connection's writer.
pub struct Listener<F: Families> {
    address: Address,
    shared: Arc<Shared<F>>,
    /// Where the next round starts, so that no connection is always first.
    turn: AtomicUsize,
    /// Whether the listener is dropped: the thread that accepts the connections ends at the next.
    closing: Arc<AtomicBool>,
    /// What keeps its socket's name while it listens.
    place: Option<Place>,
}

/// What the connections' threads and the program share.
struct Shared<F: Families> {
    /// The connections welcomed and not yet closed, in the order they came.
    connections: Mutex<Vec<Arc<Connection<F>>>>,
    /// Whether the program dropped its listener: a request is answered at once then.
    stopped: AtomicBool,
    /// How many connections are welcomed.
    welcomed: Arc<AtomicUsize>,
    /// The bytes unwritten, every connection together.
    unwritten: AtomicU64,
    /// Wakes the program: a request came or was cancelled, a connection closed, one whose writer
    /// fell behind caught up, or a subscription started, whose first value the program publishes.
    wake: Box<dyn Fn() + Send + Sync>,
    /// How many connections subscribed to each event that the families declare, counted as each
    /// subscription starts and ends ([`Listener::wants`]).
    subscribers: BTreeMap<String, AtomicUsize>,
    /// Raised after a subscription started and its count was raised, with `Release`
    /// ([`Listener::subscriptions`]).
    subscriptions: AtomicU64,
    /// The program's own user, the only one whose processes it serves.
    user: User,
    /// The token of the tool that started the program, if one did.
    token: Option<Token>,
    /// What the program decides of each hello: whether it asks the person, and the agents that the
    /// person refused, or lets look alone, in this run. Locked before `grants` and `connections`
    /// where both are.
    door: Mutex<Door>,
    /// The grants that the person gave.
    grants: Mutex<Grants>,
    /// The agents whose connections closed last, [`MAX_WELCOMED`] at most: the person may take a
    /// right away at the mark from one that has just left, which its secrets would let in again.
    left: Mutex<VecDeque<Agent>>,
    /// The hellos that wait for the person's answer, the oldest first, which the program asks
    /// about one at a time ([`Listener::asked`]).
    asks: Mutex<VecDeque<Asked<F>>>,
    /// Whether the program shows its mark: a grant welcomes its agent only then
    /// ([`Listener::set_marked`]).
    marked: AtomicBool,
}

/// A hello that waits for the person's answer: its connection, made as the session asked, and its
/// place among those that wait for their first message, which it keeps until the person answers or
/// its tool leaves.
struct Asked<F: Families> {
    connection: Arc<Connection<F>>,
    _waits: Counted,
}

/// The number of the last session that a listener of this process welcomed: each connection
/// welcomed takes the next, from 1, whichever listener welcomed it ([`Incoming::session`]).
static SESSIONS: AtomicU64 = AtomicU64::new(0);

/// A connection welcomed: its session, the requests that wait for the program, the answers that wait
/// for its writer.
struct Connection<F: Families> {
    /// Its session, which its reader and its writer lock, and the program as the person answers its
    /// hello, never while it reads or writes the connection.
    session: Mutex<ProgramSession>,
    /// The number of its session among the process's, from 1.
    number: u64,
    /// What its threads and the program change, under a lock that none holds while it reads or
    /// writes the connection, encodes or decodes.
    state: Mutex<State<F>>,
    /// Told each time its state changes in a way that a thread waits for: an answer left to write,
    /// bytes written, the connection closed.
    changed: Condvar,
    /// The bytes unwritten on this connection.
    unwritten: AtomicU64,
    /// How large an answer's line, and the bytes after it, its tool reads, as its hello said.
    reads: Limits,
    /// Its agent, as it names itself and as the system names its process's executable.
    agent: Agent,
    /// Whom its hello's secret let in.
    holder: Holder,
    /// The level of its session now: the one that let it in, until the person changes it.
    level: Mutex<Level>,
    /// Whether it asked for more than its level, which the log says once.
    asked_more: AtomicBool,
    /// Whether it asked to act while it may only look, since the person last chose its level, which
    /// the mark says.
    asked_to_act: AtomicBool,
    /// The grant that let it in, or that the person gave it.
    granted: Mutex<Option<Granted>>,
    /// Its place among the connections served, which it holds until it closes.
    place: Mutex<Option<Counted>>,
    /// A clone of its stream, which the program shuts to detach it ([`Listener::detach`]); taken
    /// as the connection ends, so that no clone keeps it open: a Windows pipe ends for its tool
    /// only once its last handle closes.
    stream: Mutex<Option<Stream>>,
    /// Whether it was welcomed: it detaches as it closes.
    attached: AtomicBool,
    /// The grant that its hello gave while the program showed no mark, which welcomes it once the
    /// program does ([`Listener::set_marked`]).
    waiting_grant: Mutex<Option<Granted>>,
}

struct State<F: Families> {
    /// The requests that the program has not taken yet, in their order.
    inbox: VecDeque<(u64, F::Request)>,
    /// What waits for the writer, in its order.
    outbox: VecDeque<Outgoing<F>>,
    /// The requests in flight that the tool cancelled, until their answers leave for the writer.
    cancelled: BTreeSet<u64>,
    /// Whether the connection closed: its requests are cancelled, and nothing more is written.
    closed: bool,
    /// Whether the reader ended on a line that is not a message: the program does none of its requests
    /// left, nothing more is posted, and the writer writes what it was left, the reason last, then
    /// ends.
    finishing: bool,
    /// The events subscribed to, by name, each with its cell: started as the writer takes the
    /// answer to their subscription, ended as it takes the answer to its end
    /// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
    subscribed: BTreeMap<String, Cell>,
}

impl<F: Families> Default for State<F> {
    fn default() -> Self {
        Self {
            inbox: VecDeque::new(),
            outbox: VecDeque::new(),
            cancelled: BTreeSet::new(),
            closed: false,
            finishing: false,
            subscribed: BTreeMap::new(),
        }
    }
}

/// An event subscribed to on a connection: the value that the program published last and the writer
/// has not taken, which a newer one replaces, and the value that the writer wrote last, which a
/// value taken is compared with as it is taken, so that a value equal to it is not written again.
#[derive(Default)]
struct Cell {
    waiting: Option<Arc<Value>>,
    written: Option<Arc<Value>>,
}

/// What a connection's writer writes.
enum Outgoing<F: Families> {
    /// A line that the session wrote itself, of no request in flight.
    Line(Vec<u8>),
    /// The answer to the request in flight numbered `id`, the bytes that follow it, and what both
    /// hold unwritten.
    Answer {
        id: u64,
        outcome: Result<F::Reply, Fault>,
        payload: Arc<Vec<u8>>,
        size: u64,
    },
    /// The subscription numbered `id` to `events`, started as the writer takes it, then answered,
    /// unless it was cancelled.
    Subscribe { id: u64, events: Vec<String> },
    /// The end, numbered `id`, of the subscriptions to `events`, ended as the writer takes it,
    /// then answered, unless it was cancelled.
    Unsubscribe { id: u64, events: Vec<String> },
}

/// What a subscription's answer, `{}`, holds unwritten.
const SUBSCRIPTION_SIZE: u64 = 2;

impl<F: Families> Outgoing<F> {
    /// The answer to the request `id`: `outcome` and `payload`, counted as the bytes of the JSON
    /// that it writes and those that follow it.
    fn answer(id: u64, outcome: Result<F::Reply, Fault>, payload: Arc<Vec<u8>>) -> Self {
        let line = match &outcome {
            Ok(reply) => F::reply_size(reply),
            Err(fault) => fault.message.len(),
        };
        let size = (line + payload.len()) as u64;
        Outgoing::Answer {
            id,
            outcome,
            payload,
            size,
        }
    }

    /// The bytes that it holds unwritten: a line, or an answer's JSON and the bytes after it.
    fn size(&self) -> u64 {
        match self {
            Outgoing::Line(line) => line.len() as u64,
            Outgoing::Answer { size, .. } => *size,
            Outgoing::Subscribe { .. } | Outgoing::Unsubscribe { .. } => SUBSCRIPTION_SIZE,
        }
    }
}

/// A request that a connection made, which the program answers once ([`Incoming::answer`]); one
/// dropped unanswered is answered that the program has stopped.
pub struct Incoming<F: Families> {
    request: F::Request,
    id: u64,
    connection: Arc<Connection<F>>,
    shared: Arc<Shared<F>>,
    answered: bool,
}

impl<F: Families> Listener<F> {
    /// Listens at a socket or a pipe named after `program` and its process, in a place of the
    /// user's own ([`Address`]), for connections whose hello speaks `uwui_agent::CORE_VERSION`
    /// and gives `token`, the token of the tool that started the program, or a pass drawn from it, or
    /// a grant that
    /// `grants` keeps, given by the executable that it was granted to; `door` decides of the
    /// others: one that asks no one refuses them, one that asks holds each until the person answers
    /// ([`Listener::asked`]). `program` names the program to those welcomed. A connection of
    /// a process of another user is closed unread, before its hello, and logged: on Linux and macOS, the
    /// socket's folder and mode let none come, and on Windows, the pipe's access list. A
    /// connection sends its hello, of at most 4 KiB, within 5 seconds, or is refused;
    /// one refused is told why, and closed. At most 16 connections wait for their hello at once:
    /// more are closed unread. At most 8 are welcomed at once: a hello with the token past them is
    /// refused, with the reason; those whose hello waits for the person count among them, and among
    /// the 16 that wait. The program logs the agent of each connection welcomed, and the program
    /// that carries it, as they name themselves, and each that detaches.
    ///
    /// A connection welcomed may have [`InFlight::DEFAULT`] requests in flight, 16, of 1 MiB of
    /// lines; a request past them is answered `BUSY`, the connection kept. A request's place frees
    /// once the connection's writer takes its answer. A request holds at most 1 MiB, and announces
    /// no bytes; a line that is not a message, or past that, closes its connection, after what was
    /// left to write and the reason. Once 64 MiB of what a connection is sent wait to be written,
    /// the program takes and reads none of its requests until its writer wrote; once 256 MiB of every
    /// connection's do, it takes requests only of the connections that hold nothing unwritten. A
    /// connection that closes cancels its requests in flight.
    ///
    /// `wake` is called, on a thread of the connection, each time a request is queued or
    /// cancelled, when a connection closes, when a connection whose writer fell behind catches
    /// up, and when a subscription starts: a program that waits for something to do runs a frame
    /// then, which takes the request or publishes the subscription's first value.
    ///
    /// Dropped, it removes its socket and its lock; its pipe goes with its instances. It first waits
    /// for the answers left to be written, half a second at most, for every connection together: a
    /// program asked to stop answers before it ends.
    ///
    /// # Errors
    ///
    /// When the program cannot listen: on Linux, without `XDG_RUNTIME_DIR`, and on macOS, where the
    /// system names no folder of the user's caches, `NotFound`; on both, with a folder `uwui-agents`
    /// there that is not the user's alone, `PermissionDenied`, with a folder whose path is not
    /// UTF-8, `InvalidData`, or one too long for a socket's 107 bytes, 103 on macOS; there and on
    /// Windows, once the process listens at 64 names of this program's, numbered, or finds them
    /// taken, `AddrInUse`; elsewhere, `Unsupported`; and when the system gives no thread to
    /// accept the connections.
    pub fn open(
        token: Option<Token>,
        door: Door,
        grants: Grants,
        program: &str,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        Self::open_for(crate::sys::user()?, token, door, grants, program, wake)
    }

    /// Listens as [`Listener::open`] does, serving the processes of `user` alone.
    fn open_for(
        user: User,
        token: Option<Token>,
        door: Door,
        grants: Grants,
        program: &str,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let (socket, place, address) = Socket::bind(program)?;
        let address = Address::new(address);
        let shared = Arc::new(Shared {
            connections: Mutex::new(Vec::new()),
            stopped: AtomicBool::new(false),
            welcomed: Arc::new(AtomicUsize::new(0)),
            unwritten: AtomicU64::new(0),
            wake: Box::new(wake),
            subscribers: F::events()
                .into_iter()
                .map(|event| (event, AtomicUsize::new(0)))
                .collect(),
            subscriptions: AtomicU64::new(0),
            user,
            token,
            door: Mutex::new(door),
            grants: Mutex::new(grants),
            left: Mutex::new(VecDeque::new()),
            asks: Mutex::new(VecDeque::new()),
            marked: AtomicBool::new(false),
        });
        let program = program.to_owned();
        let waiting = Arc::new(AtomicUsize::new(0));
        let accepting = Arc::clone(&shared);
        let closing = Arc::new(AtomicBool::new(false));
        let closed = Arc::clone(&closing);
        thread::Builder::new()
            .name("uwui agent channel".to_owned())
            .spawn(move || {
                loop {
                    let stream = socket.accept();
                    if closed.load(Ordering::Relaxed) {
                        return;
                    }
                    let Ok(stream) = stream else {
                        thread::sleep(ACCEPT_PAUSE);
                        continue;
                    };
                    if waiting.fetch_add(1, Ordering::Relaxed) >= MAX_WAITING {
                        waiting.fetch_sub(1, Ordering::Relaxed);
                        continue;
                    }
                    let waits = Counted(Arc::clone(&waiting));
                    let (program, shared) = (program.clone(), Arc::clone(&accepting));
                    let spawned = thread::Builder::new()
                        .name("uwui agent channel connection".to_owned())
                        .spawn(move || serve(stream, waits, &program, &shared));
                    if let Err(error) = spawned {
                        tracing::warn!(%error, "a connection to the channel for agents is dropped");
                    }
                }
            })?;
        Ok(Self {
            address,
            shared,
            turn: AtomicUsize::new(0),
            closing,
            place: Some(place),
        })
    }

    /// Where it listens.
    pub fn address(&self) -> &Address {
        &self.address
    }

    /// The next request that a connection made, if one waits, without waiting for one: the
    /// connections take turns, as [`Listener::round`]'s.
    pub fn next(&self) -> Option<Incoming<F>> {
        self.take(1).pop()
    }

    /// A request of each connection that has one waiting, the oldest of each, without waiting for
    /// one; empty when none waits. The first connection of a round is the one after the first of
    /// the last, so that each comes first in turn. A connection whose writer is behind gives none
    /// ([`Listener::open`]). A request that its tool cancelled before the program took it is answered
    /// so, and not given; so is one that asks more than its session's level now
    /// ([`Families::asks`]), refused [`Fault::NOT_ALLOWED`].
    pub fn round(&self) -> Vec<Incoming<F>> {
        self.take(usize::MAX)
    }

    /// Whether a connection subscribed to `event`, `play/time`: a program builds an event only while
    /// one did.
    pub fn wants(&self, event: &str) -> bool {
        self.shared
            .subscribers
            .get(event)
            .is_some_and(|count| count.load(Ordering::Relaxed) > 0)
    }

    /// A count raised each time a subscription starts, whose first value the program publishes then,
    /// changed or not: a program that saw it change publishes each event that it builds
    /// ([`Listener::publish`]). Read before [`Listener::wants`]: a subscription counted in it is
    /// counted in what `wants` reads after.
    pub fn subscriptions(&self) -> u64 {
        self.shared.subscriptions.load(Ordering::Acquire)
    }

    /// Leaves `event` for each connection subscribed to it, in place of a value of the same event
    /// that its writer has not taken: a tool that reads slowly holds one value of each event, the
    /// newest. A connection's writer writes it unless it equals the last value that it wrote of
    /// that event. Leaves nothing while no connection subscribed to it; a program asks
    /// [`Listener::wants`] first, so as to build none then.
    pub fn publish(&self, event: &F::Event) {
        let (name, value) = match F::write_event(event) {
            Ok((name, params)) => (name, Arc::new(params)),
            Err(error) => {
                tracing::warn!(error = %why(&error), "an event of the channel for agents is not written");
                return;
            }
        };
        if !self.wants(&name) {
            return;
        }
        for connection in locked(&self.shared.connections).iter() {
            let mut state = locked(&connection.state);
            if let Some(cell) = state.subscribed.get_mut(&name) {
                cell.waiting = Some(Arc::clone(&value));
                connection.changed.notify_all();
            }
        }
    }

    /// Whether a request waits for the program to take it, of a connection that gives one now.
    pub fn waiting(&self) -> bool {
        locked(&self.shared.connections).iter().any(|connection| {
            !self.shared.behind(connection) && !locked(&connection.state).inbox.is_empty()
        })
    }

    /// Whether a hello without the token or a grant asks the person, or is refused.
    pub fn asks(&self) -> bool {
        locked(&self.shared.door).asks()
    }

    /// Asks the person from now on for a hello without the token or a grant, or asks no one: the
    /// person turned listening on or off. The agents attached stay, and the hellos that wait
    /// still wait for the person's answer.
    pub fn set_asks(&self, asks: bool) {
        locked(&self.shared.door).set_asks(asks);
        tracing::info!(asks, "the channel for agents asks the person, or no one");
    }

    /// Whether the program shows its mark, which names each agent attached: while it does not, as
    /// before its interface shows, a grant lets no agent in, and a hello that gives one waits, so
    /// that no agent is let in unmarked; while it does, the hellos that wait with a grant that
    /// still holds, the door asking, are welcomed without asking the person, at each call, so that
    /// a host that says so at each frame lets in one that came as the mark first showed. It does
    /// not until its host says so.
    pub fn set_marked(&self, marked: bool) {
        self.shared.marked.store(marked, Ordering::Relaxed);
        if !marked || !locked(&self.shared.door).asks() {
            return;
        }
        // A grant forgotten meanwhile lets its hello in no more, nor does one of an agent that the
        // person detached: it waits for the person.
        let granted: Vec<(u64, Level, Granted)> = {
            let door = locked(&self.shared.door);
            let grants = locked(&self.shared.grants);
            locked(&self.shared.asks)
                .iter()
                .filter_map(|asked| {
                    let Agent { agent, client, .. } = &asked.connection.agent;
                    let grant = locked(&asked.connection.waiting_grant);
                    let kept = grants.kept(grant.as_ref()?)?.clone();
                    let level = door.lets_in(agent, client, Proof::Grant(kept.level()))?;
                    Some((asked.connection.number, level, kept))
                })
                .collect()
        };
        for (session, level, grant) in granted {
            if let Some(connection) = self.take_ask(session) {
                self.welcome_asked(
                    connection,
                    level,
                    None,
                    Some(grant),
                    "an agent granted always connected to the channel for agents",
                );
            }
        }
    }

    /// The agent whose hello has waited longest for the person's answer, with its session's
    /// number, which a [`Decision`] about it names: the one the program asks about, one at a time. A
    /// hello that comes, or whose tool leaves, wakes the program.
    pub fn asked(&self) -> Option<Agent> {
        locked(&self.shared.asks)
            .front()
            .map(|asked| asked.connection.agent.clone())
    }

    /// The person allowed the agent whose hello waits under `session` at `level`, [`Level::Act`] at
    /// most: this time, or `always`, which keeps a grant for it and gives the tool its secret,
    /// unless the system named no executable for it, which a grant needs, or the grants cannot be
    /// written, which the log says. One let act no longer looks alone for the run, unless another
    /// of its sessions does. Whether a hello still waited there: its tool may have left.
    pub(crate) fn allow(&self, session: u64, level: Level, always: bool) -> bool {
        let level = level.min(Level::Act);
        let Some(connection) = self.take_ask(session) else {
            return false;
        };
        let agent = &connection.agent;
        let grant = always
            .then(|| {
                let Some(executable) = &agent.executable else {
                    tracing::warn!(
                        "the system names no executable for the agent allowed always: allowed this \
                         time"
                    );
                    return None;
                };
                let token = Token::generate()
                    .inspect_err(|error| tracing::warn!(%error, "no grant drawn: allowed this time"))
                    .ok()?;
                let mut grants = locked(&self.shared.grants);
                let (name, client) = (&agent.agent.name, &agent.client.name);
                if let Err(error) = grants.grant(&token, executable, name, client, level) {
                    tracing::warn!(%error, "the grants cannot be written: the grant lasts this run");
                }
                let granted = grants
                    .proves(&token.to_string(), Some(executable), &agent.agent, &agent.client)
                    .cloned();
                Some((token, granted))
            })
            .flatten();
        let (secret, granted) = match grant {
            Some((token, granted)) => (Some(token.to_string()), granted),
            None => (None, None),
        };
        {
            let mut door = locked(&self.shared.door);
            if secret.is_some() {
                door.granted(&agent.agent, &agent.client);
            }
            if level > Level::Look {
                let connections = locked(&self.shared.connections);
                let looks = connections.iter().any(|other| {
                    other.is_an_agent_named(&agent.agent, &agent.client)
                        && other.level() == Level::Look
                });
                door.set_looks_only(&agent.agent, &agent.client, looks);
            }
        }
        let how = if always {
            "the person allowed an agent always on the channel for agents"
        } else {
            "the person allowed an agent on the channel for agents"
        };
        self.welcome_asked(connection, level, secret, granted, how)
    }

    /// Welcomes the hello that waited on `connection`, taken from those that wait, at `level`,
    /// giving the tool `secret`, a new grant, if any, and keeping `granted`, the grant that let it
    /// in or was given it; logs it as `how`. Whether it was welcomed.
    fn welcome_asked(
        &self,
        connection: Arc<Connection<F>>,
        level: Level,
        secret: Option<String>,
        granted: Option<Granted>,
        how: &str,
    ) -> bool {
        let welcomed = locked(&connection.session).allow(level, secret);
        let Ok(FromTool::Welcomed { reply, .. }) = welcomed else {
            connection.shutdown();
            return false;
        };
        *locked(&connection.level) = level;
        *locked(&connection.granted) = granted;
        {
            let mut state = locked(&connection.state);
            post(&connection, &self.shared, &mut state, Outgoing::Line(reply));
        }
        tracing::info!(
            agent = ?connection.agent.agent.to_string(),
            client = ?connection.agent.client.to_string(),
            session = connection.number,
            %level,
            "{how}"
        );
        connection.attached.store(true, Ordering::Relaxed);
        locked(&self.shared.connections).push(connection);
        true
    }

    /// The person refused the agent whose hello waits under `session`: it is told so, and its agent
    /// and client are refused without asking for the rest of the run, the other hellos of theirs
    /// that wait included. Whether a hello still waited there.
    pub(crate) fn refuse(&self, session: u64) -> bool {
        let Some(connection) = self.take_ask(session) else {
            return false;
        };
        self.refuse_connection(&connection);
        let names = (&connection.agent.agent.name, &connection.agent.client.name);
        let same: Vec<u64> = locked(&self.shared.asks)
            .iter()
            .filter(|asked| {
                (
                    &asked.connection.agent.agent.name,
                    &asked.connection.agent.client.name,
                ) == names
            })
            .map(|asked| asked.connection.number)
            .collect();
        for session in same {
            if let Some(connection) = self.take_ask(session) {
                self.refuse_connection(&connection);
            }
        }
        true
    }

    /// Refuses the hello that waits on `connection`, taken from those that wait.
    fn refuse_connection(&self, connection: &Arc<Connection<F>>) {
        let session = connection.number;
        let refused = locked(&connection.session).refuse_asked(&mut locked(&self.shared.door));
        let Ok(FromTool::Refused { reply, .. }) = refused else {
            connection.shutdown();
            return;
        };
        tracing::info!(
            agent = ?connection.agent.agent.to_string(),
            client = ?connection.agent.client.to_string(),
            session,
            "the person refused an agent on the channel for agents"
        );
        let mut state = locked(&connection.state);
        post(connection, &self.shared, &mut state, Outgoing::Line(reply));
        // The writer writes the refusal last, then shuts the connection.
        state.finishing = true;
        connection.changed.notify_all();
    }

    /// Takes the hello that waits under `session` from those that wait.
    fn take_ask(&self, session: u64) -> Option<Arc<Connection<F>>> {
        let mut asks = locked(&self.shared.asks);
        let at = asks
            .iter()
            .position(|asked| asked.connection.number == session)?;
        asks.remove(at).map(|asked| Arc::clone(&asked.connection))
    }

    /// Does what the person decided at the prompt or the mark. The agent that it names, where it
    /// was still there, or had just left where the decision takes a right away: what it asks holds
    /// for that agent's return. *Always* keeps a grant for the agent, at the level
    /// that the person chose, and gives its tool the grant's secret, unless the system named no
    /// executable for it, which a grant needs, or the grants cannot be written, which the log says;
    /// a refusal holds for that agent and client for the rest of the run, their other hellos that
    /// wait included; an agent detached has its requests cancelled, and no secret lets it in again
    /// in this run ([`Door::set_detached`]); one that looks alone is refused, at once, the requests
    /// that change something, those that wait for the program to take them included, and so are the
    /// other sessions of that agent and client, now and for the rest of the run, whatever lets them
    /// in, until the person lets each act again, while their grants let them look alone in later
    /// runs too. A level past [`Level::Act`], which the person lends to no agent, is taken as it.
    pub fn decide(&self, decision: Decision) -> Option<Agent> {
        let (Decision::AllowOnce(session, _)
        | Decision::AllowAlways(session, _)
        | Decision::Refuse(session)
        | Decision::Detach(session)
        | Decision::Forget(session)
        | Decision::LookOnly(session)
        | Decision::LetAct(session)) = decision
        else {
            // A decision that the core gained: it lets no one in.
            return None;
        };
        let answers = matches!(
            decision,
            Decision::AllowOnce(..) | Decision::AllowAlways(..) | Decision::Refuse(_)
        );
        let agent = if answers {
            self.waiting_agent(session)?
        } else {
            self.attached_agent(session)?
        };
        let done = match decision {
            Decision::AllowOnce(_, level) => self.allow(session, level, false),
            Decision::AllowAlways(_, level) => self.allow(session, level, true),
            Decision::Refuse(_) => self.refuse(session),
            Decision::LetAct(_) => self.let_act(session),
            Decision::LookOnly(_) => {
                self.lower(&agent);
                true
            }
            Decision::Detach(_) => {
                self.detach(&agent);
                true
            }
            Decision::Forget(_) => {
                self.forget(&agent);
                true
            }
            _ => false,
        };
        done.then_some(agent)
    }

    /// The agent whose hello waits under `session` for the person's answer.
    fn waiting_agent(&self, session: u64) -> Option<Agent> {
        locked(&self.shared.asks)
            .iter()
            .find(|asked| asked.connection.number == session)
            .map(|asked| asked.connection.agent.clone())
    }

    /// The agent attached under `session`, or that has just left it; never the person's own tool.
    fn attached_agent(&self, session: u64) -> Option<Agent> {
        let attached = locked(&self.shared.connections)
            .iter()
            .filter(|connection| connection.holder != Holder::Person)
            .find(|connection| connection.number == session)
            .map(|connection| connection.agent.clone());
        attached.or_else(|| {
            locked(&self.shared.left)
                .iter()
                .find(|agent| agent.session == session)
                .cloned()
        })
    }

    /// Lets `agent`, carried by `client`, their versions aside, look alone for the rest of the run,
    /// attached or not yet: what the program that drives this one for the person asks, as an editor
    /// of its played game, once the person lowered that agent there. Its grants stay as they are.
    pub fn look_only(&self, agent: &Named, client: &Named) {
        self.look_alone(agent, client);
        tracing::info!(
            agent = ?agent.name,
            client = ?client.name,
            "the person lets an agent look alone, by the program that drives this one"
        );
    }

    /// Detaches every session of `agent`, carried by `client`, their versions aside, and lets no
    /// secret of theirs in again in this run, attached or not yet, as [`Listener::look_only`]
    /// lowers them.
    pub fn detach_agent(&self, agent: &Named, client: &Named) {
        locked(&self.shared.door).set_detached(agent, client);
        locked(&self.shared.grants).set_aside(agent, client);
        let theirs: Vec<Agent> = locked(&self.shared.connections)
            .iter()
            .filter(|connection| connection.is_an_agent_named(agent, client))
            .map(|connection| connection.agent.clone())
            .collect();
        for agent in &theirs {
            self.detach(agent);
        }
    }

    /// The level of `session` now; none once it closed, or for a session that the listener does
    /// not know: what a program reads again before it goes on with what the session asked, as a key
    /// that it holds down.
    pub fn level(&self, session: u64) -> Option<Level> {
        locked(&self.shared.connections)
            .iter()
            .find(|connection| connection.number == session)
            .filter(|connection| !locked(&connection.state).closed)
            .map(|connection| connection.level())
    }

    /// Lets `agent` look alone, with every session of its names, now and for the rest of the run,
    /// and its grants let it look in later runs too.
    fn lower(&self, agent: &Agent) {
        self.look_alone(&agent.agent, &agent.client);
        // Written with no other lock held, which the connections' threads take.
        if let Err(error) = locked(&self.shared.grants).lower(&agent.agent, &agent.client) {
            tracing::warn!(
                %error,
                "the grants cannot be written: the agent looks alone in this run, and may act again \
                 in the next"
            );
        }
        tracing::info!(
            agent = ?agent.agent.to_string(),
            session = agent.session,
            "the person lets an agent look alone on the channel for agents"
        );
    }

    /// Every session of `agent`, carried by `client`, looks alone, now and for the rest of the run.
    fn look_alone(&self, agent: &Named, client: &Named) {
        let mut door = locked(&self.shared.door);
        door.set_looks_only(agent, client, true);
        for connection in locked(&self.shared.connections).iter() {
            if connection.is_an_agent_named(agent, client) {
                connection.set_level(Level::Look);
            }
        }
    }

    /// Lets the agent of `session` act, that session alone, at the level that let it in if that one
    /// is wider. Whether it was attached, and is not the person's own tool.
    fn let_act(&self, session: u64) -> bool {
        let mut door = locked(&self.shared.door);
        let connections = locked(&self.shared.connections);
        // One that closed is none of the agent's sessions any more, though no frame dropped it yet.
        let Some((raised, let_in)) = connections
            .iter()
            .filter(|connection| connection.number == session)
            .filter(|connection| !locked(&connection.state).closed)
            .find_map(|connection| match connection.holder {
                Holder::Agent(let_in) => Some((connection, let_in)),
                Holder::Person => None,
            })
        else {
            return false;
        };
        raised.set_level(let_in.max(Level::Act));
        let Agent { agent, client, .. } = &raised.agent;
        // Kept while one of theirs still looks alone, so that none acts again by coming back.
        let kept = door.looks_only(agent, client)
            && connections.iter().any(|connection| {
                connection.is_an_agent_named(agent, client) && connection.level() == Level::Look
            });
        door.set_looks_only(agent, client, kept);
        tracing::info!(
            agent = ?agent.to_string(),
            session,
            "the person lets an agent act on the channel for agents"
        );
        true
    }

    /// The agents attached that the mark names, in the order they came: every connection welcomed
    /// and not closed, but the one of the tool that drives the program for the person
    /// ([`Incoming::for_the_person`]); each that comes or goes wakes the program
    /// (`docs/adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md`).
    pub fn attached(&self) -> Vec<Attached> {
        locked(&self.shared.connections)
            .iter()
            .filter(|connection| !locked(&connection.state).closed)
            .filter(|connection| connection.holder != Holder::Person)
            .map(|connection| Attached {
                agent: connection.agent.clone(),
                granted: locked(&connection.granted).is_some(),
                level: connection.level(),
                asked_to_act: connection.asked_to_act.load(Ordering::Relaxed),
            })
            .collect()
    }

    /// Detaches `agent`, as the person asks from the mark: no secret that it has lets it in again
    /// in this run, and the connection of its session, where it still has one, is shut, its
    /// requests cancelled.
    pub(crate) fn detach(&self, agent: &Agent) {
        // Before its connection shuts, so that a tool that connects again at once finds the door
        // shut: one let in before is among the connections already.
        locked(&self.shared.door).set_detached(&agent.agent, &agent.client);
        locked(&self.shared.grants).set_aside(&agent.agent, &agent.client);
        tracing::info!(
            session = agent.session,
            "the person detached an agent from the channel for agents"
        );
        let connection = locked(&self.shared.connections)
            .iter()
            .find(|connection| connection.number == agent.session)
            .map(Arc::clone);
        let Some(connection) = connection else {
            return;
        };
        // Closed at once, under its lock, so that this frame takes none of its requests and those
        // that the program holds read as cancelled; its threads end as the stream shuts.
        let inbox = {
            let mut state = locked(&connection.state);
            state.closed = true;
            self.shared.unsubscribe_all(&mut state);
            connection.changed.notify_all();
            std::mem::take(&mut state.inbox)
        };
        drop(inbox);
        connection.shutdown();
    }

    /// Detaches `agent` and forgets every grant of its names, which let it in no more, as the
    /// person asks from the mark.
    pub(crate) fn forget(&self, agent: &Agent) {
        self.detach(agent);
        if let Err(error) = locked(&self.shared.grants).forget(&agent.agent, &agent.client) {
            tracing::warn!(%error, "the grants cannot be written: they are forgotten for this run");
        }
    }

    /// At most `most` requests, one of each connection, starting from the connection whose turn it
    /// is.
    fn take(&self, most: usize) -> Vec<Incoming<F>> {
        let mut connections = locked(&self.shared.connections);
        connections.retain(|connection| {
            let closed = locked(&connection.state).closed;
            if closed && connection.holder != Holder::Person {
                let mut left = locked(&self.shared.left);
                if left.len() >= MAX_WELCOMED {
                    left.pop_front();
                }
                left.push_back(connection.agent.clone());
            }
            !closed
        });
        let count = connections.len();
        let first = self.turn.load(Ordering::Relaxed);
        let mut taken = Vec::new();
        for at in 0..count {
            if taken.len() == most {
                break;
            }
            let connection = &connections[(first + at) % count];
            if self.shared.behind(connection) {
                continue;
            }
            let mut state = locked(&connection.state);
            // After a line that is not a message, nothing more is done.
            if state.finishing {
                state.inbox.clear();
                continue;
            }
            while let Some((id, request)) = state.inbox.pop_front() {
                if state.cancelled.contains(&id) {
                    post(
                        connection,
                        &self.shared,
                        &mut state,
                        Outgoing::answer(id, Err(cancelled()), Arc::default()),
                    );
                    continue;
                }
                let (asks, level) = (F::asks(&request), connection.level());
                if asks > level {
                    if connection.refused(asks, level) {
                        // The mark says so at the next frame.
                        (self.shared.wake)();
                    }
                    post(
                        connection,
                        &self.shared,
                        &mut state,
                        Outgoing::answer(id, Err(not_allowed(asks, level)), Arc::default()),
                    );
                    continue;
                }
                if taken.is_empty() {
                    self.turn.store((first + at + 1) % count, Ordering::Relaxed);
                }
                taken.push(Incoming {
                    request,
                    id,
                    connection: Arc::clone(connection),
                    shared: Arc::clone(&self.shared),
                    answered: false,
                });
                break;
            }
        }
        taken
    }
}

impl<F: Families> Shared<F> {
    /// Adds `connection`, welcomed for `proof`, to those served, at the level that the door gives
    /// it now; false where the door lets it in no more. The door stays locked meanwhile, so that a
    /// decision of the person's finds the connection or is found by it.
    fn serve(&self, connection: Arc<Connection<F>>, proof: Proof) -> bool {
        let door = locked(&self.door);
        let Agent { agent, client, .. } = &connection.agent;
        let Some(level) = door.lets_in(agent, client, proof) else {
            return false;
        };
        connection.set_level(level);
        locked(&self.connections).push(connection);
        true
    }

    /// Starts the subscriptions of `state`'s connection to `events`, each with an empty cell, so
    /// that a second subscription writes the current value again; then raises the count of
    /// subscriptions started, after the counts of subscribers, with `Release`, so that a program that
    /// reads it with `Acquire` finds them counted. The caller wakes the program once it let go of
    /// `state`, for it to publish the first values.
    fn subscribe(&self, state: &mut State<F>, events: &[String]) {
        for event in events {
            if state
                .subscribed
                .insert(event.clone(), Cell::default())
                .is_none()
                && let Some(count) = self.subscribers.get(event)
            {
                count.fetch_add(1, Ordering::Relaxed);
            }
        }
        self.subscriptions.fetch_add(1, Ordering::Release);
    }

    /// Ends the subscriptions of `state`'s connection to `events`, their cells dropped: nothing
    /// of theirs is written after.
    fn unsubscribe<'a>(&self, state: &mut State<F>, events: impl IntoIterator<Item = &'a String>) {
        for event in events {
            if state.subscribed.remove(event).is_some()
                && let Some(count) = self.subscribers.get(event)
            {
                count.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }

    /// Ends every subscription of `state`'s connection, as it closes or its reader finished.
    fn unsubscribe_all(&self, state: &mut State<F>) {
        let events: Vec<String> = state.subscribed.keys().cloned().collect();
        self.unsubscribe(state, &events);
    }

    /// Whether `connection`'s writer is too far behind for the program to take its requests.
    fn behind(&self, connection: &Connection<F>) -> bool {
        let own = connection.unwritten.load(Ordering::Relaxed);
        own > MAX_UNWRITTEN
            || (own > 0 && self.unwritten.load(Ordering::Relaxed) > MAX_UNWRITTEN_ALL)
    }

    /// Counts `bytes` of `connection` written or dropped, and wakes the program when a connection may
    /// give requests again.
    fn release(&self, connection: &Connection<F>, bytes: u64) {
        let own = connection.unwritten.fetch_sub(bytes, Ordering::Relaxed);
        let all = self.unwritten.fetch_sub(bytes, Ordering::Relaxed);
        // Behind no longer: past its own bound before, or past the program's while it held
        // something, which it no longer does.
        let caught_up = (own > MAX_UNWRITTEN && own - bytes <= MAX_UNWRITTEN)
            || (all > MAX_UNWRITTEN_ALL && all - bytes <= MAX_UNWRITTEN_ALL)
            || (own > 0 && own == bytes && all > MAX_UNWRITTEN_ALL);
        if caught_up {
            (self.wake)();
        }
    }
}

impl<F: Families> Drop for Listener<F> {
    /// Answers every request that the program did not take that it has stopped, and every one that
    /// comes on a connection welcomed; ends the thread that accepts the connections, through a
    /// connection of its own, then removes the socket's name. Waits for the answers left to be
    /// written, half a second at most: the program may end as this returns, and its writers with
    /// it.
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Relaxed);
        self.closing.store(true, Ordering::Relaxed);
        drop(Stream::connect(self.address.as_str(), WAKE_TIMEOUT));
        self.place = None;
        // The hellos that wait for the person are told no more: their tools see the end.
        for asked in locked(&self.shared.asks).drain(..) {
            asked.connection.shutdown();
        }
        // Copied out of the lock, which a connection that ends takes.
        let connections = locked(&self.shared.connections).clone();
        for connection in &connections {
            let mut state = locked(&connection.state);
            while let Some((id, _)) = state.inbox.pop_front() {
                post(
                    connection,
                    &self.shared,
                    &mut state,
                    Outgoing::answer(id, Err(stopped()), Arc::default()),
                );
            }
        }
        let until = Instant::now() + LAST_ANSWERS;
        for connection in &connections {
            let mut state = locked(&connection.state);
            while !state.closed && connection.unwritten.load(Ordering::Relaxed) > 0 {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                state = connection
                    .changed
                    .wait_timeout(state, left)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
        }
    }
}

/// The fault of a request that its tool cancelled before it changed anything.
fn cancelled() -> Fault {
    Fault::new(
        Fault::CANCELLED,
        "the tool cancelled the request before the program did it",
    )
}

/// The refusal of a request that asks the level `asks` of a session of the level `level`
/// ([`Fault::NOT_ALLOWED`]): what a program answers one that it held while the person lowered its
/// session.
pub fn not_allowed(asks: Level, level: Level) -> Fault {
    Fault::new(
        Fault::NOT_ALLOWED,
        if asks > Level::Act {
            format!(
                "the program does this for the tool that started it alone (it asks {asks}, and \
                 this agent's level is {level})"
            )
        } else {
            format!(
                "the person lets this agent look, not change anything, until they let it act at the \
                 mark that names it in the program's window (it asks {asks}, and this agent's level \
                 is {level})"
            )
        },
    )
}

fn stopped() -> Fault {
    Fault::new(Fault::REFUSED, STOPPED)
}

/// Leaves `outgoing` for `connection`'s writer, `state` being its own, locked; dropped when the
/// connection closed, where nothing waits for it, or once its reader finished, so that the reason
/// is written last.
fn post<F: Families>(
    connection: &Connection<F>,
    shared: &Shared<F>,
    state: &mut State<F>,
    outgoing: Outgoing<F>,
) {
    if state.closed || state.finishing {
        return;
    }
    let size = outgoing.size();
    connection.unwritten.fetch_add(size, Ordering::Relaxed);
    shared.unwritten.fetch_add(size, Ordering::Relaxed);
    state.outbox.push_back(outgoing);
    connection.changed.notify_all();
}

impl<F: Families> Incoming<F> {
    /// The request.
    pub fn request(&self) -> &F::Request {
        &self.request
    }

    /// The most that a page of a list holds for the request: what its tool reads, in this
    /// process, whose number the channel draws once from the system's randomness
    /// (`uwui_agent::page`). A request that asks less narrows it ([`Page::within`]).
    pub fn page(&self) -> Page {
        Page::new(program_number(), self.connection.reads.line)
    }

    /// Whether its tool cancelled it, or closed its connection: a request that has changed nothing
    /// yet is then answered [`Incoming::cancel`], and never done
    /// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
    pub fn cancelled(&self) -> bool {
        let state = locked(&self.connection.state);
        state.closed || state.finishing || state.cancelled.contains(&self.id)
    }

    /// The number of the session that it came on, from 1, each connection's its own among those of
    /// every listener of the process: what the program names the agent that did what the request
    /// does by, as `uwui_agent::Agent::session` does.
    pub fn session(&self) -> u64 {
        self.connection.number
    }

    /// The agent that made it, as [`Listener::attached`] names it, whichever secret let it in: whom
    /// the program names as the author of what the request does.
    pub fn agent(&self) -> &Agent {
        &self.connection.agent
    }

    /// Whether its secret is the pass that the tool that started the program drew for itself, to
    /// drive it for the person ([`Token::for_the_person`]), as an editor its played game: what it
    /// asks is the person's doing, and the mark does not name it.
    pub fn for_the_person(&self) -> bool {
        self.connection.holder == Holder::Person
    }

    /// The level of its session now, which the person may have lowered since the program took it.
    pub fn level(&self) -> Level {
        self.connection.level()
    }

    /// Whether `other` came on the same connection: what a program counts the requests that it holds
    /// of one connection by ([`MAX_WAITS`]).
    pub fn same_connection(&self, other: &Incoming<F>) -> bool {
        Arc::ptr_eq(&self.connection, &other.connection)
    }

    /// Answers the request with `reply`.
    pub fn answer(self, reply: F::Reply) {
        self.answer_with(reply, Arc::default());
    }

    /// Answers the request with `reply`, and `payload` after it, as an image has its pixels:
    /// shared, so that the captures of one frame hold its image once.
    pub fn answer_with(mut self, reply: F::Reply, payload: Arc<Vec<u8>>) {
        self.finish(Ok(reply), payload);
    }

    /// Answers the request that its tool cancelled before it changed anything with the fault
    /// `CANCELLED`, without doing it.
    pub fn cancel(mut self) {
        self.finish(Err(cancelled()), Arc::default());
    }

    fn finish(&mut self, outcome: Result<F::Reply, Fault>, payload: Arc<Vec<u8>>) {
        self.answered = true;
        let mut state = locked(&self.connection.state);
        post(
            &self.connection,
            &self.shared,
            &mut state,
            Outgoing::answer(self.id, outcome, payload),
        );
    }
}

impl<F: Families> Drop for Incoming<F> {
    fn drop(&mut self) {
        if !self.answered {
            self.finish(Err(stopped()), Arc::default());
        }
    }
}

/// The number of this process, which binds the cursors of its lists to it: drawn once from the
/// system's randomness, or, where it gives none, from the standard library's hashing keys.
fn program_number() -> u64 {
    static NUMBER: OnceLock<u64> = OnceLock::new();
    *NUMBER.get_or_init(|| {
        let mut bits = [0; 8];
        match getrandom::fill(&mut bits) {
            Ok(()) => u64::from_le_bytes(bits),
            Err(_) => std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0_u8),
        }
    })
}

/// Counts a connection among others while it lives: those that wait for their hello, those
/// welcomed.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Reads from a stream until a moment, whatever the number of reads: a peer that sends a byte at a
/// time cannot hold a connection past it.
struct Until<'a> {
    stream: &'a mut Stream,
    until: Instant,
}

impl Read for Until<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(bytes)
    }
}

/// Serves a connection: closes it unread when its peer is a process of another user; else
/// welcomes, refuses or holds its hello for the person's answer, then reads its requests and hands
/// them to the program, while a writer of its own writes the answers, until the connection or the
/// program ends. `waits` counts it among the connections that wait for their first message, until
/// it came, or until the person answered for one that the door asks about.
fn serve<F: Families>(stream: Stream, waits: Counted, program: &str, shared: &Arc<Shared<F>>) {
    let mut stream = stream;
    let peer = match stream.peer() {
        Ok(peer) if peer.user == shared.user => peer,
        Ok(peer) => {
            tracing::warn!(
                process = peer.process,
                "a connection to the channel for agents of a process of another user is closed"
            );
            stream.shutdown();
            return;
        }
        Err(error) => {
            tracing::warn!(%error, "a connection to the channel for agents whose peer the system does not name is closed");
            stream.shutdown();
            return;
        }
    };
    let mut session = ProgramSession::new(program, F::families(), F::events(), InFlight::DEFAULT);
    let mut reader = Reader::new(Limits::HELLO);
    let first = receive(
        &mut Until {
            stream: &mut stream,
            until: Instant::now() + HELLO_TIMEOUT,
        },
        &mut reader,
    );
    // A tool waits as long as it likes between its requests, and for the person's answer.
    if stream.set_read_timeout(None).is_err() {
        return;
    }
    let frame = match first {
        Ok(frame) => frame,
        Err(ChannelError::Io(error)) => {
            close(
                &mut stream,
                &session,
                &format!("the hello could not be read in time: {error}"),
            );
            return;
        }
        Err(error) => {
            close(&mut stream, &session, &why(&error));
            return;
        }
    };
    let executable = crate::sys::executable(peer.process);
    let Some(judged) = judge(
        &mut stream,
        &mut session,
        frame,
        executable.as_deref(),
        shared,
    ) else {
        return;
    };
    reader.set_limits(Limits {
        line: MAX_REQUEST,
        bytes: 0,
    });
    let (Ok(writing), Ok(shutting)) = (stream.try_clone(), stream.try_clone()) else {
        return;
    };
    let number = SESSIONS.fetch_add(1, Ordering::Relaxed) + 1;
    let agent = Agent {
        agent: judged.agent,
        client: judged.client,
        executable,
        session: number,
    };
    let connection = Arc::new(Connection {
        session: Mutex::new(session),
        number,
        state: Mutex::new(State::default()),
        changed: Condvar::new(),
        unwritten: AtomicU64::new(0),
        reads: judged.reads,
        agent,
        holder: judged.holder,
        level: Mutex::new(judged.holder.level()),
        asked_more: AtomicBool::new(false),
        asked_to_act: AtomicBool::new(false),
        granted: Mutex::new(judged.granted),
        place: Mutex::new(Some(judged.place)),
        stream: Mutex::new(Some(shutting)),
        attached: AtomicBool::new(false),
        waiting_grant: Mutex::new(judged.waiting_grant),
    });
    match judged.welcome {
        // Among the program's connections, and the program woken to show its mark, before the
        // tool reads its welcome, which the writer writes first: a request that follows it finds
        // its connection there.
        Some((welcomed, proof)) => {
            drop(waits);
            if !shared.serve(Arc::clone(&connection), proof) {
                tracing::info!(session = number, "the person detached an agent as it came");
                stream.shutdown();
                return;
            }
            attached(
                &connection,
                peer.process,
                "an agent connected to the channel for agents",
            );
            connection.attached.store(true, Ordering::Relaxed);
            (shared.wake)();
            let mut state = locked(&connection.state);
            post(&connection, shared, &mut state, Outgoing::Line(welcomed));
        }
        // The program asks the person at its next frame; the welcome or the refusal follows the
        // answer ([`Listener::allow`]).
        None => {
            tracing::info!(
                agent = ?connection.agent.agent.to_string(),
                client = ?connection.agent.client.to_string(),
                process = peer.process,
                session = number,
                "an agent asks the person to drive the program through the channel for agents"
            );
            locked(&shared.asks).push_back(Asked {
                connection: Arc::clone(&connection),
                _waits: waits,
            });
            (shared.wake)();
        }
    }
    let writer = {
        let (connection, shared) = (Arc::clone(&connection), Arc::clone(shared));
        thread::Builder::new()
            .name("uwui agent channel writer".to_owned())
            .spawn(move || write_answers(writing, &connection, &shared))
    };
    let mut writer = writer.ok();
    if writer.is_some() {
        read_requests(&mut stream, &mut reader, &connection, shared);
    }
    // After a line that is not a message, the writer writes what it was left and the reason, then
    // ends, or ends once the tool is gone.
    if locked(&connection.state).finishing
        && let Some(writer) = writer.take()
    {
        let _ = writer.join();
    }
    // The tool closed or broke the connection: its requests are cancelled, and the program told, so
    // that what waits for a frame for them is dropped.
    let (inbox, outbox) = {
        let mut state = locked(&connection.state);
        state.closed = true;
        shared.unsubscribe_all(&mut state);
        connection.changed.notify_all();
        (
            std::mem::take(&mut state.inbox),
            std::mem::take(&mut state.outbox),
        )
    };
    // Dropped out of the lock that the program's thread takes: an answer may hold a frame's image.
    drop(inbox);
    shared.release(&connection, outbox.iter().map(Outgoing::size).sum());
    drop(outbox);
    // A writer blocked on the connection ends with it.
    stream.shutdown();
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    drop(locked(&connection.stream).take());
    // A hello that waited for the person's answer leaves with its tool, and takes its prompt away.
    locked(&shared.asks).retain(|asked| !Arc::ptr_eq(&asked.connection, &connection));
    if connection.attached.load(Ordering::Relaxed) {
        tracing::info!(
            agent = ?connection.agent.agent.to_string(),
            session = number,
            "an agent detached from the channel for agents"
        );
    }
    (shared.wake)();
    drop(locked(&connection.place).take());
}

/// Logs `connection`'s agent, of the process `process`, as `what` says it came.
fn attached<F: Families>(connection: &Connection<F>, process: u32, what: &str) {
    // Escaped, as fields: what a connection says it is must not make lines of the log.
    tracing::info!(
        agent = ?connection.agent.agent.to_string(),
        client = ?connection.agent.client.to_string(),
        executable = ?connection.agent.executable,
        process,
        session = connection.number,
        "{what}"
    );
}

/// What the door made of a hello that it did not refuse.
struct Judged {
    agent: Named,
    client: Named,
    reads: Limits,
    /// Its place among the connections served.
    place: Counted,
    /// Whom its secret lets in, or would once the person allows it.
    holder: Holder,
    /// The grant that let it in.
    granted: Option<Granted>,
    /// The grant that its hello gave while the program showed no mark.
    waiting_grant: Option<Granted>,
    /// The welcome to send, and what its secret proved; none while the person is asked.
    welcome: Option<(Vec<u8>, Proof)>,
}

/// Judges the hello `frame` of a process whose executable the system names `executable`: by the
/// token, the person's grants and the door. `None` once it is refused and told why: who has not the
/// token learns nothing of the others.
fn judge<F: Families>(
    stream: &mut Stream,
    session: &mut ProgramSession,
    frame: uwui_agent::Frame,
    executable: Option<&str>,
    shared: &Shared<F>,
) -> Option<Judged> {
    let id = match &frame.message {
        uwui_agent::Message::Request { id, .. } => Some(*id),
        _ => None,
    };
    // An agent that the person lets in acts at most, as the person could.
    let mut holder = Holder::Agent(Level::Act);
    let mut granted = None;
    let mut waiting_grant = None;
    let mut proof = Proof::Neither;
    let received = {
        let door = locked(&shared.door);
        session.receive(frame, &door, |hello| {
            let (secret, agent, client) = (&hello.secret, &hello.agent, &hello.client);
            let token = shared.token.as_ref();
            if let Some(proved) = token.and_then(|token| token.proves(secret, agent, client)) {
                proof = match proved {
                    Holder::Person => Proof::Person,
                    Holder::Agent(level) => Proof::Token(level),
                };
                // One that the person detached is asked about as one without a secret.
                if door.lets_in(agent, client, proof).is_some() {
                    holder = proved;
                }
                return proof;
            }
            let Some(proved) = locked(&shared.grants)
                .proves(secret, executable, agent, client)
                .cloned()
            else {
                return proof;
            };
            let granting = Proof::Grant(proved.level());
            // A door that asks no one refuses a grant as such; one that asks holds it until the
            // mark shows, but for an agent that the person detached, whom it asks about.
            if shared.marked.load(Ordering::Relaxed) || !door.asks() {
                proof = granting;
                granted = door.lets_in(agent, client, granting).map(|_| proved);
            } else if door.lets_in(agent, client, granting).is_some() {
                waiting_grant = Some(proved);
            }
            proof
        })
    };
    let (agent, client, reads, welcome) = match received {
        Ok(FromTool::Welcomed {
            agent,
            client,
            reads,
            reply,
            ..
        }) => (agent, client, reads, Some((reply, proof))),
        Ok(FromTool::Ask {
            agent,
            client,
            reads,
        }) => (agent, client, reads, None),
        Ok(FromTool::Refused { reason, reply }) => {
            tracing::warn!("a connection to the channel for agents is refused: {reason:?}");
            let _ = send(stream, &reply, &[]);
            return None;
        }
        _ => return None,
    };
    if shared.welcomed.fetch_add(1, Ordering::Relaxed) >= MAX_WELCOMED {
        shared.welcomed.fetch_sub(1, Ordering::Relaxed);
        let reason = format!(
            "the program serves {MAX_WELCOMED} connections already: close one, then connect again"
        );
        tracing::warn!("a connection to the channel for agents is refused: {reason}");
        if let Ok(reply) = session.refuse(id, &reason) {
            let _ = send(stream, &reply, &[]);
        }
        return None;
    }
    Some(Judged {
        agent,
        client,
        reads,
        place: Counted(Arc::clone(&shared.welcomed)),
        holder,
        granted,
        waiting_grant,
        welcome,
    })
}

/// Reads the connection's requests until it closes: hands each one that reads to the program, answers
/// itself what the session answers, and marks what the tool cancels. While what it was sent and did
/// not write passes its bound, it reads nothing, and handles none of what it read.
fn read_requests<F: Families>(
    stream: &mut Stream,
    reader: &mut Reader,
    connection: &Connection<F>,
    shared: &Shared<F>,
) {
    loop {
        if !wait_for_room(connection) {
            return;
        }
        let frame = match receive(stream, reader) {
            Ok(frame) => frame,
            // The tool closed the connection, or broke it, or its writer did.
            Err(ChannelError::Io(_)) => return,
            // A line that is not a message loses the framing: the next one cannot be found, and
            // the connection is closed, with the reason, once what was left to write is written.
            Err(error) => {
                let reason = why(&error);
                tracing::warn!("a connection to the channel for agents is closed: {reason:?}");
                let line = locked(&connection.session).unreadable(&reason);
                let mut state = locked(&connection.state);
                if let Ok(line) = line {
                    post(connection, shared, &mut state, Outgoing::Line(line));
                }
                state.finishing = true;
                // The reason is the last line written: no event follows it.
                shared.unsubscribe_all(&mut state);
                connection.changed.notify_all();
                return;
            }
        };
        // A reader blocked on the socket while the bytes unwritten passed their bound holds the
        // one message it read until they no longer do.
        if !wait_for_room(connection) {
            return;
        }
        let received =
            locked(&connection.session).receive(frame, &Door::closed(), |_| Proof::Neither);
        match received {
            Ok(FromTool::Request {
                id,
                family,
                name,
                params,
                ..
            }) => {
                // Read into its type before the lock, which the program's thread takes.
                let request = F::read_request(&family, &format!("{family}/{name}"), params);
                let mut state = locked(&connection.state);
                let answer = |outcome| Outgoing::answer(id, outcome, Arc::default());
                match request {
                    Err(fault) => post(connection, shared, &mut state, answer(Err(fault))),
                    Ok(_) if shared.stopped.load(Ordering::Relaxed) => {
                        post(connection, shared, &mut state, answer(Err(stopped())));
                    }
                    Ok(request) => {
                        state.inbox.push_back((id, request));
                        drop(state);
                        (shared.wake)();
                    }
                }
            }
            // Started, or answered that the program stopped, as the writer takes it.
            Ok(FromTool::Subscribe { id, events }) => {
                let mut state = locked(&connection.state);
                post(
                    connection,
                    shared,
                    &mut state,
                    Outgoing::Subscribe { id, events },
                );
            }
            Ok(FromTool::Unsubscribe { id, events }) => {
                let mut state = locked(&connection.state);
                post(
                    connection,
                    shared,
                    &mut state,
                    Outgoing::Unsubscribe { id, events },
                );
            }
            Ok(FromTool::Answered { reply }) => {
                let mut state = locked(&connection.state);
                post(connection, shared, &mut state, Outgoing::Line(reply));
            }
            Ok(FromTool::Cancel { id }) => {
                // A cancel read just as its answer leaves for the writer may stay here, the request
                // no longer in flight: harmless, as the core's tool never uses a number twice
                // (`docs/debt.md`).
                locked(&connection.state).cancelled.insert(id);
                (shared.wake)();
            }
            Ok(_) => {}
            Err(_) => return,
        }
    }
}

/// Waits while what the connection was sent and did not write passes its bound: one answer larger
/// is written alone, and the reading goes on once it is. Whether the connection is still open.
fn wait_for_room<F: Families>(connection: &Connection<F>) -> bool {
    let mut state = locked(&connection.state);
    while connection.unwritten.load(Ordering::Relaxed) > MAX_UNWRITTEN && !state.closed {
        state = waited(&connection.changed, state);
    }
    !state.closed
}

impl<F: Families> Connection<F> {
    /// The level of its session now.
    fn level(&self) -> Level {
        *locked(&self.level)
    }

    /// Gives its session `level`, as the person chose: what it asked before counts no more.
    fn set_level(&self, level: Level) {
        *locked(&self.level) = level;
        self.asked_to_act.store(false, Ordering::Relaxed);
    }

    /// Whether it is open, of `agent` carried by `client`, their versions aside, and not the
    /// person's own tool.
    fn is_an_agent_named(&self, agent: &Named, client: &Named) -> bool {
        self.holder != Holder::Person
            && self.agent.agent.name == agent.name
            && self.agent.client.name == client.name
            && !locked(&self.state).closed
    }

    /// Its agent asked `asks`, past its `level`: says so in the log, the first time, as an agent
    /// that asks again and again fills no log, and keeps for the mark that it asked to act. Whether
    /// the mark has that to show anew.
    fn refused(&self, asks: Level, level: Level) -> bool {
        if !self.asked_more.swap(true, Ordering::Relaxed) {
            tracing::info!(
                agent = ?self.agent.agent.to_string(),
                session = self.number,
                %asks,
                %level,
                "an agent asked more than its level on the channel for agents"
            );
        }
        // What only the tool that started the program may ask, the person cannot allow.
        asks <= Level::Act && !self.asked_to_act.swap(true, Ordering::Relaxed)
    }

    /// Shuts its stream, which ends its threads' reads and writes, if it has not ended yet.
    fn shutdown(&self) {
        if let Some(stream) = locked(&self.stream).as_ref() {
            stream.shutdown();
        }
    }
}

/// What a connection's writer writes next.
enum Next<F: Families> {
    /// An item of the outbox, which it took, and the bytes that it was counted as holding.
    Item(Outgoing<F>, u64),
    /// The values of the events that waited in their cells, each differing from the last that it
    /// wrote of its event.
    Events(Vec<(String, Arc<Value>)>),
}

/// Writes the connection's answers in the order they were left, each answer's line then its
/// bytes, and between two of them the events that wait, each once, until the connection closes, a
/// write fails, or the reader finished and nothing is left; frees each request's place once it
/// takes its answer, and starts or ends a subscription as it takes its answer, so that its first
/// value follows the answer and nothing follows its end's
/// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
fn write_answers<F: Families>(mut stream: Stream, connection: &Connection<F>, shared: &Shared<F>) {
    // Whether the events that wait go before the outbox's next item: once after each item, so
    // that an event waits behind one message at most, and an event that changes as often as it is
    // written holds up no answer.
    let mut events_first = false;
    loop {
        let mut subscribed = false;
        let next = {
            let mut state = locked(&connection.state);
            loop {
                if state.closed {
                    return;
                }
                if events_first {
                    events_first = false;
                    let due = due_events(&mut state);
                    if !due.is_empty() {
                        break Next::Events(due);
                    }
                }
                if let Some(mut outgoing) = state.outbox.pop_front() {
                    events_first = true;
                    let size = outgoing.size();
                    match &outgoing {
                        Outgoing::Answer { id, .. } => {
                            state.cancelled.remove(id);
                        }
                        Outgoing::Subscribe { id, .. } | Outgoing::Unsubscribe { id, .. }
                            if state.cancelled.remove(id) =>
                        {
                            // Cancelled before it changed anything: answered so, and not done.
                            outgoing = Outgoing::answer(*id, Err(cancelled()), Arc::default());
                        }
                        // A program that stopped meanwhile publishes nothing: no first value
                        // would follow the answer.
                        Outgoing::Subscribe { id, .. }
                            if shared.stopped.load(Ordering::Relaxed) =>
                        {
                            outgoing = Outgoing::answer(*id, Err(stopped()), Arc::default());
                        }
                        // Once the reader finished, the reason is the last line: a subscription
                        // that waited is answered, and starts nothing.
                        Outgoing::Subscribe { events, .. } => {
                            if !state.finishing {
                                shared.subscribe(&mut state, events);
                                subscribed = true;
                            }
                        }
                        Outgoing::Unsubscribe { events, .. } => {
                            shared.unsubscribe(&mut state, events);
                        }
                        Outgoing::Line(_) => {}
                    }
                    break Next::Item(outgoing, size);
                }
                let due = due_events(&mut state);
                if !due.is_empty() {
                    break Next::Events(due);
                }
                if state.finishing {
                    drop(state);
                    // The reason or the refusal was the last line: the reader, which may wait on
                    // the connection for a tool that waits too, ends with it.
                    stream.shutdown();
                    return;
                }
                state = waited(&connection.changed, state);
            }
        };
        if subscribed {
            // The program publishes the first values at its next frame.
            (shared.wake)();
        }
        let (size, written) = match next {
            Next::Item(outgoing, size) => (size, write_item(&mut stream, connection, outgoing)),
            Next::Events(events) => (0, write_events(&mut stream, connection, events)),
        };
        if size > 0 {
            shared.release(connection, size);
        }
        {
            let mut state = locked(&connection.state);
            if written.is_err() {
                state.closed = true;
            }
            connection.changed.notify_all();
        }
        if written.is_err() {
            // The reader, blocked on the connection, ends with it.
            stream.shutdown();
            return;
        }
    }
}

/// Takes the value that waits in each cell of `state`, and gives those that differ from the last
/// value written of their event, which they become.
fn due_events<F: Families>(state: &mut State<F>) -> Vec<(String, Arc<Value>)> {
    let mut due = Vec::new();
    for (event, cell) in &mut state.subscribed {
        if let Some(value) = cell.waiting.take()
            && cell.written.as_deref() != Some(&*value)
        {
            cell.written = Some(Arc::clone(&value));
            due.push((event.clone(), value));
        }
    }
    due
}

/// Writes `outgoing`, an item of the connection's outbox, taken from it: a line, an answer and the
/// bytes that follow it, or the answer to a subscription or its end.
fn write_item<F: Families>(
    stream: &mut Stream,
    connection: &Connection<F>,
    outgoing: Outgoing<F>,
) -> io::Result<()> {
    match outgoing {
        Outgoing::Line(line) => send(stream, &line, &[]),
        Outgoing::Answer {
            id,
            outcome,
            payload,
            ..
        } => {
            let outcome = match outcome.map(|reply| F::write_reply(&reply)) {
                Ok(Ok(outcome)) => outcome,
                Ok(Err(error)) => Err(Fault::new(Fault::REFUSED, why(&error))),
                Err(fault) => Err(fault),
            };
            // Its place freed before the tool can read the answer, so that a tool that sends
            // again as soon as it read one is never refused.
            let answer = {
                let mut session = locked(&connection.session);
                session.written(id);
                session.answer(id, outcome, payload.len())
            };
            answer
                .map_err(io::Error::other)
                .and_then(|(line, follow)| send(stream, &line, &payload[..follow]))
        }
        Outgoing::Subscribe { id, .. } | Outgoing::Unsubscribe { id, .. } => {
            let answer = {
                let mut session = locked(&connection.session);
                session.written(id);
                session.subscribed(id)
            };
            answer
                .map_err(io::Error::other)
                .and_then(|line| send(stream, &line, &[]))
        }
    }
}

/// Writes `events`, each as the core's event of its name, but one larger than the tool reads,
/// which is dropped, and logged.
fn write_events<F: Families>(
    stream: &mut Stream,
    connection: &Connection<F>,
    events: Vec<(String, Arc<Value>)>,
) -> io::Result<()> {
    for (event, value) in events {
        let line = locked(&connection.session).event(&event, Value::clone(&value));
        match line {
            Ok(Some(line)) => send(stream, &line, &[])?,
            Ok(None) => {
                tracing::warn!(%event, "an event of the channel for agents is larger than its tool reads, and dropped");
            }
            Err(error) => {
                tracing::warn!(%event, error = %why(&error), "an event of the channel for agents is not written");
            }
        }
    }
    Ok(())
}

/// Tells the tool why its connection is closed, as an answer to no request.
fn close(stream: &mut Stream, session: &ProgramSession, reason: &str) {
    // Escaped: the reason may quote what the connection sent.
    tracing::warn!("a connection to the channel for agents is closed: {reason:?}");
    if let Ok(line) = session.unreadable(reason) {
        let _ = send(stream, &line, &[]);
    }
}

#[cfg(test)]
mod tests;
