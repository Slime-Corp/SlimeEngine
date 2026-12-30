# What an agent asks of a game, its world and the editor

Concerns: `crates/slime-channel`, `crates/slime-app/src/channel.rs`, `crates/slime-app/src/channel`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What a tool, for an agent, a test or the editor, can ask of a running program through the
[development channel](engine-channel.md). The requests come by *family*: `play` is the run, its time, keys, images, reports,
log and saves; `world`, its entities; `editing`, an editor's level. These three are the engine's, in `slime-channel`: the
documentation of `Request` and `Edit` says what each request does. Two more are uwui's: `interface`,
[what an agent sees of an interface](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-interface.md), and `actions`,
[the actions that a program declares](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/actions.md).

## Every request

- **One protocol, uwui's.** The engine adds its families to uwui's core for agents, and `slime-channel` carries uwui's beside
  them: no second channel. ([ADR-0218](../../adr/0218-one-core-for-agents-in-uwui.md),
  [ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md))
- **A tool needs no type of the game.** Entities go by their [persistent identities](identities.md), and values as text in
  the engine's notation, as in a scene file. The game reads them with its own types and the ranges of their fields.
  ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md))
- **A new request says which [level](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md) it asks,** in a `match` without a wildcard: forgotten, it does
  not compile. *Look* is for what changes nothing; *act*, for what a person could do in the program's window; *everything*,
  which only the tool that started the program has, for what the person lends to no agent: a run saved or loaded at any path,
  the window minimized, which would hide the mark that names the agent.
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **Each family is answered in a file of its own,** under `crates/slime-app/src/channel`, from the one `match` of
  `DevChannel::reply`, without a wildcard: a request forgotten does not compile. Refused: a registry of answers, which would tell it
  only once the program runs.
- **It is sorted too in `slime-app`,** by two functions of `channel/requests.rs`: `changes_an_editor`, for what waits while a person
  drags in an editor, and `asks_a_frame`, for what a run at rest shows only in a frame more.
  ([ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md),
  [M6d.9b2](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9b2--agents-run-the-declared-actions))

## The run: `play`

- **Steps are asked while game time is paused,** and answered once all have run. If game time runs again first, those left
  are dropped and the request fails. A cancel takes none back. ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))
- **A tool's key is the player's:** named by its place on the keyboard, `KeyW`, and read through
  [the game's table of keys](simulation.md), in a run without a window too.
  ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **A capture is the image that the player sees,** the dev overlay included, whole, or the part that a view or an element
  covers. It never shows [what asks the person about agents, or names them](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md). A run without a window
  has none. ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0126](../../adr/0126-views-apart-from-the-renderer.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))
- **The presentation gives what tools reach of a game's image:** its views, by name; their settings, which reflection
  describes and checks; the entity drawn at a pixel; its reports, made when a tool asks. A game that does not give one of
  them refuses it. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md),
  [ADR-0127](../../adr/0127-the-settings-of-a-view.md), [ADR-0128](../../adr/0128-asset-requests.md),
  [ADR-0130](../../adr/0130-picking.md))
- **A save and a load are the game's own,** as it saves for its player (`Simulation::save`, `Simulation::load`), with a file
  that the tool names. Without them, a game refuses both. ([ADR-0125](../../adr/0125-saves-per-scene.md))

## The world: `world`

- **A tool changes the world by commands,** the same as the editor's and the dev overlay's: a part of a component set, or
  commands given as text. ([ADR-0122](../../adr/0122-the-development-channel.md),
  [ADR-0134](../../adr/0134-the-editors-core.md))
- **Texts of commands are applied in their order,** each read as the world is when it comes, through the game's rules. The
  first that cannot be read, or that the game refuses, stops them: those before it stay applied, and the answer says which it
  was, why, and how many were left. ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **A prefab is placed through the library of scenes** that the game gives (`Simulation::scenes`). A game that gives none
  refuses it. ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **In an editor, each command is a step of its history,** which undoes. ([ADR-0134](../../adr/0134-the-editors-core.md),
  [ADR-0165](../../adr/0165-editing-while-playing.md))

## An editor: `editing`

- **What only an editor answers is a trait of its own,** `Editing`, which `slime_app::run_editor` runs. A game, which `run`
  runs, refuses it.
  ([ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md))
- **While a person drags,** what changes the level or the selection [waits until they let go](editor-core.md), in its order:
  an editor's requests, but also a value set, texts of commands and an action run. Reads are answered at once, and show the
  drag as it stands. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md),
  [ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))
- **An agent can show a change before it is made:** a step that it proposes changes nothing until
  [the person keeps it](editor-agents.md), and so asks the level *look*.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))

## Not built yet

- **More ways to play, at Stage 7** ([M7.15](../../plan/m7.15.md)): an agent sends the mouse, a gamepad and text,
  records images in sequence and sound, and reads a trace. Until then, it sends keys, and uses an interface by its elements.
  ([ADR-0349](../../adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md))
- **The same run played again:** a game played without a window, from a seed, then again exactly the same.
  [Recordings](simulation.md) bring it, at [M7.2b3](../../plan/m7.2b3.md).
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## See also

- [The channel](engine-channel.md): who reaches it, when it answers, what the log says
- [`slime-mcp`'s tools](engine-tools.md)
- [The agents' protocol](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-protocol.md): what a changed message does to a family's version
- [The editor's core](editor-core.md), [its journal](editor-journal.md)
