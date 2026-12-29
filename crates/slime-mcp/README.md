# slime-mcp

The engine's MCP server: through it, an AI agent drives a game built with the engine as a person
would, without a person (`docs/adr/0099-ai-agents-drive-the-engine.md`,
`docs/adr/0122-the-development-channel.md`). The Model Context Protocol (MCP) is the open protocol
through which coding agents, Claude Code and Codex among them, call the tools of other programs.

## Status

One game at a time, driven through its development channel (`slime-channel`): started, paused,
stepped, its speed set, its world read and changed, its keys put down and let go, its image
captured, the settings of its views changed, its reports read, the entity at a pixel picked, its
interface read and used, its log and its frames' times read, its run saved and loaded, stopped. An
editor too, started as a game is, its level edited through steps of commands, undone and redone,
its history and journal read, its selection set and its level written back
(`docs/adr/0135-the-editors-program.md`), and the game that its Play runs driven with the game's
tools beside it (`docs/adr/0165-editing-while-playing.md`). Assets cooked and tests run. No mouse
in scripted input yet: an interface is used through its elements' actions.

## Role

- Speaks MCP on its standard input and output, as agents start their servers: it opens no port of
  its own.
- Starts the game that an agent names, with a new token in its environment, and connects to the
  development channel that the game opens, naming to the game the agent, as its MCP client names
  itself, and the server, which the game logs; the game's standard error, its log, goes to a file of
  the system's temporary directory, which `start_game` names, which the user alone reads,
  and which goes once the game is stopped. A game still running when the agent goes is stopped. An agent's calls go side by side,
  each a request in flight on the one connection (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
  Once the connection to a program that it started is lost, the server opens a new one; once the
  one to the game that an editor plays is, it drops it, and the game's tools drive the editor
  again.
- Lists the programs of the user's that listen for agents, which their person turned on, and
  attaches to one as the person consents
  (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`):
  the program asks its person, and the server keeps the grant that *Always allow this agent* gives,
  in `slime-mcp/agent-grants.kdl` of the user's state directory, for the next time. It never
  attaches again by itself to a program that it attached to: the person consented to that session
  alone.
- Stands on uwui's MCP library, `uwui-mcp`
  (`docs/adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md`,
  `docs/adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md`):
  its tools come by families of the core for agents, `play` (`src/play.rs`), `world`
  (`src/world.rs`), `editing` (`src/editing.rs`) and the library's `interface`, each with its
  paragraph of the server's instructions, beside the server's own tools (`src/main.rs`), each name
  given once. The server is the library's carrier: it sends each family's request to the program
  that serves it now, an editor's to the editor and the others to the game that it plays while the
  game's tools drive it. A call that its agent cancels cancels its request in the program, which
  then does not do it if it had changed nothing yet; one of `start_game` gives the start up, and
  one of `drive_played_game` leaves the routing as it was; `stop_game` runs on to its end;
  `cook` and `run_tests` are stopped with what they started, but on Windows, where Cargo alone is.
- Holds its game in one state, starting, running or stopping, numbered by each start, behind a
  lock that no tool holds while it waits: a game that starts, stops or is driven never holds the
  agent's other calls, which answer at once that the game starts or stops. A request that a game
  stopped breaks is told so, and the server does not connect to that game again.
- Gives a program's refusal, and a cursor that no longer holds, to the agent as a tool's error,
  which says what to do; a family that the program serves at another version than the server is
  refused in the server's words, which say what to build again.
- Runs the engine's cooker and `cargo test` in the directory where it runs: run it from the
  repository's root.

## Giving it to an agent

An agent starts the server as a program of its own. Give it the command `cargo`, with the arguments
`run --quiet -p slime-mcp`, in the repository's root. With Claude Code, from the repository's root:

```sh
claude mcp add slime-engine -- cargo run --quiet -p slime-mcp
```

The first call builds the server. A game that the agent starts is built by its command too, when
the command is `cargo run`: its default features build it with the development channel
(`--no-default-features` leaves it out, and such a build never answers).

The game opens its window on the display that the server's environment names. To keep it off the
desktop, start the server with the environment of a headless Yuna, and lavapipe to draw it
([`CONTRIBUTING.md`](../../CONTRIBUTING.md#driving-a-running-game)).

An agent keeps its runs apart from the user's files:

- The game: without `--save`, *Hunna Wood* resumes and writes the user's save, in their data
  directory ([its README](../../games/hunnawood/README.md#playing)). An agent starts it with
  `--new --save <a file of its own>`.
- The editor: an agent starts it on a copy of a level, with a journal of its own (`--level`,
  `--journal`). Without `--journal`, the journal lies in the user's data directory; it keeps what
  the editor did not write, which the editor recovers as it starts again.
- The user's state: the editor keeps the user's keys, its window's layout, the flying speed of each
  level and the levels opened last in the user's state directory
  (`docs/adr/0160-two-viewports-and-blenders-way.md`,
  `docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`). `view.keys_blender` and
  `view.keys_default` change the keys of every program of the editor; a panel moved, closed or
  opened, a tab chosen, even by an operation that shows a panel, `edit.rename`'s, changes the
  layout; a level opened enters the recent ones. An agent that drives the editor starts the server
  with a state directory of its own (`XDG_STATE_HOME`, `LOCALAPPDATA` on Windows), as the session
  tests do (`tests/common/session.rs`).

## Entry points

The tools, each described to the agent by the server itself, with its parameters:

- `start_game`: starts a game as its `command` runs it, the program and its arguments, and connects
  to it, waiting long enough for `cargo run` to build it first, or `timeout_seconds`. Give a game a
  save of its own: `["cargo", "run", "-p", "hunnawood", "--", "--new", "--save",
  "/tmp/agent-run.toml"]`. It answers with the process that it started: cargo's when `cargo run`
  starts the game. Meanwhile the other tools answer that the game starts; a call cancelled, even
  as it answers, or `stop_game`, gives the start up and kills the program started, once it
  welcomed the server if it had said where it listens ([`docs/debt.md`](../../docs/debt.md)).
  `stop_game` closes the game's standard input, which ends it as a termination signal would, even
  while long requests hold every place in flight, and kills it if it does not end in the time that
  its description gives: a game that a wrapper runs behind a terminal of its own reads no end of
  its input there, and is killed. A game that ended on its own is told at the next tool that asks
  it, and forgotten.
- `list_programs` and `attach_program`: the programs of the user's that listen for agents, each its
  name, its process and its address; `attach_program` takes the address, waits while the program
  asks its person, ten minutes at most, and makes the program the server's game; a grant that the
  person gave this agent lets it in at once. `stop_game` detaches from it, and it runs on. One
  program at a time, started or attached to. An attached program lets the agent look alone, or act
  as a person could in its window, as the person chose: `attach_program` says which, and the person
  changes it at any time at the mark in the program's window. It refuses `save_game`, `load_game`
  and `minimize_game`, which only the server that started the program may ask
  ([ADR-0343](../../docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
- `game_state`, `pause`, `resume`, `step` and `set_speed`: the host's controls of game time, and the
  views that the game's last frame drew, with their settings; a step answers once its steps have
  run.
- `minimize_game`: minimizes the game's window, as the user would; only the user shows it again. A
  game hidden runs no frame of its own, and the frame that answers a request comes after a short
  wait (`docs/adr/0187-a-hidden-window-at-rest.md`).
- `list_entities`, `find_elements`, `read_logs` and `editor_journal` give a page at a time ([ADR-0260](../../docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)),
  small enough for an agent's client to take whole (`PAGE_BYTES`). Each gathers the program's
  pages, which its frames cut short, until they hold that much or the list ends; a page that more
  follow starts with `next`, which `cursor` takes, with the same filter, for the rest;
  `list_entities` and `find_elements` take `limit` for fewer items, `editor_journal` `bytes` for
  fewer bytes. A text too long for a page is cut, and marked. A cursor of a world or an
  interface that another took the place of fails, saying to list again from the start.
- `list_entities`, `inspect_entity` and `set_property`: the world, its entities, which
  `list_entities` lists by a `filter` on their names and identities, empty for all, named by their
  persistent identities, `hero`, `zone/door`, its values written in the engine's notation, as a
  scene file holds them.
- `press_key` and `release_key`: keys, named by their position on the keyboard, `KeyW`.
- `capture`: the image that the game shows, or the part of it that one of its views draws, named
  as `game_state` lists them (`docs/adr/0126-views-apart-from-the-renderer.md`), as a PNG image.
- `set_view_settings`: a part of a view's settings, as `game_state` writes them, its render scale,
  anti-aliasing, passes, or a mode of debugging that shows the normals, the shadows, the base color
  or the light alone, `debug` set to `"Normals"` (`docs/adr/0127-the-settings-of-a-view.md`,
  `docs/adr/0159-picking-and-the-selection.md`).
- `read_report`: one of the game's reports, as `game_state` lists them: `assets`, its asset cache's
  requests by priority and its memory against its budgets; `views`, its views' statistics
  (`docs/adr/0128-asset-requests.md`).
- `pick`: the entity drawn at a pixel of the game's image, or of one of its views, counted as in
  the image that `capture` gives, by its persistent identity and name, or nothing; the game picks it
  on the GPU, exactly as it draws it, a frame or more later (`docs/adr/0130-picking.md`). An
  editor's viewports are its views, `viewport` and `viewport 2`
  (`docs/adr/0159-picking-and-the-selection.md`, `docs/adr/0160-two-viewports-and-blenders-way.md`);
  it picks nothing that its user hid or locked (`docs/adr/0169-the-eye-and-the-lock.md`).
- `find_elements`, `element_at`, `act_on_interface`, `capture_element` and `element_style`: the
  game's interface, as its last frame left it (`docs/adr/0143-what-agents-see-of-the-interface.md`),
  through the interface's family, which uwui answers, tools of uwui's MCP library
  (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`). `find_elements`
  lists its elements of a role, `Button`, and whose names hold a text, each by its path, which names
  it to the other tools, its role, name, what a field, a slider, two panels, a list to choose from
  or a color well hold, its description, which its tooltip gives, the text that a field shows while
  empty, its states, where it shows, and what it takes now, and the target of an element that the
  window does not draw; `element_at` names the one at a pixel of the image that `capture` gives,
  or of another target's that it names; `act_on_interface` presses, focuses or scrolls one, gives a field
  a value as a person who replaced its text and committed would (`docs/adr/0146-screen-readers.md`),
  a slider or two panels theirs (`docs/adr/0148-widgets.md`), a list to choose from an option
  (`docs/adr/0150-layers.md`), and a color well a hexadecimal code, `#ff8000`
  (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`), or drops one that drags onto
  another, at a place from its top to its bottom, as a row of the editor's hierarchy onto another
  (`docs/adr/0168-rearranging-the-hierarchy.md`); menus, their bar and floating
  panels are pressed as buttons are; or it moves the focus, accepts or cancels, as
  keys do; `capture_element` gives the part of the image where one shows; `element_style` says
  where the code that wrote an element's own style is, each call's file, line and column, with the
  fields that it set, each with its state and the theme's token that gives its value, if any.
- `wait_for_elements`: the interface's wait for elements to come, change or go, a tool of uwui's
  MCP library
  ([ADR-0314](../../docs/adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)).
  The engine holds them on its window's target, 0, and answers each in the frame that shows what it
  waits for
  ([ADR-0316](../../docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)).
- `read_logs`: the lines of the game's log, from its oldest kept or from a `cursor`: a page that
  more follow starts with `next`, and the page that reaches the log's end with `end`, which
  `cursor` takes later for the lines written after it. A cursor names the program whose log it
  read, as the server numbers the programs that it connects to: one of another program's log, the
  editor's or a game that Play started again, is refused, saying to read again from the start.
- `save_game` and `load_game`: the game's run saved to a file, and loaded from one in place of the
  run, as the game saves and resumes its own runs; a file of the agent's, never the player's save
  (`docs/adr/0125-saves-per-scene.md`).
- `edit`, `undo`, `redo`, `select`, `editor_history`, `editor_journal` and `write_level`: an
  editor's level, started with `start_game` as a game is, the `editor` example or a game's editor
  package, on a copy of a level and with a journal of the agent's (`--level`, `--journal`), with its
  window or without it (`--headless`): a step of commands given as text, whole or not at all, undone
  and done again, entities selected, the steps done and undone, each with who made it and when, the
  agents numbered, the selection and what the editor recovered as it started, its journal, and the
  level written back, with the files written, those that wait or were left, and what they could not
  hold (`docs/adr/0134-the-editors-core.md`).
  `editor_journal` gives the journal by pages of some 32 KiB, or of the fewer `bytes` that the agent
  asks, each that more follow starting with its `next`, which `cursor` takes; the level's entry, one
  line, may take many pages
  (`docs/adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md`).
  The last page starts with `end`, which `cursor` takes with `wait`, in seconds, at most 50, to
  wait for the entries that the editor writes next, each seen once: the editor holds the request,
  at rest, and answers it in the frame that writes them, before drawing it; a wait that none
  answers gives its cursor back, its request cancelled in the editor through uwui's MCP library's
  bound of a tool that waits, `uwui_mcp::waited`
  (`docs/adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md`).
- `propose_step` and `read_proposal`: a step that the agent proposes to the editor's person, which
  changes nothing until they keep it, open to an agent that only looks; and what became of it, at
  once or, with `wait`, in seconds, at most 50, once they answered
  (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
- `list_actions` and `run_action`: the actions that the program declares, an editor's operations or
  what a game's interface declares, listed by their names, or whole, with the schemas of their
  arguments, for those that a text finds; and one run by its name, which tells whether it is done,
  started or handed to the program, and the steps that an undo took back, with their authors. An
  action of the person's alone is refused, and one of the window's in a run without one. `played:
  true` asks the game that the editor plays, once `drive_played_game` drives it
  (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`). An editor that the server started
  opens no dialog of the system, which an agent could not see: *Open a level…* waits for the
  level's path, typed in its field, or the agent gives it `file.open`
  (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`).
- `drive_played_game`: once an editor's Play runs the game (`play.start`), points the game's tools
  at that game, `played: true`, connecting to it with the address and the pass that the editor
  gives, which the agent never sees and which lets it do in the game what it may do in the editor,
  or back at the editor, `played: false`; the editor's tools reach the editor all along, and a
  played game that no longer answers points the game's tools back at the editor. The last call wins:
  one still under way when a later one came changes nothing. A step that the editor makes reaches
  the game a moment after the editor answers. `stop_game` stops the editor, which ends the game that
  it plays, and `play.stop` that game alone (`docs/adr/0164-play.md`,
  `docs/adr/0165-editing-while-playing.md`).
- `cook`: cooks a directory of source assets, which a game started with `--watch` loads again.
- `run_tests`: runs `cargo test` with the arguments given.

`tests/drive.rs` plays an agent's session: it starts *Hunna Wood* through the server, pauses it,
sets its view to draw without shadows, without anti-aliasing and at half its size, so that each
request waits for a cheap frame, reads and changes the hero, walks it, saves the run, moves it and loads it back, opens the dev
overlay's panels by their commands, sets the speed of game time with a slider and the hero's
direction with the world panel, captures its image, finds it at rest while paused, waits for its
world panel to close as a command closes it, then finds it at rest minimized, its game time
running, and reads its log (`docs/adr/0185-rest-checked-in-ci.md`,
`docs/adr/0187-a-hidden-window-at-rest.md`). It needs a Wayland
compositor, the game built and its zone cooked: `scripts/check.sh` runs it in a headless Yuna.
With `SLIME_SERIES` set, in a compositor of the series, it tells whether the minimized game is
at rest, wakes now and then, or draws its frames, where the compositor keeps its window shown,
rather than failing, and watches it a few seconds later
(`docs/adr/0240-the-series-input-its-table-and-its-jobs.md`).
`tests/views.rs` starts the `world` example, which draws the yard and a map in a corner, captures
the whole image and each view, shows the map's normals, reads the example's reports, and picks the
entity at a pixel of the map; it needs the examples' assets cooked, in the directory that its first
argument names, and `scripts/check.sh` runs it there too. `tests/interface.rs` starts the
`interface` example, finds a button of its bar by its role and its name, presses it, reads in the
world the count that the press changed, captures the button and finds it at a pixel, reads where
the example's code wrote the button's and the bar's own styles, moves the
focus, opens and closes the dialog, gives the bar's field of text a value, which the example reads
as committed, and sees a field of numbers refuse a text that reads as no number; it needs what
`tests/views.rs` needs, and runs beside it. `tests/attach.rs` starts the `interface` example
listening for agents, as a person would, and attaches to it through `list_programs` and
`attach_program`: the person, by the keys through a headless Yuna's seat
(`SLIME_COMPOSITOR_INPUT`), allows one agent, refuses another while the first one's `accept`
leaves the prompt as it is, then grants the first always, which lets it in again once the example
runs again; once the example ends, the server attaches to nothing by itself. Then the person lowers
an agent in the `editor` example that plays the `world` example: the game refuses its changes too,
and a step that it proposes changes neither the level nor the game until the person shows it and
keeps it, by their clicks. `scripts/check.sh` runs it. `tests/widgets.rs` starts the `widgets` example and
uses each widget of a panel through its actions: it unchecks a check box and gives a slider a
value, which the example tells in its bar, opens a folded section, moves the handle between two
panels, scrolls the list of entities and chooses a tab, then uses the rich widgets, the menus, the
floating panel, the notifications, the palette of commands and the color well, as its module's
documentation lists; it needs a compositor alone, and runs beside the others.
`tests/edit.rs` starts the `editor` example on a copy of the yard, writes it back unchanged, makes
steps, undoes and redoes them, writes the level, finds again, as the editor starts again, what it
did not write, and, the level written, opens it from its file, where it moves three lamps in one
step, undoes it, drops a lamp on the ground, duplicates it, copies it and pastes it, places a lamp
by its prefab's file and goes back and forth in the history, and plays the yard in the `world`
example, by the operations' names, driving the game with the game's tools while a step made in the
editor reaches it; it reads the editor's log to its end and from there; it needs no compositor, the
examples built and their assets cooked. `tests/edit_window.rs` drives the editor's window, then
plays the yard there, and reaches the played game's interface with the interface's tools while
the game's tools drive it. `tests/cancel.rs` starts a program of its own, its test binary on the
development channel's listener, which holds an edit while a key is held, as an editor does while a
person drags: a call that its agent cancels meanwhile reaches the program as the core's cancel,
and is never applied, MCP answering no cancelled call; it needs nothing else, and runs with
`cargo test`, on Windows too. `tests/game.rs` starts the same program, and one that never says
where it listens: while `start_game` waits for the second, the server answers its other calls; the
start's cancel, and `stop_game`, give it up, killing the program; `stop_game` ends the first while
requests to run steps, which it never runs, hold every place in flight, and a start after it runs;
of two calls of `drive_played_game`, the later wins while the test's program holds the first; it
runs with `cargo test` too, on Windows too. `tests/edit_zone.rs` starts `hunnawood-editor` on a copy
of *Hunna Wood*'s zone, changes one of the game's components, creates an entity that holds
another, undoes, redoes and writes the zone; it needs the zone cooked, and `scripts/check.sh` runs
it with the tests that read the zone. `tests/compositor.rs` starts the `editor` example on a copy of the yard in a compositor of the
series and, where the compositor takes input, moves the pointer into its window and makes a round
trip through the system's clipboard with keys typed through the compositor, and
checks that no agent changes the field meanwhile
(`docs/adr/0195-a-series-of-headless-compositors.md`); `scripts/compositors.sh` runs it in each, and
reads the editor's log, which it names. `tests/resources.rs` is a measure, not a check: it drives
`hunnawood-editor` in a window on a copy of the zone, then the game, and reads their memory, their
video memory and the GPU's power; `scripts/resources.sh` runs it in a headless Yuna, and no check
does (`docs/adr/0193-first-measures-of-resources.md`).

## Dependencies

- `rmcp`: the official Rust implementation of MCP, its server and its transport on the standard
  input and output; `schemars`, which describes the tools' parameters, comes through it.
- `tokio`: the runtime that `rmcp` runs on, one thread; what may block runs on threads of its
  own: the requests to the game, a game's start and stop, a connection, a capture's encoding.
- `serde`: reads the tools' parameters.
- `uwui-mcp`: uwui's MCP library: its families of tools, the interface's among them, a request
  of a family's type, a list's pages, a program's faults as tools' errors, and the captures written
  as PNG images.
- `slime-channel`: starts a game with a token, finds the programs that listen, and speaks their
  development channel.
- `slime-files`: the user's state directory, where the server keeps its agents' grants.
- For its tests: `serde_json`, which speaks MCP to the server, `base64` and `png`, which read the
  captures that it returns.

## Must not

- Be linked by a game or ship with one: it is a program apart.
- Open a port, or put a game's token anywhere but in the game's environment.
- Read or change a game but through its development channel.
