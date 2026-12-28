# 0321. M6d.9a3a2 cut in five; agents attach through sockets and pipes, asked each time or granted, marked and named; the windowed checks in Yuna

- Status: Accepted; supersedes in part [0013](0013-windowed-smoke-test-in-weston.md),
  [0024](0024-windowed-lifecycle-check-in-weston.md),
  [0123](0123-the-linux-checks-in-two-jobs.md), [0185](0185-rest-checked-in-ci.md) and
  [0187](0187-a-hidden-window-at-rest.md) (the compositor that the windowed checks run in),
  [0122](0122-the-development-channel.md) (the channel's transport: where a program listens, how a
  tool reaches it) and [0214](0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md) (what
  leaves under MIT OR Apache-2.0); superseded in part by
  [0337](0337-yuna-in-westons-place.md) (the series and the measures left as they were) and by
  [0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)
  (what the prompt and the mark offer, and what a detach does)
- Date: 2026-12-12

## Context

M6d.9a3a2, "Attaching, and the person's consent"
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a2a--the-windowed-checks-in-yuna)), was cut out of M6d.9a3a by
[ADR-0319](0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md);
its questions were put to the owner at its start.
[ADR-0246](0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md) left them
open: listening only when the person allows it, consent kept by a credential rather than a name, a
sign while an agent is attached, a prompt that an agent cannot answer, a program without a window,
the author of each change. [ADR-0269](0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)
left where the tool's carrier lives.

The facts, read in the repository on 2026-12-12 (the folders under `.delegation/` are local):

- A tool reaches a program only by starting it: a token in `SLIME_DEV_TOKEN`, the program on
  127.0.0.1 at a port that it writes on its standard output, ending as its standard input closes.
  The token admits whoever gives it. The hello's agent and client, which nothing proves, are
  logged and dropped. Nothing finds a program already running, nothing asks the person
  (`.delegation/m6d9a3a-attach-1/`, `.delegation/m6d9a3a2-ground-1/`).
- `editing/played` gives any tool attached to the editor the played game's address and token.
- A program on uwui alone listens to no one, and `uwui-desktop` may depend on no engine crate,
  `slime-channel` included. `uwui-agent` holds the session without input or output; the
  listener's transport, its bounds and its threads are `slime-channel`'s, under the engine's
  licence, about 1,200 lines of which some 70 are tied to the engine's messages.
- No root of uwui is out of an agent's reach. An agent's `Accept`, `Cancel` and commands reach the
  element that holds the focus (`crates/uwui/src/agents.rs`): a focused *Allow* would be pressed
  by any agent attached. uwui's actions carry no origin; ADR-0293 gives the program "who ran it"
  at M6d.9b.
- The editor's steps and journal hold no author nor time, though
  [ADR-0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)
  describes them so; its journal is at version 1, recovered at start by keeping its text.
