# What SlimeEngine asks of uwui

uwui is the owner's interface framework, written here until 2026-12-28 and in
[its own repository](https://github.com/Slime-Corp/uwui) since
([ADR-0194](adr/0194-stage-6d-uwui-leaving-the-engine.md)). The engine depends on it, never the
reverse: its editor, the interfaces of its games and its SDK draw with uwui. This file lists what
they ask of it. It separates the general needs, which uwui may hold, from the engine's own, which
the engine builds on them.

It comes from two sources:

- what the editor and the game draw with uwui today, in this repository, and the plan of the
  editor's last milestones ([`PLAN.md`](PLAN.md));
- the owner's interview of 2026-11-07 on what the engine is to become
  ([ADR-0207](adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0208](adr/0208-the-engines-promises-and-systems.md),
  [ADR-0209](adr/0209-platforms-the-editor-and-agents.md)), before any code;
- the owner's decisions of the same day that measure the engine and uwui against the market
  ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md) to
  [ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).

On 2026-12-24 each need was placed in one of uwui's stages, after the 1.0, or withdrawn
([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
[ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md));
[uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) says what each
stage holds. Games' interfaces take uwui's core with a layer of the engine's (ADR-0209), confirmed at
the end of uwui's Stage 2 by [the measure below](#the-measure-of-games-interfaces). Nothing here is
measured yet.

## How to read it

- uwui takes a need only if it is **general**: several kinds of applications need it. A need that
  serves only the engine, or only one benchmark, stays in the engine, in the layer of games'
  interfaces or in the editor ([ADR-0190](adr/0190-uwuis-requirements.md)).
- **Mark**: *indispensable* when the editor, a game or a decision of ADR-0207 to ADR-0220 cannot be
  met without it; *wished* otherwise. Each mark names the first stage that needs it: uwui's 1.0,
  when one of uwui's own promises that the engine relies on needs it; Stage 6c, when
  the editor is ported to uwui, after Pluto; Stage 7, when games draw their interfaces, on uwui's Stage 2
  ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)); Stage 9b, the
  menus' timeline; Stage 11, the complete editor.
- **In uwui's requirements**: whether [ADR-0190](adr/0190-uwuis-requirements.md),
  [ADR-0205](adr/0205-signals-change-uwuis-interface.md) and
  [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md) hold the need, as
  read on 2026-11-07 and updated as later ADRs decide. *Yes*: they hold it. *Precision*: they hold it in general terms, and this list
  says exactly what is needed. *New*: they do not hold it.

## How the engine's interfaces change

The editor and games change their interfaces in two ways that applications rarely mix.

- **At every frame, in a game.** A HUD shows values that move at each frame: health, stamina, a
  timer, a minimap, damage that rises and fades. The game draws at its tier's rate, up to 240
  frames a second, and its interface is drawn into each frame. These values are live values
  ([ADR-0205](adr/0205-signals-change-uwuis-interface.md)), written by the simulation's thread and
  read as the element is drawn, without running the interface's code.
- **On demand, in the editor.** The editor draws nothing at rest
  ([ADR-0155](adr/0155-the-editors-design.md)); a change of the world, a drag, an agent's request
  asks for a frame. A level of 100,000 entities changes by key: an entity renamed, moved in the
  hierarchy, a component added.
- **In both:** menus, inventories and panels open as layers over what stays; the game pauses and
  slows while its menus run at real speed.

## General needs

