# M6d.10b — uwui's first stage planned

In uwui's repository, after M6d.11 and before M6d.12, its decisions written on uwui's pages of rules.

- **Goal.** uwui's Stage 1 is cut into milestones on E1's figures, Stage 6d's exit. Builds nothing.
- **It does not change alone what left:** which crates, their names, uwui's CI. A decision that would goes back to the owner before M6d.10b goes on, and is made as a
  change of uwui's repository.
- **Decided before it,** by uwui's design session of 2026-12-24, with the owner: uwui's stages, their
  order, their exits and what the 1.0 freezes
  ([ADR-0354](../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)); its platforms, what waits and what is
  withdrawn, the web's trial and the services of files, settings and the network among them
  ([ADR-0353](../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md));
  where each heavy component and each look lives
  ([ADR-0355](../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md),
  [ADR-0356](../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); who writes screens in
  files ([ADR-0357](../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md));
  the measure that confirms games' interfaces, at the end of uwui's Stage 2; what the engine, Opium,
  Pluto's client, Slatty, Magnolia, Aerith, Hollow and Yuna ask, each placed in a stage of
  [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages).
- **Decided too,** on 2026-12-27: Pluto right after Stage 1, on the desktop, on Android, then on the web, before
  the engine's editor, Yuna's first interface, a game's interface and Slatty; the web among the 1.0's platforms
  ([ADR-0399](../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).
- **And on the same day:** uwui leaves wgpu for each system's own graphics interface, Vulkan first
  ([ADR-0400](../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
- **How uwui's core moves onto the contract,** the owner's choice of 2026-12-28: in place, one kind of element at a time.
  - The contract is placed beside `Kind`, taken from the prototype, the branch `e1c-prototype`. The components' crate opens with the first kind moved. `Node` and
    `Interaction` are cut part by part, each in the milestone that replaces it; a part badly made is written afresh then.
  - A kind that moves leaves the old way in the same milestone, its fields and branches deleted: never two ways to do one thing.
  - A check in CI refuses a new field in `Ui` or `Node` without its reason written.
  - Stage 1 does not end, and Pluto does not begin on uwui, while the core names one component. This binds the thin slice below: it waits for that end, or is
    a trial thrown away.
  - Looked at again if a part that is kept can hold neither the contract nor its budget: that part is written again, not the core.
  - Refused: a new core beside the old one, which writes again some 6,700 lines that the contract keeps, has the ways round the guard against agents to find
    again, and runs nothing until its end; and the cut of `Ui` first, since layers, seats and the text field would be cut twice.
- **What the core keeps, so what the 1.0 freezes,** the owner's choice of 2026-12-28: a small core.
  - It keeps the box, the text, the image and the behaviour; scrolling and rows; layers; styles, state, tasks, motion, clocks, input, actions and shortcuts, meaning; what
    caused an act, and a person's root with its half-second delay, which keep an agent from answering in the person's place.
  - All else leaves for the components' crate, free to change after the 1.0: every other kind, the text field among them, docks, the window's frame, the palette, the
    picker, the sheet of shortcuts, notices, and the look of the prompt that asks the person to let an agent in.
  - First of all, the guard of a person's root speaks of layers: it names menus and tooltips today, which leave.
  - Each kind's own properties replace `ControlStyle` and `Icons`, the parts of components that `Style` holds.
  - As Stage 1 begins, each public structure of the core gets a constructor and may grow, or is written down as closed: 62 have every field public, and a field
    added to one breaks each program that builds it.
  - `cargo-semver-checks`, a tool of development that runs on stable Rust, finds in CI what breaks a program. It does not see every break: reviews still look.
    `cargo public-api` was refused, since it needs a nightly Rust.
  - Refused: the text field and the prompt kept in the core. Both will change with Pluto, and the core would keep buttons only to draw the prompt.
- **Only what changed sent to the GPU,** the owner's choice of 2026-12-28, in two parts.
  - In Stage 1, the display list becomes opaque and able to say what changed: `DisplayList::items` promises one whole slice today, which the 1.0 would freeze.
  - Between Stages 4 and 5, before Pluto on Android, the canvas keeps its items from one frame to the next and writes what changed; it leaves Stage 2. It begins by
    a measure on the owner's Pixel and on the modest laptop: the
    [figures there are](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#an-indicator-that-moves), 0.45 to 0.8 ms saved of a frame, come from the high tier alone.
  - Refused: both in Stage 1, where all of Pluto would wait for a gain hardly seen on a PC; and the canvas left to Stage 2, where Pluto would be tuned twice on phones.
- **Long texts laid out by paragraph, before Stage 4,** the owner's choice of 2026-12-28, for every text, shown or edited; code, line by line.
  - Only the paragraph that changed is laid out again; one not seen yet waits, its height estimated. Today a letter typed lays the whole text out again, some
    1.1 ms for 4,000 bytes on the high tier. Pluto asks that a text that streams in cost what is appended, and that a paste of 100,000 characters freeze nothing.
  - It stays on the interface's thread, as the web needs. `Measured`, what a behaviour's `measure` returns, is built by a constructor, so that "not ready yet" may be
    added after the 1.0, if a measure asks for it. A huge paragraph in one piece stays slow until then.
  - The milestone kept for a huge text in a field ([ADR-0255](../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)) joins it: undo by edits, a maximum length, a large layout outside the
    cache's budget.
  - Refused: texts laid out in the background now, a case for each component to handle without a proof of the need; and fields alone, where each program would
    cut its long texts itself.
- **uwui's documents take the engine's shape,** the owner's choice of 2026-12-28.
  - A plan of one page, a file for each milestone to come, a short roadmap of the stages, and the quality bar in a file of its own, each budget with its latest figure.
  - Before Stage 1 is cut: the pages of rules on actions, agents' acts and widgets are written, and those on the tree, the styles and the state are checked. The others are
    checked by the milestone that touches them.
  - uwui's `measurements.md` and its survey stay until Stage 1 is cut. Then the latest figures go to the quality bar, the reasons of what was refused to the pages of
    rules, and the two files leave, kept by Git; the engine's links to them name a commit first, so that none breaks.
  - Refused: all fifty pages checked first, since Stage 1 changes a part of them; and the documents left as they are, sorted later with more to sort.
- **How its milestones are held.** Each starts from its share of the prototype's 293 tests of the contract, failing first, and lists the old tests that a decision changes. The guard's
  tests are ported before the guard changes. Three programs of test stay alone: `role_warnings.rs`, `token_warnings.rs` and `vain_states.rs`. The core of uwui's desktop host,
  which knows no platform, takes a crate of its own when Android's host begins.
- **uwui is made for the agents that write with it, from Stage 1,** the owner's choice of 2026-12-28. The goal of [ADR-0213](../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md) was measured at
  the public launch alone, once the API is frozen, while agents write Pluto right after Stage 1.
  - *What compiles and stays silent is closed before the contract settles*: refused by the compiler, else told with the file, the line and the fix, and a headless test fails on it.
    First: a signal read outside a closure, in a view that runs once; a value that a later builder of `Children::live` captured, never seen; a behaviour that ignores each new
    description, since `given` does nothing by default; a `rekey` or a `refuse` forgotten; a duplicate key; a token or a class that names nothing; an action that no agent may
    ask for, listed by the tests.
  - *A program is tested without a window*: act by role and name, read the tree as text, assert. One command gives the errors, the tree and an image.
  - *The errors have one form*, the same in the tests and to agents. The obvious way to silence one is the fix. Tests hold the text of the likeliest ones.
  - *The short reference* that Stage 1 already had becomes an index shipped with the crate, for its exact version: examples that compile, and a page of traps for who comes from
    React, Flutter or Dioxus.
  - *A small bench of agents*, 20 tasks: screens from a brief, widgets, a feature added to a program, silent bugs to find. Hidden headless tests judge it, themselves tried on wrong
    answers; no network. Claude Code, Codex and a cheaper model, three runs each; success, tokens, traps met. Run at Stage 1's start, then after a large change of the API or the
    reference. It shows large differences alone. The bench against the rivals stays at the launch.
  - Refused: the first four without the bench, a guess left unchecked; the plan as it was; a language or a markup of its own for agents, a whole manual given at once, and a skill as
    the only carrier, which agents often do not open.
- **To settle with it.** What the web changes to the rules on [uwui's tasks and threads](../rules/uwui/state.md)
  ([ADR-0220](../adr/0220-the-roadmap-reshaped-by-the-market.md)). A channel's capacity, and its messages told apart, last value, kept events, large changes in parts
  ([ADR-0211](../adr/0211-the-executor-and-other-threads-through-channels.md)). Whether a view's durable state is keyed apart from its path; the themes' parts tried on hard components;
  few concepts to start with; early trials of mobile and web life cycles. The size of Pluto on the web; whether Pluto begins with the thin slice that it
  [proposes](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md#a-first-slice-on-three-platforms), on
  Linux, on the Pixel and in a browser, and which of its needs Stage 1 then takes;
  [what the web asks of Pluto](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md) is there too. How uwui's GPU time is judged before Stage 2. The size
  of the five effects that Pluto takes from Stage 2 into Stages 4 and 5, estimated at 6 milestones.
- **Delivers.** Put to the owner, then recorded: Stage 1's milestones and their order, the path of
  [E1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#e1--the-elements-contract)'s contract first, uwui's widgets moved onto it, before its
  components ([ADR-0294](../adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md),
  [ADR-0401](../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md) to [0405](../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md)), `Ui::build` closed as it ends;
  among them hover, press and capture kept for each pointer, gestures and inertia, with touch
  ([ADR-0285](../adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md));
  a text as a message or a literal, a locale and a fake language of test
  ([ADR-0284](../adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)); a
  surface that declares its actions
  ([ADR-0283](../adr/0283-uwuis-widgets-and-a-programs-on-one-public-path.md)); agents' families
  versioned by major and minor
  ([ADR-0278](../adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)); the
  types of the colour model ([ADR-0234](../adr/0234-uwuis-colour-model-before-its-api-is-stable.md)); the
  removal of the path of WebGL2 and OpenGL ES. The figures of compiling for an application on uwui.
  uwui's rule for its errors: derived with `thiserror` or written by hand ([`debt.md`](../debt.md)). Of [E1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#e1c--the-five-other-cases-yuna-the-decisions)'s contract, what was not tried, in each ADR's last part; the list of the ways by which an agent's act
  reaches a widget, call by call, which the kit of tests goes through; the types to settle before the 1.0
  ([ADR-0401](../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)); whether `Secret` comes with it, since Pluto holds keys of APIs. Which types of `uwui-kdl` and `uwui-agent` the core shows, hidden or frozen with it; the window's words and the preferences moved into `uwui-types` ([ADR-0407](../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)); how a macro of uwui's names the core, `uwui::…` in scope, and the core's first page of documentation, which sends whoever writes an application to `uwui-app` ([ADR-0408](../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)). MyGo read for its contracts with the platforms and its delivery. Each item of
  [`debt.md`](../debt.md) that says "uwui's first stage" given its stage. uwui's plan updated.
- **Done when.** The owner has validated Stage 1's milestones; each decision is on a page of uwui's rules, with its reason and what was refused.
