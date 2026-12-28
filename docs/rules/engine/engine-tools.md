# `slime-mcp`: the engine's tools for agents

Concerns: `crates/slime-mcp`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

`slime-mcp` is the engine's MCP server, the program through which AI agents call the engine's tools. MCP, the Model Context
Protocol, is the open protocol by which agents of any maker call other programs. The server starts a game or an editor, or
attaches to one that runs, and drives it through the [development channel](engine-channel.md). It stands on uwui's library,
`uwui-mcp`, whose [rules for tools, lists, waits and errors](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/mcp.md) hold here too.

## The server

- **One server for every agent.** It has no integration of its own for any maker, and no feature asks more than MCP's basic
  tools. ([ADR-0099](../../adr/0099-ai-agents-drive-the-engine.md),
  [ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **A program apart:** an agent starts it and speaks to it on its standard input and output. It opens no port, and no game
  links it. ([ADR-0122](../../adr/0122-the-development-channel.md))
- **A tool goes with its family** of [requests](engine-families.md), and sends them through the library, typed
  (`uwui_mcp::request`). A tool that sends none, as `cook`, is one of the server's own.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A new action of a program needs no new tool:** `list_actions` and `run_action` reach every action that a program
  declares. ([ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **A family that the program serves at another version** is refused as it is sent, in the server's words: both versions, and
  which side to build again, the older one.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **The server runs what the agent gives it,** as the agent's own shell would: `start_game`'s command, `cook`, `run_tests`.
  The [levels](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md) that hold an agent in a program do not hold these: the agent's own client allows them
  or not. ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))

## The program that it drives

- **One at a time,** started, or attached to. ([ADR-0122](../../adr/0122-the-development-channel.md))
- **No tool holds the server's lock while it waits** for that program to start, to stop or to answer. Meanwhile, the other
  tools say at once that it starts or stops.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A start can be given up,** by its call's cancel, even as it answers, or by `stop_game`: the program that it started is
  killed.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **`stop_game` closes the program's standard input,** which ends it even while long requests hold every place in flight, and
  kills it if it does not end in time. The server's own end does the same.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A program that the server attached to is never ended:** `stop_game` detaches from it, and it runs on.
  ([M6d.9a3a2c2a](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a2c2a--attaching-to-the-engines-programs))
- **The server connects again by itself only to a program that it started,** never to one that it attached to: the agent asks
  to attach again.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))

## An editor and the game that it plays

- **One session drives both.** The editor's tools always reach the editor. The game's, those of the world and of the
  interface with them, reach the editor too, until `drive_played_game` points them at the game that it plays; they come back
  when it says so, or once that game no longer answers. Of two calls, the last wins.
  ([ADR-0165](../../adr/0165-editing-while-playing.md),
  [M6d.9a2b2](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a2b2--the-servers-game-off-its-lock))
- **`list_actions` and `run_action` reach the editor all along,** unless given `played`: an agent that drives the game can
  still stop it. ([ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **The agent never sees what lets the server into that game,** a pass
  [at the level that the agent has in the editor](editor-play.md). ([ADR-0165](../../adr/0165-editing-while-playing.md),
  [ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md))

## The log and the journal

- **A cursor of `read_logs` names the program whose log it reads.** Given for another program, the editor for its game, or a
  game started again, it is refused as a stale one is.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **The page that reaches the end gives `end`,** a cursor that `read_logs` and `editor_journal` take later, for what was
  written since.
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))
- **`editor_journal` can wait there** for the next entries, for a bounded time. When none comes, it gives the cursor back,
  and cancels its request in the editor.
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md))

## The user's files

- **An agent keeps off them:** it starts a game with a save of its own, an editor on a copy of a level with a journal of its
  own, and the server with a state directory of its own (`XDG_STATE_HOME`), since the editor keeps there the user's keys,
  layout, flying speeds and recent levels. ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md),
  [`AGENTS.md`](../../../AGENTS.md#traps))

## Not built yet

- **Tools that compare and find,** at [M7.3](../../plan/m7.3.md): two captures, where they
  differ and by how much; two runs' performance; the assets, by name, kind and metadata. Their answers serve without seeing
  an image.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **A game's own tools,** on the registry of operations that [Stage 7](../../plan/m7.12.md) gives games.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))

## See also

- [`crates/slime-mcp/README.md`](../../../crates/slime-mcp/README.md): each tool, and giving the server to an agent
- [Agents in the editor](editor-agents.md): what a person sees of them there
