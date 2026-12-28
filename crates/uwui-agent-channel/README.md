# uwui-agent-channel

uwui's channel for agents: the link between a running program and the tools that drive it, both
ends, carrying the session of uwui's core for agents (`uwui-agent`)
([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
The engine's development channel, `slime-channel`, is this crate with the engine's families.

It leaves with uwui at M6d.11, where it is renamed `uwui-agent-channel`
([ADR-0407](../../docs/adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)).

## Status

M6d.9a3b2: the transport, on Unix sockets and Windows' named pipes, generic over the families
that a host serves (`Families`); the person's consent: a door that asks, one hello at a time, the
person's grants kept hashed, the agents attached for the mark, a tool that attaches with a grant
or none. `slime-app` serves the engine's families through it, and `uwui-desktop`, with its feature
`agents`, uwui's own (`Uwui`). M6d.7d1: macOS. On Linux, macOS and Windows alone:
elsewhere, a program does not listen and a tool connects to none.

## Role

- **Where a program listens.** On Linux and macOS, a Unix socket named after the program and its process,
  `my-game-4242.sock`, the program's name cut to what the folder leaves of a socket's 107 bytes,
  103 on macOS, of mode 0600, in the folder `uwui-agents`, of mode 0700, which the channel makes
  and uses only while it is the user's alone. It lies in `$XDG_RUNTIME_DIR` on Linux, where a
  program without it does not listen; on macOS, in the folder that the system keeps for the user's
  caches, `/var/folders/…/C`, asked of the system, rather than in `$TMPDIR`, where macOS promises
  no file more than three days unread, a program's lock among them
  ([ADR-0338](../../docs/adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md));
  an application in Apple's sandbox gets a folder of its own there, where no tool finds it.
  Beside the socket, its lock, `my-game-4242.lock`, which the
  program holds while it listens and the system lets go as it ends, however it ends: a socket whose
  lock is free was left behind, and a tool that finds it removes both. A lock counts only while
  its path names the file locked, which both the program and the tool check after taking it. A process's listeners after its first
  are numbered, `my-game-4242.1`. On Windows, a named pipe,
  `\\.\pipe\uwui-agents-<the user's identifier>-my-game-4242`, open to the user alone by an explicit
  access list, refusing remote clients, claimed as its name's first instance: a name that
  another pipe holds, of this process's or anyone's, is passed for the next number, as with sockets.
  A pipe goes with its program. `Address` writes either.
- **Who may connect.** The system names the peer of each connection, its user and its process
  (`SO_PEERCRED` on Linux; `getpeereid` and `LOCAL_PEERPID` on macOS, the latter the process that last
  used the other end; on Windows, the pipe's peer's process, and its token's user). A
  connection of another user's process is closed before its hello, and logged; a tool refuses a
  program that runs as another user before it sends its hello, which holds the token. The process is
  logged with each agent welcomed.
- **The token.** A tool that starts a program draws a token of 128 bits (`Token`) and gives it in
  the program's environment alone (`TOKEN_ENV_VAR`), never on its command line nor in a file; the
  program says where it listens on its standard output (`ANNOUNCEMENT`), and welcomes a hello
  that gives the token. `launch` removes `AGENTS_ENV_VAR` from the program's environment, so that
  it listens to its tool alone. The token draws *passes*, each a hash of its purpose keyed by the
  token, from which neither the token nor another pass is found: `Token::for_the_person`, for a tool
  that drives the program in the person's stead, and `Token::for_agent`, which lets in, at a
  level, whoever gives the names of one agent and its client, their versions aside.
- **The levels.** Each session has a level, *look*, *act* or *everything* (`uwui_agent::Level`): the
  token gives the widest, a pass its own, the person's yes and a grant the one that the person
  chose, *look* or *act*; `Client::level` tells the tool the one that it starts at. `Families::asks`
  says the level that each request asks, and the listener refuses one past its session's as the
  program would take it, so that one queued before the level fell is refused too. The person lets an
  agent look alone, with every session of that agent and client for the rest of the run, whatever
  lets them in, and its grants let it look in later runs too; or lets one session act again, its
  grant as it was. `Listener::look_only` and `Listener::detach_agent` do the same by the agent's
  names, for the tool that drives the program for the person. A host looks at what it holds again,
  by `Listener::level`
  ([ADR-0343](../../docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
- **The person's consent.** A host listens without a token where the person turned it on
  (`AGENTS_ENV_VAR`, `UWUI_AGENTS=listen`, or a command of the program), its door asking
  (`uwui_agent::Door::asking`). A hello without the token or a grant waits, and keeps its place
  among the 16 that wait and the 8 served, while the program asks the person about the oldest
  (`Listener::asked`), one at a time: hellos that wait take places of those served, so that
  many of them refuse even the token's tool until the person answers. The person allows it this
  time or always, or refuses it, which refuses that agent and client for the rest of the run, its
  other hellos that wait included. A hello whose tool leaves takes its question away. *Always*
  draws a grant of 128 bits, which the welcome gives the tool and the program keeps hashed by BLAKE3
  with the executable that the system named (`Grants`): a later hello that gives it, from that
  executable and under the same names, is welcomed without a question. A new one takes the place of
  that agent's. The tool keeps the grant whole (`Keys`). Both are KDL
  documents, the program's at version 2, whose grants hold a level, one of version 1 letting its
  agent look, and the tool's at version 1, written whole, of mode 0600 on Unix; the host says where
  they lie.
- **The mark.** `Listener::attached` gives the agents attached that the mark names, all but the tool
  that drives the program for the person, let in by the pass for it. While the program shows no mark
  (`Listener::set_marked`), a grant lets no agent in: its hello waits for the person. The person
  detaches an agent, which no secret lets in again in that run but a grant given since, or detaches
  it and forgets its grants; a decision on an agent that has just left holds for its return. The
  mark says of each its level, and whether it asked to act while it
  may only look (`uwui_agent::Attached`). Every attach, answer and detach is
  logged.
- **The person's decisions.** The host shows the prompt and the mark, and gives the listener what
  the person decided there, as data of the core's (`Listener::decide`, `uwui_agent::Decision`): this
  crate knows no interface, and uwui's interface no carrier
  ([ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
- **The session.** JSON-RPC 2.0 a message a line, as `uwui-agent` writes it: the hello, then
  requests named by their method, `family/name`. `Families` says which families a host serves, at
  which versions, and how their messages read into the host's own types; a family of another
  version than the tool's is refused alone, and the rest served.
- **Requests in flight.** A connection may have several
  ([ADR-0250](../../docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)).
  The program takes them in their order, one of each connection in turn, and answers each when it
  is done, in any order. A request cancelled before it changed anything is answered `CANCELLED`
  and never done; those of a connection that closed are never done. `MAX_WAITS` bounds the
  requests that wait for a change that a program holds of one connection, so that its others pass.
  A host takes them in rounds, one of each connection, while its budget of time lasts (`in_rounds`),
  so that a busy tool holds none of its frames.
- **The bounds.** A connection has 5 seconds to send its hello, of at most 4 KiB; at most 16 wait
  for theirs, and 8 are welcomed at once. A request holds at most 1 MiB, and a connection has 16
  requests in flight. A connection whose answers hold 64 MiB unwritten is served no more until its
  writer wrote; past 256 MiB for all of them, only those that hold none are: a tool that stops
  reading stops being served. The listener keeps them until a second carrier
  ([ADR-0252](../../docs/adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md));
  `Listener::open`'s rustdoc holds the contract.
- **Events.** A connection subscribes to the events that the families declare, which the welcome
  lists ([ADR-0254](../../docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).
  Each subscription has a *cell* in its connection: the value that the program published last and
  the writer has not taken, which a newer one replaces, and the last value written. The writer
  starts a subscription as it takes the answer to `subscribe`, so that the first value follows the
  answer, and ends it as it takes the answer to `unsubscribe`, so that nothing follows. It writes a
  value only when it differs from the last written, and the cells that wait once between two
  answers: a tool that stops reading holds one value of each event, and an event waits behind the
  one message being written.
- **The threads.** A thread accepts the connections; each connection has a thread that reads and
  one that writes, which wait rather than compute. The program's own thread takes the requests
  (`Listener::round`) and answers them (`Incoming::answer`) without waiting on a connection, nor on
  a lock that a connection's thread holds while it does. A client has a thread that reads the
  answers and events, and is used from any thread.
- **The end.** A listener dropped waits for the answers left to be written, for a bounded time
  that every connection shares: a tool that asks a program to stop reads its answer, and one that
  reads nothing hardly holds up the end (`Listener::open`'s rustdoc).
- **Finding programs.** `find` lists the programs of the user's that listen, removing on Linux and
  macOS the sockets left behind.

## Entry points

- `Families`: a host's families, at their versions, and their messages read and written;
  `Uwui`, uwui's own, the interface's and the declared actions', which a program on uwui alone
  serves.
- `Listener::open(token, door, grants, program, wake)`: the program's end; `Listener::round` and
  `Listener::next` take the requests, `Incoming::answer` answers one, `Listener::publish` leaves
  an event for those subscribed; `Incoming::session` numbers the session that a request came on,
  from 1, which names its agent (`uwui::action::Origin::Agent`), and `Incoming::agent` gives the
  agent itself, the author of what the request changes; `Incoming::level` its level, and
  `Incoming::for_the_person` whether the person's own tool asks.
- `Listener::asked`, `Listener::attached`, `Listener::decide`, `Listener::set_asks`,
  `Listener::set_marked`: the person's consent.
- `in_rounds`, `within`, `busy`: a host's rounds of requests within its budget of time, a page's
  share of it, and the answer to a wait past what a connection may hold.
- `launch(&mut command, timeout)` starts a program with a new token and waits for it to say where
  it listens; `Client::connect(&address, &token, &agent, &client)` connects;
  `Client::attach(&address, grant, &agent, &client, notify)` attaches to a program that a tool did
  not start, as the person consents; `Client::request`
  asks, `Client::send` and `Pending::wait` ask without waiting at once, `Client::send_call` asks at
  the core's level.
- `find()`: the programs that listen.

The rustdoc holds the contracts: each item's behaviour, the limits, the errors.

## Dependencies

- `uwui-agent`: the session that the channel carries.
- `uwui-kdl`: the grants' documents, KDL as every document of uwui's.
- `blake3`: the hash of each grant that a program keeps, and the token's passes.
- `getrandom`: the token's random bits, and the number that binds a list's cursors to its
  program, which the standard library does not give.
- `rustix`, on Linux: the peer's user and process, and the program's own user, which the standard
  library does not give yet.
- `libc`, on macOS: the same, with the path of a process's executable and the user's folder; neither
  the standard library nor `rustix` gives them, but for the program's own user, which `rustix` does.
- `windows-sys`, on Windows: named pipes, their access list, their peer's process and its user.
- `thiserror`: `ChannelError`'s `Display` and `Error`.
- `tracing`: the connections accepted and refused.
- `serde`, for the tests alone: the tests' families.

Its Windows code calls Win32, and its macOS code the system, through `unsafe` blocks, each saying
why it is sound.

## Must not

- Depend on a crate of the engine's, or on uwui's crates but `uwui-agent` and `uwui-kdl`: a tool
  links it, and needs none of them (`scripts/check.sh` checks it).
- Listen anywhere but in a place of the user's own, or serve another user's process.
- Write a token into a log, a file, a message other than the hello, or a command line; keep a
  program's grant but hashed.
- Be linked by a program that did not ask for it: a host turns it on by a feature of its own, off by
  default, and a game's build for shipping leaves it out.