### The host and the frame

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| uwui embedded in a host that owns the loop, the engine's `slime-app`, which calls it at each frame it runs | The editor and every game | Indispensable: Stage 6c | Yes: embedded in a host |
| Drawing into a target that the host gives, composited over or under the host's image, in the host's pass, at the host's rate: every frame in a game, on demand in the editor | The HUD over the 3D image; the editor's panels around its viewports | Indispensable: Stage 7 | Precision: the canvas records into the host's own commands, which the host submits (M6d.4b1b); drawing at every frame into a pass of the host's is to say |
| Both ways of drawing on a host's device kept, named and versioned: the host's device lent, uwui recording into the host's encoder ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)), beside a hosted mode on uwui's own task, commands and image, as a compositor asks ([uwui#3](https://github.com/Slime-Corp/uwui/issues/3)) | The interface drawn in the game's frame and its render graph, with the game's materials; 3D within an interface; a HUD never a frame behind | Indispensable: Stage 7 | Precision: uwui#3 asks a hosted mode in place of lending; both kept: the hosted mode's contract is [ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md), its code after Pluto on its three platforms ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)); drawing in the host's pass at Stage 2 ([ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)) |
| A root that is not a window: its size, scale and safe area given by the host, several roots in one frame | A game's interface at its resolution, scaled for a television across the room; interfaces placed in the world | Indispensable: Stage 7 | Yes: roots that are not a window ([ADR-0132](adr/0132-the-engines-ui-framework.md)); met in uwui's core at M6d.5e2 for the size and scale, given for each target by its host, which its roots fill (`Ui::set_target_size`, [ADR-0268](adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md)); the safe area waits for its reader |
| A clock given by the host, for each root: motion and timers that follow the game's time, paused and slowed, or real time | Menus that run while the game is paused; a HUD that slows with it | Indispensable: Stage 7 | Yes: each root given its time and speed at each frame, the game's interpolated between its steps; the application's motion and timers follow it, hover, press, focus and uwui's own timings stay on the host's clock; what runs during a pause, a root of its own ([ADR-0227](adr/0227-the-time-that-motion-reads.md)); met in uwui's core at M6d.5b (`Ui::set_root_clock`), its tasks' timers with its executor ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)) |
| What lies behind an element read from the host's image, for its backdrop: blur, tint, glass | A menu over the blurred game; the editor's floating panels | Wished: Stage 7 | Precision: backdrops over what uwui drew; over the host's image is to say |
| An element whose drawing the application gives, its shader or a scene of the engine's, with the pointer's raw actions held during a drag | The editor's viewports and their handles; a character turning in an inventory | Indispensable: Stage 6c | Yes: a view drawn by the application's shader; a scene of SlimeEngine in an element |

### Input and focus

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| Input given by the host, which decides what reaches the interface and what the game keeps, and learns what the interface consumed | A click on a menu that does not fire the weapon | Indispensable: Stage 7 | Precision |
| One model of focus for the keyboard, gamepads and accessibility; menus driven by a gamepad alone | Every game's menus; the couch density | Indispensable: Stage 7 | Yes |
| The keyboard on screen driven by a gamepad | A name typed on the Steam Deck | Indispensable: Stage 7 | Yes: at uwui's Stage 3; Steam's own keyboard serves on the Deck until then |
| Shortcuts remapped by the user, with chords, from files of keys; several sets laid over each other | The editor's `.keys.kdl` files, Blender's way among them ([ADR-0160](adr/0160-two-viewports-and-blenders-way.md)) | Indispensable: Stage 6c | Yes |
| A primary modifier, Ctrl or Cmd, in the format of shortcuts, a menu's shortcut shown per platform | The editor's shortcuts on macOS, the files of keys migrated once ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)) | Indispensable: Stage 6c | Yes: M6d.3 |
| Actions declared once, which feed the menus, the system's native menus among them, the shortcuts, the palette of commands and agents | The editor's operations, each one declared once ([ADR-0218](adr/0218-one-core-for-agents-in-uwui.md)); a game's input actions | Indispensable: Stage 6c | Yes: declared once in uwui's core, read by the shortcuts, the palette and menus since M6d.9b1 ([ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)), and by agents since M6d.9b2 ([ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)) ([ADR-0293](adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)); the system's native menus with macOS's host |
| Input methods and every writing system in fields | A game's chat and names; the editor's fields | Indispensable: Stage 7 | Yes; one contract for every platform, served on Wayland since M6d.8b ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)) and on Windows since M6d.8c ([ADR-0389](adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md)) |

### Drawing and motion

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| No allocation at a frame once an interface is steady, counted in CI | A HUD at 240 frames a second on the minimal tier | Indispensable: Stage 7 | Precision: counters in CI exist for the engine ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)); allocations per frame as uwui's budget is to say |
| The interface's GPU time within 0.5 ms on each tier's machine, the minimal one included | Every game | Indispensable: Stage 7 | Precision: a budget of [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#budgets) ([ADR-0394](adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)), without a figure for the minimal tier |
| Transforms, masks, groups drawn apart, motion with curves and springs, interrupted without a jump | Menus of a strong identity, as the toon role-playing game's | Indispensable: Stage 7 | Yes: uwui's Stage 2 |
| A timeline that animates an interface without code, written by designers and by agents | The menu of reference of games, its timeline at Stage 9b with the sequencer ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)); the engine's applications share it | Indispensable: Stage 9b | New |
| Text styled by ranges, variable fonts whose axes move, colour emoji, right to left | Dialogue with names and emphasis; damage numbers | Indispensable: Stage 7 | Yes |
| Lists and trees of 100,000 rows changed by key, the focus, selection and scroll kept | The editor's hierarchy and asset browser | Indispensable: Stage 6c | Yes: a list fed by its changes by key |
| Docking, floating panels as windows of the system, several windows | The editor ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)); panels in windows of their own at Stage 11 | Indispensable: Stage 6c | Yes |

