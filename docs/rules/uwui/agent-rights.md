# Who lets an agent in

Concerns: `crates/uwui-agent/src/consent.rs`, `crates/uwui-agent-channel`, `crates/uwui/src/agents`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How an AI agent gets into a program that runs, what it may do there, and how the person takes it back. It comes through a tool, its
*client*, such as an MCP server. The *host* runs the interface: `uwui-desktop`, or the engine's.

## The door

- **What consent stops:** another user of the machine, or an agent that comes through the channel, driving a program without the
  person's yes. It does not stop code that runs as the person. No other machine enters.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **Closed until the person opens it:** as the program starts, by `UWUI_AGENTS=listen`, or while it runs, by a command of the program.
  Closed again, it asks no one; the agents attached stay. A program removes `UWUI_AGENTS` from the environment of those that it starts.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md))
- **A tool that starts a program** gives it a secret, the *token*, in its environment, never in a file. The program listens to that
  tool, and to no one else.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **Each application chooses to serve agents,** in its shipped build too: `uwui-desktop`'s feature `agents`, off by default.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **One transport for both ways in:** Unix sockets, or Windows' named pipes, in
  [a place of the user's own](../../../crates/uwui-agent-channel/README.md#role). The system names the process at the other end; another
  user's is refused unheard. The core judges the others (`Door`), the same whatever carries them.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md))

## The prompt

- **An agent without a secret waits while the person is asked,** about one at a time; one that leaves takes its prompt away. A run
  without a window asks no one, and refuses it.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **It opens on the window used last,** and the host asks the system for the person's attention. It gives the names that the agent and
  its client chose, which no screen reader announces, and the executable as the system names it.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md),
  [ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))
- ***Refuse*, *Allow this time*, *Always allow this agent*,** in this order on screen and to Tab, which then reaches *Look*, chosen
  beforehand, and *Act*: a key pressed by habit refuses, and lets no agent act. A refusal holds for the run, without asking again.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **Nothing answers it by accident.** No button has the focus at first. All are greyed, and do nothing, in the half second after the
  prompt shows or its window takes the focus.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md))
- **While it shows,** `uwui-desktop` refuses every agent's acts, on every window; the engine's host,
  [what its page says](../engine/engine-channel.md).
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))

## The levels

- **Three, each holding those before it.** *Look*: every request that changes nothing. *Act*: what a person could do in the window.
  *Everything*, the starting tool's alone, never offered to the person: a run saved or loaded at any path, the window, and so the mark,
  minimized.
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))
- **Each request says the level it asks** (`Families::asks`), by a `match` without a wildcard: one added without a level does not
  compile. It is checked as the program takes the request, not as it comes, and the host looks again at those that it holds, so that
  what an agent asked before the person lowered it is refused too.
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))

## The mark

- **Every window names each agent attached,** with its level, *Detach* and *Forget this agent*. One refused for its level has *asked to
  act* beside its name until the person chooses its level again; no dialog opens.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **No agent is let in unmarked:** a grant lets one in only once the mark shows. In `uwui-desktop`, while no window shows it, those
  attached read, and act on nothing.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **What gives a right waits, what takes one away does not.** *Act* waits half a second each time the window takes the focus or the rows
  change. The others act at the very click that brings the window forward: they wait only as they first show, and where a change of the
  rows moved them.
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **What the person takes away lasts; what they give lasts for the session:**

  | In the mark | In this run | In later runs |
  |---|---|---|
  | *Look* | every session of that agent and client, now and later, whatever lets them in | their grants let them look |
  | *Act* | this session; later ones too, unless another of that agent's looks alone then | the grant as it was |
  | *Detach* | no secret given before lets that agent in: a program that listens asks, another refuses and says why | the grant as it was |
  | *Forget this agent* | as *Detach* | no grant: asked again |

  Agents are told apart by the names that they and their clients give, versions aside.
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))

## Grants and passes

- **A *grant* is what *Always* gives:** a secret that lets the agent in again at the level chosen, bound to its name, its client's and
  the executable that the system named; where none is named, *Always* is not offered. It does not expire.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **The tool keeps it whole, the program its hash,** each in [a document](documents.md) with a version, written whole or not at all. A
  level that a later version wrote lets the agent look, and is written back unless the person lowers that agent.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **A *pass* is drawn from the token** for one agent and its client, by their names, at one level, without giving the token away. The
  one *for the person* is a tool's that drives the program in their stead, as an editor its game: the mark leaves it out.
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **A tool never connects again by itself** to a program that it attached to.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))

## Writing a host

- **The prompt and the mark are *person's roots*** (`RootSettings::person`), above all of the program's. No agent lists them, waits on
  them, reads their style, captures them or acts on them, by an element or through the focus.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **The host draws `Ui::person_frame` last,** over the image of `Ui::frame`, once the agents' captures have read it.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))
- **The person's answers go to the host** (`Ui::take_person_actions`), never to the program. uwui's `Person` reads them for every
  host, which hands its decisions to the channel: neither crate depends on the other.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))
- **A program's style rules give them their fonts and nothing else,** so that none hides the question. The look gives their colors, by
  tokens of their own; a theme that lacks one leaves them all to fallbacks legible together.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))

## Not built yet

- **The mark folded into one button,** [asked of uwui](../../uwui-needs.md#what-the-editors-look-asks): it names one agent and what it does, or
  says how many there are. A press opens the rows; *Act* then waits half a second too, the others do not. A program may reserve its
  place; where that does not show it whole, uwui draws it over the content. The look then gives it and the prompt their sizes, radii
  and spaces too.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))
- **The application reads who asks, and may refuse one,** never allow it. No milestone holds this.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))

## See also

- [What an agent's act may do beside a person](../../adr/README.md#topics-without-a-page), [what agents see](agent-interface.md), [their protocol](agent-protocol.md)
- [An agent in the game that the editor plays](../engine/editor-play.md)
