# 0333. M6d.9a3a2c2 cut in two; grants hashed by BLAKE3, kept in KDL; *Refuse* first; the person's actions the host's

- Status: Accepted; amends [0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)
  (M6d.9a3a2c2 in two parts; the prompt's order; how a grant is hashed and kept); superseded in
  part by [0343](0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)
  (whom the mark leaves out) and by
  [0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)
  (what a program's grant holds, and the prompt's order)
- Date: 2026-12-14

## Context

M6d.9a3a2c2, "Attaching, end to end"
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a2c2a--attaching-to-the-engines-programs)), is the fourth of
ADR-0321's five parts. Read in the repository at its start, on 2026-12-14:

- `uwui-desktop` serves no agent: no listener, no answer to the interface's family, no waits. The
  engine's host serves them through `slime-app`'s channel, some 2,300 lines with its tests.
- The listener keeps `Door::closed()`; nothing finds a program by itself, asks the person, keeps
  a grant, or marks an agent attached. `slime-mcp` reaches only a program that it started.
- The prompt and the mark of M6d.9a3a2c1 queue the person's presses as the program's own actions
  (`Ui::take_actions`), which the program takes, the prompt's answer among them.
- A grant is to be kept hashed ([ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md));
  `uwui-channel` has no hash of its own. `blake3` is already a dependency of the workspace, the
  cooker's, built `pure`, without assembly.
- Every document of uwui is KDL ([ADR-0241](0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)),
  versioned ([ADR-0286](0286-every-document-of-uwui-versioned-as-dock-layouts-are.md)).
- The prompt's buttons come to Tab in the order *Allow this time*, *Always allow this agent*,
  *Refuse*: a person who presses Tab then Enter by habit allows.
- The game that an editor plays is started with a token, and the editor connects to it as an
  agent and client of its own name (`slime-editor`).

The work is too large for one session that a review can close on the Steam Deck, where the
project works while the owner's desktop is out of service.

## Decision

The owner's decisions of 2026-12-14, and the choices made within them.

**M6d.9a3a2c2 is cut in two.**

- **M6d.9a3a2c2a — Attaching to the engine's programs:** listening turned on by
  `UWUI_AGENTS=listen` or the program's command, the door that asks, one prompt at a time, grants
  kept, the prompt and the mark in the engine's host, the person's sign of the half second, an
  agent's keys and captures refused while the prompt shows, the editor's operation, `slime-mcp`
  listing programs and attaching; the card's test in a headless Yuna, on the `interface` example.
- **M6d.9a3a2c2b — uwui's desktop host serves agents:** the interface's family and its waits,
  captures refused, the prompt and the mark in its look, the `application` example's button, a
  click injected on Windows' CI; the person's roots drawn in a pass of their own in both hosts,
  after the image that an agent captures.

**A grant is hashed by BLAKE3.** `uwui-channel` takes `blake3`, as the cooker does, built `pure`.
The program keeps the hash of each grant; the tool keeps the grant itself, which it must send.
Each compares in a time that does not depend on where two values differ.

**Grants are documents of uwui, in KDL,** `version 1` their first node, read by `uwui-kdl`, which
`uwui-channel` now takes: a crate of uwui's with no dependency, which a tool may link. The
program's grants, each its hash, the executable that the system named, the agent and its client;
the tool's, each the program as its socket or pipe names it, the agent and the grant. Each is
written whole or not at all, of mode 0600 on Unix. Where each lies is its host's to say: the
engine's programs and `slime-mcp` keep theirs in the user's state directory
(`slime_files::state_directory`).

**The prompt's buttons go *Refuse*, *Allow this time*, *Always allow this agent*,** in Tab's order
and on screen, so that a key pressed by habit refuses.

**The person's roots answer the host, never the program.** `Ui::take_actions` leaves out the
actions on a person's root, which `Ui::take_person_actions` gives the host: the program cannot
read the person's answer as its own, nor take it away.

**The half second shows.** The buttons of a person's root are disabled until it takes actions,
drawn so by every look and read so by screen readers; `Ui::next_frame_due` asks for the frame at
which they take them.

**The program's own driver is not marked.** The mark names every agent welcomed, by a token or the
person, but a session welcomed by the token whose agent and client give one name: a program that
drives the program it started for the person, as the editor its played game. It still names the
agent that `editing/played` let into that game, as long as that agent's client gives another name
than the agent, as an MCP server's does.

**No agent is let in unmarked.** The engine's host asks the person in a run with a window alone:
a run without one refuses every hello without its token. A grant lets its agent in only once the
presentation's interface shows the mark (`Listener::set_marked`); a hello that gives one before,
as before the first frame, waits for the person as any other, and the prompt shows once the
interface does.

**A grant is bound to an executable.** Where the system names none for an agent, the prompt does
not offer *Always allow this agent*.

**Listening is the person's to turn on or off.** The program's command stops or starts the door
asking; the agents attached stay until the person detaches them from the mark. The editor's
operation is refused to agents, by its name and through its interface.

## Alternatives considered

- **The milestone whole**: one review, but larger than one session can close and check.
- **SHA-256 (`sha2`)**: as good a hash, but a new direct dependency with its `digest` crates.
  **No hash**: simpler, but against ADR-0321: whoever reads the program's state could replay a
  grant.
- **JSON for grants**: `uwui-agent` reads it already, but ADR-0241 makes every document of uwui
  KDL.
- **The grants' place in `uwui-channel`**: one place for every host, but a fourth reader of the
  XDG directories beside `slime-files` and `uwui-desktop`'s.
- **The prompt in its old order**: faster to allow, and the habit allows.
- **The host taking every action before the program**: no API changed, but the program could still
  take the person's answer first when it reads its actions before the host.
- **No sign of the half second**: a click then does nothing, and the person does not know why.
- **The editor's Play marked as an agent**: a mark at every Play, which says nothing to the
  person. **Its connection told by its process**: the program's parent is a tool that drives for
  an agent too, as `slime-mcp`.

## Consequences

- `uwui-channel` depends on `blake3` and `uwui-kdl`; its rule of depending on no crate of uwui's but
  `uwui-agent` names `uwui-kdl` too.
- A program welcomed by the token may name itself agent and client of one name to go unmarked:
  only who holds the token can, which the tool that started the program gives. An MCP client that
  gives the name of its server, as `slime-mcp`, goes unmarked in a played game; it is code that
  runs as the person, which ADR-0321 does not guard against.
- The engine's programs keep their grants by their executable's name: two programs of one name
  share them.
- `Ui::take_person_actions` is public, for the host; a program that shares its `Ui` could take the
  person's answers first. Keeping them from it is a convention of the host's until uwui's first
  stage gives the host an interface of its own.
- A capture of the engine's whole window shows the mark until M6d.9a3a2c2b
  ([`debt.md`](../debt.md)); while the prompt shows, the host refuses it.
- `uwui-channel`'s file written whole is a third beside `slime-files`' and `uwui-desktop`'s, and
  its reader of `version` a second beside `uwui`'s, until uwui's first stage
  ([`debt.md`](../debt.md)).

## Validation and reconsideration

Read: `uwui-channel`, `uwui::agents::consent`, `uwui::tree::person`, `slime-app`'s channel,
`slime-mcp`, the editor's Play. A tool that must hide from the mark with a reason of its own, or a
host that cannot draw its roots apart, would reopen the mark's rule.