### What the editor's look asks

Found while drawing it, on 2026-12-25 ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md),
[mock-ups](mockups/editor/README.md)). The dock's lengths alone hold back
the look's first version, which does without the rest.

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| A bar of the window whose free place the program fills, uwui keeping its buttons and its moves; the program's own bar where the platform draws one | One bar in the editor in place of two; Slatty, Opium and Pluto's client | Wished: Stage 6c | New: [ADR-0376](adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md) says the rule |
| The mark of agents folded into one button, in a place that the program reserves; the prompt and the mark drawn with the values of the program's look, as tokens, no rule of its reaching them | The mark in the editor's bar, which covers no tile | Wished: Stage 6c | New: ADR-0376 |
| Images whose corners are rounded | Thumbnails of assets, the view in its tile | Wished: Stage 6c | New: a box has rounded corners, an image has none |
| A size that moves, a box that opens or closes over a time, what lies in it cropped and laid out once at the end | Tiles that close and open | Wished: Stage 6c | Precision: a section's height moves already; motion at uwui's Stage 2 names transforms, not sizes |
| In the dock, a child of a split with a length of its own, the others sharing what is left; a default layout with an arrangement for each width | Sides that keep their width as the window or another side changes | Indispensable: Stage 6c, M6c.L | New: ADR-0374 says the rule |
| Values of a look for one part of the tree, under another theme | What lies over the 3D view stays dark in the light theme | Wished: Stage 6c | Precision: a theme is a root's; a part's is to say |
| A component that changes with the width of what holds it, not of the window | A tile's head and tools, narrow or wide | Wished: Stage 6c | New |
| A conversation: rows of any height in a list that grows at its end, long texts styled by ranges, code, differences of files, an answer that arrives by pieces | The agent's tile ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)); Pluto's client | Indispensable: the agent's tile, after 0.7 | Precision: texts styled by ranges at uwui's Stage 4; the rest is to say, and its place, uwui or a crate that both programs share ([ADR-0355](adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md)) |
| Curves drawn from points, with their thickness and their hit | Links of graphs, the sequencer's curves | Indispensable: Stage 9b | Yes: paths, at uwui's Stage 2 |

### Text, themes and accessibility

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| Themes and densities from files, the editor's dense look, a game's theme its own | The editor's look, its own, kept in the engine ([ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); each game's identity | Indispensable: Stage 6c | Yes |
| Themes that change a component's structure, not only its values, and no colour hidden in a component's defaults | A game's menus that look like no other game's ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)); the editor's look | Indispensable: Stage 6c | Yes: a component's parts, a tree built in Rust that a game replaces from its own crate, at uwui's Stage 1, in files before Stage 8 ([ADR-0222](adr/0222-what-a-theme-is.md), [ADR-0357](adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md)), with the part of a style that a theme adds ([ADR-0229](adr/0229-styles-typed-as-declarations.md)); no colour hidden, M6d.2b1 ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)) |
| Translation through Fluent, the language changed live, and a fake language of test | The editor's texts through tables from Stage 6c's panels on ([ADR-0207](adr/0207-what-slimeengine-is-to-become.md)); every game | Indispensable: Stage 6c for messages, Stage 7 for Fluent | Yes: a text as a message and the fake language at uwui's Stage 1, which Stage 6c's panels are written with; Fluent and the language changed live at its Stage 3 |
| The tree of what an interface means, for screen readers, from a root that is not a window | Games' menus read aloud ([ADR-0208](adr/0208-the-engines-promises-and-systems.md)) | Indispensable: Stage 7 | Precision: AccessKit from a window exists; from another root is to say |
| Sizes of text that the user or the game chooses, honoured by every component | The guidelines that games follow | Indispensable: Stage 7 | Yes: the system's size honoured |
| The system's preferences, light or dark, contrast and forced colours, less motion and transparency, the size of text and saving power, read by a crate of uwui's that the engine's platform layer calls too | The editor following them on Linux, where winit reads none; games' menus under forced colours and less motion | Indispensable: Stage 6c | Yes: a reader of the system's preferences, shared by uwui's hosts and the engine ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)) |

