# The channel to a running game or editor

Concerns: `crates/slime-channel`, `crates/slime-app/src/channel.rs`, `crates/slime-app/src/channel`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Through the *development channel*, a game or an editor that runs is driven by another program: the editor that plays the
game, a test, or [the MCP server](engine-tools.md) through which an AI agent works. This page says who reaches it, when it
answers and what the log tells of it. `slime-app` answers, in the messages of `slime-channel`, over uwui's channel for
agents, `uwui-agent-channel`.

## What it is for

- **What a person does, an agent does.** Every operation of the editor and of a running game that a person can perform is a
  command that an agent can call: the same command, never a path of its own. An agent is refused those that
  [their declaration keeps for the person](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/actions.md). ([ADR-0099](../../adr/0099-ai-agents-drive-the-engine.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **Each stage opens its systems to agents** as it builds them. ([ADR-0099](../../adr/0099-ai-agents-drive-the-engine.md))

## Who reaches it

- **No one, by default.** A program listens in the two cases below.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **The tool that started it,** by a secret *token* that it draws and gives in the program's environment alone, never on a
  command line, in a file or in a log: `slime_channel::launch` does it. The program then listens to that tool alone, and to
  the agents that it lets in, each by a *pass*, a key drawn from the token, as [the editor does in its game](editor-play.md).
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))
- **An agent that the person allows,** once they turned listening on: as the program starts, by `UWUI_AGENTS=listen`, or
  while it runs, by its own command, as the editor's *Listen for agents*, which no agent may run. They then
  [answer for each agent](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md).
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md))
- **A run without a window asks no one,** and refuses whoever does not hold its token.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md))
- **No other machine reaches it, nor another user of this one.** It does not guard against code that runs as the user, which
  has the user's rights already. ([ADR-0099](../../adr/0099-ai-agents-drive-the-engine.md),
  [ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **A program started with a token ends when its standard input closes,** so that a tool that crashes leaves no game behind.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **No shipped game holds it,** nor uwui's answers to agents. Both come with `slime-app`'s feature `development`, which a
  game has by default and leaves out to ship (`--no-default-features`); that build names the game alone, since one of the
  whole workspace turns the feature on for every crate. `scripts/check.sh` checks it on *Hunna Wood*, and first that it finds
  in the default build all that it looks for. ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md))

## What an agent is kept from

- **While the person is asked about an agent,** by [the prompt](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md) in the window, no agent presses a
  key, takes a capture, minimizes the window, lets a paused world go on, loads another, nor changes the world or an
  editor's level: the person would click on what moves, or read a consent beside what is no longer there. An editor still changes the game
  that it plays, for the person.
  ([ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **An agent that may no longer act lets go,** lowered to looking, detached or gone: its edits that wait are refused, its
  steps not run are dropped, its keys come up. The [pause or the speed that it set stays](editor-agents.md).
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))

## When it answers

- **After the frame's steps and the game's own commands.** What a tool reads is the world after them; what it changes shows
  in that frame's image. The keys that it sends and the steps that it asks for come with the next frame's input.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **Within a budget of time,** so that a busy agent does not drop the frames of a person who plays. A frame takes one request
  of each connection in turn, one round at least, until the budget has passed; the rest wait for the next frame, which the
  run asks for. No command of the game waits for them.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **A request that waits for a change runs no frame** and wakes nothing: it is asked again in the frames that something else
  runs.
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md),
  [ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))
- **A presentation frames its interface (`Ui::frame`) in `extract` or in `render`,** nowhere else. The waits on the interface
  are checked after each of the two; framed elsewhere, they would be held until their tools give up.
  ([ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))
- **A connection holds `MAX_WAITS` of them at most,** whatever they wait for, those cancelled left out, so that its other
  requests pass. One more is answered `BUSY`, but only if it would have to wait.
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md),
  [ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))
- **As the run ends,** each request that it still holds is answered that the game has stopped.
  ([ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))
- **One event, `play/time`,** tells the tools that subscribed how game time stands: paused, held, its speed. It is published
  at the end of a frame, after the presentation, if it changed or a tool just subscribed. No frame runs for it.
  ([ADR-0254](../../adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md))

## What the log says

- **What an agent changed,** once done: one line for each request that changed the world, an editor's level or an interface,
  with the agent, its client and its session.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **What it reached, never what it gave:** no value and no text, since every agent reads the log.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md))
- **Not what was refused,** but the commands applied before the refusal are told, and so is, once for each session, an agent
  that asked more than [its level](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md).
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md),
  [ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))
- **The tool that drives the program for the person,** as an editor its game, at the level `DEBUG` alone: its changes are the
  person's, and would fill the editor's console. Its pass tells it from an agent, never the names that it gives.
  ([ADR-0340](../../adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md),
  [ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))
- **Never what a person types:** no key's text, nor an input method's, whatever the field. The engine cannot know which one
  holds a secret.
  ([ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md))
- **What a connection sent is escaped,** so that it makes no line of its own.
  ([ADR-0122](../../adr/0122-the-development-channel.md))

## Not built yet

- **A paired machine on the local network.** In development builds only, the channel and the MCP server will open to a
  machine that the user pairs explicitly, by a code, encrypted and authenticated, so that a Steam Deck is measured and driven
  from the user's computer. It will bring a transport of its own, and extend to it
  [what the engine promises of what it reads](files-read.md). No milestone holds it yet.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))

## See also

- [What an agent asks of a game, its world and the editor](engine-families.md), and [`slime-mcp`'s tools](engine-tools.md)
- [Who lets an agent in](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md): the prompt, the mark, the levels, the grants
- [The agents' protocol](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-protocol.md): messages, versions, order, cancelling, pages