- Headless Weston takes no input: no test can click there as a person.
  [Yuna](https://github.com/Slime-Corp/Yuna), the owner's compositor, runs headless with a seat
  that takes the virtual-keyboard and virtual-pointer protocols, and runs this project's examples
  every week.

The field, read on 2026-12-12 (`.delegation/m6d9a3a-field-research-1/`):

- Chrome 144 leaves remote debugging off until the person turns it on in the running browser,
  asks the person at each session that a tool opens, and shows a banner while it is controlled.
  WebDriver advises an explicit action to enable it, loopback, and a session visibly marked.
- MCP `2026-07-28`: a client's name is self-reported, never a basis for security; the host asks
  the person before tools act.
- macOS keeps a permission per application in its settings; Windows' UI Automation asks nothing.
- Jupyter and Chrome tell tools where a program listens through a file; VS Code reaches its
  processes through Unix sockets and named pipes.

A challenge of the first design
(`.delegation/m6d9a3a2-challenge-1/`) found the prompt pressed through the focus, three ways in
without consent (a token in a door file, the played game's token, a tool that reconnects by
itself), consent placed in a transport where it would serve the desktop alone, and the licence
question hidden.

## Decision

The owner's decisions of 2026-12-12.

**What consent protects.** It keeps another user of the machine, and an agent that comes through
the channel, from driving a program without the person's yes. It does not stop code running as the
person: that code reaches the prompt through the system's accessibility (UI Automation, AT-SPI) as
it reaches any window. [ADR-0099](0099-ai-agents-drive-the-engine.md)'s rule stays: the user's own
machine only.

**A program listens when the person turns it on.** It is closed by default. The person opens it at
start, by `UWUI_AGENTS=listen`, which both hosts read in a build that serves agents and which a
program removes from the environment of the programs that it starts; or while it runs, by a
command of the program that the host's API offers: an operation of the editor, a button of the
example. A program started by a tool with a token listens to that tool as today, and to no one else.

**Through Unix sockets and Windows' named pipes.** The channel's one transport, for a program
started by a tool and for one attached alike; its TCP goes.

- On Linux and macOS, a socket for each program, named after the program and its process, in a
  folder of the user's own (mode 0700, the socket 0600): under `XDG_RUNTIME_DIR` on Linux, which a
  program without it does not listen in; on macOS, in a folder of the user's whose path a socket's
  limit of 104 bytes allows, chosen by M6d.9a3a2b. A lock that
  the system lets go as the program ends, however it ends, tells a socket left behind, which a tool
  removes. The peer's user and process come from the system (`SO_PEERCRED`, `getpeereid`); a peer
  of another user is refused before its hello.
- On Windows, a named pipe for each program, open to the user alone by an explicit access list,
  refusing remote clients, claimed as its name's first instance; the peer's process from
  `GetNamedPipeClientProcessId`. A pipe goes with its program.
- A tool lists the programs that listen, checks the folder's owner and mode, and connects. The
  token, where a tool started the program, stays in its environment, never in a file.

**Consent, asked at each session, or granted.** A hello without a token or a grant waits while the
program asks the person, naming the agent and its client as they name themselves and the
executable that the system names. The person answers *Allow this time*, *Always allow this agent*
or *Refuse*. *Always* gives the tool a credential of 128 bits, which the tool keeps in its state
folder and the program keeps hashed in its own, with the program's name and the executable that
the system named: a later hello that gives it, from that executable, is welcomed without a prompt.
A grant does not expire; the person forgets it from the mark. A refusal refuses that agent and
client for the rest of the run without asking again. One prompt at a time; a hello that comes
meanwhile waits behind it within the listener's bounds, and one that leaves takes its prompt away.
A tool never reconnects by itself to a program that it attached to.

**The ask is the core's.** Asking the person is an outcome of the session in `uwui-agent`, beside
welcomed and refused, so that a hello is judged the same whoever dialled: the desktop's sockets
today, `uwui dev`'s connection out ([ADR-0224](0224-a-files-change-reaches-the-application-through-the-development-tool.md)),
the web and Android later.

**The prompt is the person's alone.** It is a root of uwui that the host draws above the
application's roots, modal on its target. No agent lists it, waits on it, reads its style or
captures it, nor acts on it, by an element or through the focus: each action of uwui carries its
origin, the person or an agent, ahead of the rest of ADR-0293's "who ran it". While it shows, the
host takes no input that an agent sends, keys and pointer included. No button holds the focus at
first, and none acts in its first half second, so that a key pressed before it showed answers
nothing. The host asks the system for the person's attention. The application reads the asks, and
may refuse one, never allow it. A program without a window asks no one and refuses every hello
without a token.

**A mark while an agent is attached.** The host draws it in the window, the person's alone and out
of agents' captures, naming each agent attached, numbered where two give one name, with *Detach*
and *Forget this agent*. It shows an agent that a token let in too, and in the game that an editor
plays, the agent that `editing/played` let in. Still under reduced motion. Every attach and detach
is logged.

**The agent named in what it changes.** One `Author` in `uwui-agent`: the person, or an agent with
its name and client as given, the executable that the system named and its session's number. The
channel gives it with each request. Each step of the editor, undo and redo included, keeps its
author and time in its history and its journal, version 2; a journal of version 1 is read with its
authors unknown, and recovery writes the version line again. The history panel shows the author.
The engine logs each change that an agent makes to a world and each act on an interface, with its
agent.

**One transport, in a crate of uwui's.** A new crate, `uwui-channel` until M6d.10a names uwui's
crates, under MIT OR Apache-2.0, holds both ends: the program's listener, generic over the families
that its host serves, its bounds, its sockets and pipes, the folder and its grants; and the tool's
finding and client. `slime-channel` keeps the engine's messages and stands on it; `uwui-desktop`
serves agents through it behind its feature `agents`, answering the interface's family and keeping
its waits. The owner relicenses the channel's transport, moved from `slime-channel`, under MIT OR
Apache-2.0: the one exception to [ADR-0214](0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)'s
rule, which otherwise stands whole: nothing new of the engine leaves under MIT OR Apache-2.0.

**The windowed checks run in Yuna.** Every check that `scripts/check.sh` runs in a headless Weston
runs in a headless Yuna, pinned in `flake.nix`, its seat giving a person's keys and pointer where a
test needs them. The series of compositors ([`compositors.md`](../compositors.md)) stays as it is:
it checks the programs on each compositor, which is another purpose.

**M6d.9a3a2 is cut in five,** each part in a session of its own, in this order:

- **M6d.9a3a2a — The windowed checks in Yuna.**
- **M6d.9a3a2b — The channel's transport in uwui,** on sockets and pipes, nothing else changed.
- **M6d.9a3a2c1 — Consent in the core:** the ask, the person's root, the origin of actions, the
  prompt and the mark, tested without a window.
- **M6d.9a3a2c2 — Attaching, end to end:** listening turned on, programs found, grants kept,
  `uwui-desktop` serving agents, `slime-mcp` attaching; the card's test.
- **M6d.9a3a2d — The author kept.**

## Alternatives considered

- **Consent at each session alone**, as Chrome: nothing kept, but a prompt at each run of a
  program that a person starts again and again. **A credential for the run**: spares a prompt after
  a lost connection only.
- **The prompt answered through the example's own input**, which a test holds: the card's test
  kept in Weston, but it proves a door that bypasses the person. **Consent given at start** by a
  credential in the environment: realistic for scripts, but the prompt never tested. **Sway** for
  the test: the owner's rules name Yuna for headless runs.
- **Listening on by default** in a build that serves agents: nothing to do, but a door at every run,
  and an application shipped with the feature on by mistake listening on its users' machines.
  **At start alone**: a restart to open it.
- **A door file and TCP on loopback**: one transport on every platform, but no system-proven peer,
  a port that a web page can reach, and a secret in a file. **An address copied by the person**:
  no discovery.
- **The title as the sign**: the application's, and niri draws none. **An API without a default
  mark**: an application that forgets shows nothing.
- **Authors in memory and the log, the journal at M6d.9b**: less now, but a journal recovered after
  a crash would lose who did what, and the card unmet.
- **The transport written anew for uwui**: nothing relicensed, but proven bounds written again.
  **Two transports, one under each licence**: named pipes written twice.
- **The milestone whole, or cut in three**: too large to review, or a red CI hard to place.

## Consequences

- `scripts/check.sh`, CI and `flake.nix` start Yuna where they started Weston; the documents that
  name Weston for these checks change with them. Yuna is a tool of the development shell
  ([`dependencies.md`](../dependencies.md)).
- `slime-channel` loses its transport and its TCP; `uwui-channel` is uwui's, on `uwui-agent`,
  `getrandom` and `windows-sys`, absent from a build for shipping as `slime-channel` is; its
  Windows code is `unsafe`, each block saying why it is sound.
- uwui's actions gain their origin; the interface's family refuses an agent's act on the person's
  root, a new version of it with its kept copy if its messages change.
- The editor's journal is version 2; an editor before it refuses one, naming both versions
  ([ADR-0297](0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
- Grants are a file of the program's state, versioned, written atomically.
- `slime-mcp` gains tools that list and attach, and reconnects by itself only to a program that it
  started.
- `uwui-desktop` answers `interface/capture` with a refusal until it reads its images back
  ([`debt.md`](../debt.md)).
- A machine paired on the local network ([ADR-0209](0209-platforms-the-editor-and-agents.md))
  brings a transport of its own when it comes: sockets and pipes reach the machine itself alone.
- Which builds serve declared actions to a shipped program's user's agents stays with M6d.9b
  (ADR-0293).

## Validation and reconsideration

Read: the channel's code, uwui's agents, the editor's history and journal, `uwui-desktop`, the
ADRs named; the field's documents below. A platform whose peer cannot be named, prompts that
people dismiss without reading, or grants that leak between programs would call for this to be
reopened: grants bound to a signature, as macOS does, or the ask moved to the system's own dialog.

## Sources

Read on 2026-12-12.

- Chrome: [remote debugging's port](https://developer.chrome.com/blog/remote-debugging-port),
  [DevTools MCP and the browser's session](https://developer.chrome.com/blog/chrome-devtools-mcp-debug-your-browser-session).
- Firefox: [the remote agent's security](https://firefox-source-docs.mozilla.org/remote/Security.html).
- W3C: [WebDriver 2](https://www.w3.org/TR/webdriver2/).
- MCP `2026-07-28`: [the specification](https://modelcontextprotocol.io/specification/2026-07-28.md),
  [security's best practices](https://modelcontextprotocol.io/specification/2026-07-28/basic/security_best_practices.md),
  [tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools.md).
- Apple: [accessibility's permission](https://support.apple.com/guide/mac-help/allow-accessibility-apps-to-access-your-mac-mh43185/mac).
- Freedesktop: [the ScreenCast portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html).