### Documents, agents and tools

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| Layouts written back by a tool without losing the author's order and comments | Agents that write layouts, and the agent bench's screens from mock-ups ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)); the visual editor of games' interfaces later ([ADR-0209](adr/0209-platforms-the-editor-and-agents.md)) | Indispensable: Stage 11 | Yes: KDL 2.0 ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)); games' screens read from files and reloaded at uwui's Stage 2, written back before Stage 11 ([ADR-0357](adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md)) |
| Layouts from outside read within limits of size, memory and time, never crashing | Mods that bring interfaces ([ADR-0208](adr/0208-the-engines-promises-and-systems.md)) | Indispensable: Stage 8 | Yes: content from outside within limits; the layouts' reader bounded in depth and fuzzed ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)) |
| One core for agents: a protocol that no transport binds, the agent named with the person's consent, numbered requests and events, attaching to a program already running, rights, previews before applying, tools found by families, and families that the program adds | The engine's channel and MCP server built on it, with its families of the world, play and editing ([ADR-0218](adr/0218-one-core-for-agents-in-uwui.md)) | Indispensable: Stage 6c | Yes: M6d.9a, cut in five ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)) |
| Commands, undo and their journal: whether uwui or the engine owns them | The editor's steps, each with its author and time; an agent's action undone as a person's | Indispensable: Stage 6c | Yes: the program's, behind an interface of undo of uwui's, the editor's journal behind it; an agent's action undone as a person's, since M6d.9b2 ([ADR-0293](adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)) |
| The MCP library's rule for what a tool returns and does: the shape of its result told, in its description or by MCP's `outputSchema`, and MCP's hints, reads only or may destroy, on every tool | `slime-mcp`'s tools: `list_actions` and `run_action` alone have both, since M6d.9b2 | Wished: Stage 6d | New: which of the two ways is the owner's choice, in an ADR, at [T1](plan/t1.md); a hint protects nothing, the program alone refuses |
| The live inspector, absent from builds that ship | The editor and games while developed | Wished: Stage 7 | Yes |
| Tests without a window, by paths, images of reference and counters | The engine's CI | Indispensable: Stage 6c | Yes |

### Platforms and stability

| Need | The engine's use | Mark | In uwui's requirements |
|---|---|---|---|
| The core built and run with fonts, files, the clipboard and threads all given by the host, none taken from the system; checked by a build that uses none | Consoles one day, through private layers ([ADR-0209](adr/0209-platforms-the-editor-and-agents.md)) | Wished: before consoles | New |
| Linux and Windows first, the Steam Deck as a platform of the first rank | Every game | Indispensable: Stage 7 | Yes |
| Services of files, settings, the network and long work, the same on every platform, the web and the phones included | The editor's and the tools' files and settings, and their long work, written once for every platform, as uwui's budget of porting asks ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)) | Wished | Withdrawn ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)): the editor and the tools keep their own files and settings |
| A log kept by uwui's hosts, whose last lines a crash report holds | Crash reports that say what came before a panic, as the engine's will from M6c.Q4 ([ADR-0176](adr/0176-fuzzing-and-crash-reports.md)) | Wished: uwui's first stage | New: the desktop host writes reports without it ([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)) |
| Crates that stand alone, on nothing of uwui's: a log with *spans*, stretches of time that a profiler reads, cheap enough to stay in a shipped game; errors; JSON read and written by types; PNG of 16 bits a channel beside 8, and JPEG; gamepads; the output of sound | [What the engine takes from uwui](rules/engine/independence.md#the-boundary) rather than write twice, its data layer included; whichever project needs one first writes it | Indispensable: the log, gamepads and sound at Stage 7; JSON before the reading of glTF; images later | The first four are [its own parts](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/independence.md); spans, 16 bits, gamepads and sound are new |
| Semantic versioning kept strictly after uwui's 1.0 | The engine's façade, stable after its own 1.0 ([ADR-0207](adr/0207-what-slimeengine-is-to-become.md)) | Indispensable: the engine's 1.0 | Yes |

### What the owner's shell and compositor ask

