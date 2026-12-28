# 0343. M6d.9a3b cut in three; an agent looks or acts, the rest is the starting tool's; passes drawn from its token

- Status: Accepted; supersedes in part
  [0165](0165-editing-while-playing.md) (what lets an agent into the game that an editor plays),
  [0209](0209-platforms-the-editor-and-agents.md) (what an agent's rights are),
  [0333](0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)
  (whom the mark leaves out) and
  [0340](0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)
  (how the log tells the tool that drives for the person); superseded in part by
  [0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)
  (what the person decides of a level, and whom a pass lets in) and
  [0386](0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)
  (a command by its name)
- Date: 2026-12-24

## Context

An agent that a program let in could ask anything of it. ADR-0209 promised rights for each agent,
"reading only, a folder, never the network", and M6d.9a3b planned them family by family.

- `interface/act` presses whatever the window offers: in the editor, its menus save, open and
  delete. A right refused on the family `editing` and left on `interface` keeps an agent from
  nothing.
- A command given by its name is any text, which nothing checks before
  [M6d.9b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9b--actions-declared-once). `play/save` and `play/load` take any path
  of the machine. `play/minimize` hides the mark that names the agent.
- `editing/played` gave an agent the played game's token whole: let into the editor by the person,
  it entered the game as the tool that started it.
- The tool that drives a program for the person, as the editor its played game, was told by an
  agent and a client of one name, which any program can give itself.

The field, read on the same day in current sources (survey kept outside the repository): people
accept [93 %](https://www.anthropic.com/research/claude-code-auto-mode) to
[97 %](https://claude.com/resources/articles/auto-mode-default-in-claude-code) of the approvals that
an agent asks, by its maker's figures, and 13.6 % of 1,053 testers caught a dangerous command slipped
among them. A question asked at each act protects little; few choices, clear and taken back at any
time, serve better.

## Decision

**Three levels, each holding those before it** (`uwui_agent::Level`), the owner's choice:

| Level | What it allows | Who has it |
|---|---|---|
| *Look* | Every request that changes nothing; from M6d.9a3b3, proposing a change | An agent, as the person chooses |
| *Act* | What a person could do in the program's window: its interface, its world, its time, its keys | An agent, as the person chooses |
| *Everything* | What the person lends to no agent: a command by any name and a run saved or loaded at any path, which no window offers, and the window minimized, which hides the mark | The tool that started the program, by its token; never offered to the person |

**Each request says the level it asks** (`Families::asks`), by a `match` without a wildcard: a
request added without a level does not compile. A test tries each request of the engine's families
at each level, through a listener.

**The listener checks it as the program takes the request**, not as it comes: a request queued
before the person lowered the agent is refused too. The refusal has a code of its own,
`Fault::NOT_ALLOWED`, and says both levels. The log says it once for each session. A request
that the program already holds is the host's to look at again (`Listener::level`): `slime-app` refuses the
edits that wait, drops the steps not run and lets the keys go.

**The person changes an agent's level at any time** (`Decision::LookOnly`, `Decision::LetAct`).
Lowering holds for every session of that agent and client, now and for the rest of the run,
whatever lets them in, the token included. Raising is for one session, which then acts even if a
pass let it in to look; those that come later act once none of the agent's sessions looks alone as
the person raises one. The door keeps it by the names that the agent gives, as it keeps a refusal.

**The token draws passes** (`Token::for_agent`, `Token::for_the_person`), each a hash of a purpose
keyed by the token, with BLAKE3: who holds a pass finds neither the token nor another pass. The
token itself lets an agent in at *Everything*.

- The pass *for the person* tells the tool that drives a program in the person's stead. It alone goes
  unnamed by the mark, keeps its level, and is logged at `DEBUG` (`Incoming::for_the_person`).
- The pass for an agent at a level is what `editing/played` answers: the agent has in the played
  game the level that it has in the editor.

**M6d.9a3b is cut in three**, the owner's choice, each part of use alone:

1. M6d.9a3b1, the levels, checked everywhere. Nothing changes on screen: an agent that the person
   lets in acts.
2. M6d.9a3b2, the person's choice: the prompt offers *Look*, chosen beforehand, or *Act*; the mark
   shows each agent's level and changes it; *Always* keeps it with the grant.
3. M6d.9a3b3, previews in the editor: an agent that looks proposes a change, seen in the scene, and
   the person applies it or not.

## Alternatives considered

- **Rights by family**, as planned: `interface/act` goes around them, and a person would fill a
  table of names that mean nothing to them.
- **One level more, to propose**: a third choice in the prompt, for what never changes anything
  before the person says yes. Looking holds it.
- **A folder as a right** (ADR-0209): the program does not hold the agent's files; its other tools
  reach them without it. Taken up again if a program gives files to agents.
- **A question at each act past the level**: accepted without being read, as the survey found.
- **The level checked by the MCP server**: any other client would go around it.
- **Commands by name at *Act***: the person cannot tell what a name runs, until M6d.9b declares each
  with its permission.
- **A second token for the person's tool**, given in the environment too: two secrets to carry and
  to keep, where one derives the other.

## Consequences

- An agent attached to a program loses commands by name, `save_game`, `load_game` and
  `minimize_game`. One that starts the program itself keeps them, but an application on uwui alone,
  which listens to no tool that started it, takes no command by its name from any agent.
- `Families` asks one more function of each host. A family's version does not change: a request
  refused is an answer that tools read already.
- The mark now names an MCP client that calls itself as its server does.
- The level binds the program, not the machine: `slime-mcp`'s own tools, `start_game`, `cook` and
  `run_tests`, stay the agent's client's to allow.
- *Look* reads everything: the paths of the code's files that `interface/style` gives, which
  [ADR-0259](0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md)
  expected a right to withhold, and the names of the level's files.
- A pass names neither an agent nor a session, and holds as long as the played game runs. An agent
  that asked for one keeps its level there though the person lowers it in the editor meanwhile, and
  a lowering in the game holds by the agent's names, which it may change. `slime-mcp` hides the pass
  and asks the editor for it each time; another client may keep it. M6d.9a3b2 ends both
  ([`debt.md`](../debt.md)).
- The holder of the token passes a lowering by another name too, as it can a refusal: it is code
  that the person runs, which ADR-0321 does not guard against.
- An agent's keys come up and its steps not run are dropped as its session ends, by itself too.
- Until M6d.9a3b2, a person changes no level: no interface gives those decisions.

## Validation and reconsideration

- Measured by tests: each request of the engine's families at each level; each action of the
  interface's; an agent lowered while its requests wait; its return by the token; an attached agent
  refused a command by its name, a save and a minimize, in a headless Yuna.
- Assumed: that two choices are enough for the person. A program whose agents must reach a part of
  it alone would reopen rights by family, beside the levels.