Not the engine's: since [ADR-0266](adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md),
uwui draws the owner's shell, Hollow, its lock and login screens, and the interfaces that the
compositor Yuna draws itself. Kept here, beside the engine's, as uwui's general needs of hosts;
Yuna's side is its ADR-0063, Hollow's [its own list](https://github.com/Slime-Corp/Hollow/blob/main/docs/needs.md). Hollow is one process, its
bar, popups, notifications, launcher, on-screen displays, tray, dock, widgets, on-screen keyboard,
lock screen and polkit agent; the greeter is a program of its own. Hollow writes no code before
uwui's first stage, the owner's choice (Yuna's ADR-0003). **When:** Yuna's needs come once Pluto
runs on uwui on its three platforms, their contract written before; Hollow's come after uwui's 1.0, Amane, the owner's
present shell, serving meanwhile ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).

| Need | Its use | Mark | In uwui's requirements |
|---|---|---|---|
| A surface of Wayland's layer shell as a target: its layer, its anchors, its exclusive zone, its keyboard's interactivity | Hollow's bar and panels | Indispensable: Hollow | New |
| A surface of the session lock as a target, one for each output, its input alone while locked | Hollow's lock screen | Indispensable: Hollow | New; precision: it binds `xdg_wm_base` and answers its ping as it reads the connection's events, on the thread that draws the lock, never on a thread kept apart, so that a frozen lock screen is taken for dead (Yuna's ADR-0087, Hollow's ADR-0019); uwui's desktop host answers so today, in its one loop |
| A host that lends a Vulkan device of its own, its queue and its targets | Yuna's own interfaces drawn on its Vulkan device | Indispensable: Yuna | New: the contract is [ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md); `uwui-render` draws on the Vulkan device lent ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)) |
| A failure of uwui inside a host caught and recovered from: the interface dropped and built again, the host going on | Yuna, which a fault of its interfaces must never take down; Hollow's surfaces too | Indispensable: Yuna | New: what each does is [ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)'s table; a `Ui` dropped safely after a panic, [ADR-0405](adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md), tried by E1, for uwui's first stage |
| uwui's time in each frame of a host counted and checked in CI | Yuna's frame budget | Indispensable: Yuna | Precision: the counters exist ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)); a host's frame budget is set on the first interface ([ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)) |
| Nothing drawn, nor asked of the GPU, while the host shows a game in full screen and no interface is open | Yuna over a game | Indispensable: Yuna | Precision: rest at zero is uwui's; a host that holds it whole is to say |
| An input method's client, for an on-screen keyboard (input-method-v2); a lock surface with an on-screen keyboard of its own and no input method | Hollow's on-screen keyboard and its lock screen | Indispensable: Hollow | New |
| Popups anchored to a layer shell's surface (`xdg_popup` on a layer surface) | Hollow's menus and popups from its bar | Indispensable: Hollow | New |
| Surfaces made when they are needed, which give their GPU memory back while hidden | Hollow's popups, launcher and notifications; the owner's current shell needed a patch for it | Indispensable: Hollow | New |
| One surface for each output, as outputs come and go | Hollow's bar and lock screen on every display | Indispensable: Hollow | New |
| A blank layer surface for each output, which only clears and presents | The baseline of Hollow's own cost, its memory and GPU measured above it | Indispensable: Hollow | New |
| A secret field of text: its value kept out of undo, out of the clipboard and input methods, out of what screen readers and agents read, shown to them as a protected field; its memory cleared after use and kept out of core dumps | Hollow's lock screen and polkit agent; any application's passwords: Pluto asks an element marked sensitive, out of captures and logs, read by a screen reader on request; Slatty masked fields for its keys of APIs, its secrets out of core dumps; Opium a masked field for its server's password, in their own lists | Indispensable: Hollow | Partly met at [M6d.8b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8b--input-methods-on-wayland), input methods told it is a secret on Wayland, and at [M6d.9a3a1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a1--secrets-and-what-a-person-types) ([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)): `Element::secret_field`, drawn masked, out of undo, the clipboard and the host's questions, read by screen readers as a password of its mask and by agents by its role and name alone. Its memory cleared and kept out of dumps, and input methods told of it by the engine's host, wait in the engine's [`debt.md`](debt.md); a type `Secret` holds it, wiped ([ADR-0403](adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md)), decided before uwui's API is stable |
| uwui's CPU renderer measured against its renderer on the GPU for a still bar, on the owner's lowest machine (Athlon Silver 3050U, Vega, 4 GiB) | Which renderer Hollow's bar takes there | Wished: before Hollow's first code | New |

Hollow's services, D-Bus among them, run on a thread of their own and reach the interface through
the channels that uwui gives other threads
([ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md)), as Hollow's ADR-0018
decides: they ask nothing more of uwui's loop.

Hollow's budget of memory follows uwui's rule of the lead: its own cost above a blank layer
surface of uwui's, its PSS and its GPU memory, at most a third of the best rival of its class.

## SlimeEngine's own

These stay in the engine. They ask uwui only for the general needs above.

- **The layer of games' interfaces** ([ADR-0209](adr/0209-platforms-the-editor-and-agents.md)):
  drawing into the render graph with a game's materials and passes; effects on an element that a
  game's shader makes; 3D within an interface; the game's clock fed to uwui's roots
  (`Ui::set_root_clock`): the game time that the frame shows, interpolated between its last two
  steps as [ADR-0227](adr/0227-the-time-that-motion-reads.md#what-a-roots-clock-drives) gives
  it, and its speed, 0 while paused; the layers that open over a root follow its clock.
  What runs while the game is paused, a pause menu or a dialog over the paused game, is a root
  of its own, on the host's clock, sharing its game's window: in the game's root, a switch's
  travel, a panel's entrance or a task's timeout stop with the game
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)).
- **Interfaces in the world**: on surfaces, facing the camera or not, lit or not, and one day in
  virtual reality; names over hundreds of players and damage that rises, drawn by instances.
- **Input actions** of Stage 7, mapped onto uwui's focus and actions; the glyphs of each controller
  from Steam Input.
- **Menus spoken aloud** when no screen reader runs, as the Xbox Accessibility Guidelines ask, by
  reading uwui's tree of what an interface means; the game's sound lowered while it speaks.
- **The editor's panels**: viewports, handles, the hierarchy, the inspector driven by reflection, the
  asset browser, the history; after 0.7 the agent's tile ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)); at Stage 11 the visual
  editor of games' interfaces, the engine's own agent, and the hosted one, paid
  ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).
- **The dev overlay** of games ([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)).
- **The engine's colour**, `slime-color`'s `LinearColor` in linear light, which levels and saves
  store; converted to and from uwui's own colour where one crosses, in the dev overlay's colour
  wells ([ADR-0296](adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)).
- **The engine's families of tools for agents**, the world, play and editing, added on uwui's core
  for agents; the channel, rights and the zone that no agent presses are the core's
  ([ADR-0218](adr/0218-one-core-for-agents-in-uwui.md)); proposals are the editor's until a second
  program needs them ([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).
- **What an interface keeps in a game's save**, and its state rewound with the game
  ([ADR-0209](adr/0209-platforms-the-editor-and-agents.md)).

## The measure of games' interfaces

ADR-0209 confirms games' interfaces on uwui's core with a layer of the engine's, once a measure
shows it holds. It is the end of uwui's Stage 2, on a scene that stands for the game's in uwui's
repository, then in the engine once its games draw their interfaces
([ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)):

- **What is drawn**: a HUD of `games/open-world`'s
  ([ADR-0219](adr/0219-test-games-in-place-of-hunna-wood.md)) whose values change at each frame,
  health, stamina, a compass and damage rising; a menu of a strong identity, animated, with an
  inventory of 500 items and a character shown in 3D; a dialogue with text styled by ranges; all
  driven by a gamepad alone. Stage 2 confirms on the HUD and the menu; the inventory comes with uwui's
  Stage 3, the dialogue with its Stage 4, each held to the same criteria then.
- **Where**: the owner's machine at 3840 × 2160 at 240 frames a second, and the Steam Deck at 1280 ×
  800.
- **Criteria**: the interface's GPU time within its budget of each tier; its CPU time at each frame
  within a share of the main thread, set at the end of uwui's Stage 1; no allocation at a frame once steady; nothing
  drawn while the game is paused and hidden; uwui's core built without the system's services.
- **If it fails**, and uwui cannot take the fix as a general need, games' interfaces get a framework
  of their own, built on the lowest crates of text, layout and accessibility (ADR-0209).

## What Stage 6c's panels need first

Stage 6c's milestones that draw panels wait for the editor's port onto uwui, after Pluto, never for
the 1.0 ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)). They need, before anything
else: the host and its frames on demand; an element drawn by the application with the pointer held;
lists and trees of 100,000 rows; docking and floating panels; files of keys with sets laid over each
other and the primary modifier; the editor's look, reworked with the owner
([ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); translation tables for every
text; and uwui's core for agents, with the editor's operations declared on it.
