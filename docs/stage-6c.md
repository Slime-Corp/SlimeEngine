# Stage 6c, the editor: what is left

Stage 6c, the editor, paused on 2026-11-06 once M6c.Q2e was done, for Stage 6d
([ADR-0190](adr/0190-uwuis-requirements.md),
[ADR-0194](adr/0194-stage-6d-uwui-leaving-the-engine.md)). Its other milestones run beside
[Stage 7](stage-7.md), each when what it needs is there
([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)). Its plan stays here whole. The checks by hand that its
milestones wait for are in [`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner).

## Where it stood

- Stage 6c, the editor, to be released as 0.7 ([ADR-0155](adr/0155-the-editors-design.md)),
  Stage 6d with it; paused since 2026-11-06, uwui now the owner's main project
  ([ADR-0190](adr/0190-uwuis-requirements.md)).
- Done: M6c.0, M6c.1a, M6c.1b, M6c.2a, M6c.2b, M6c.2c, M6c.3a, M6c.3b, M6c.3c, M6c.4a, M6c.4b,
  M6c.4c, M6c.4d, M6c.5a, M6c.5b, M6c.5c, M6c.5d, M6c.5e, M6c.Q1, M6c.N, M6c.Q2a, M6c.Q2b,
  M6c.Q2c, M6c.Q2d and M6c.Q2e.
- Checkpoint A: done on Linux; on Windows, but for what waits for the owner's PC ([H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)).
- Left: the rest of the [quality milestones](#the-quality-milestones)
  ([ADR-0175](adr/0175-the-quality-bar.md)),
  [M6c.Q2f](#m6cq2f--the-editor-at-the-displays-rate), M6c.Q3 and M6c.Q4;
  [M6c.L](#m6cl--the-editors-look), the editor's look; [M6c.5f](#m6c5f--the-inspector), the inspector; M6c.6a2b, M6c.6a3, M6c.M,
  M6c.6b, M6c.7, Checkpoint B, M6c.8,
  M6c.Q5, the stage's audit, and M6c.9. Those that draw panels keep this order.
- What each milestone left waits for ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)):
  - M6c.6a and M6c.M are of [Stage 7's foundations](stage-7.md#the-order), a track of their own, their
    changes to `slime-editor` agreed with Track A first;
  - M6c.Q3 and M6c.Q4 draw no new panel, and run beside Stage 7's systems;
  - M6c.L, M6c.5f, M6c.6b, M6c.7 and M6c.8 draw panels: they wait for the editor's port onto uwui, which
    comes once Pluto runs on it on the desktop, on Android and on the web
    ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md));
  - the editor's look is not carried over as it is, and stays in the engine
    ([ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)). The owner chose the new
    one on 2026-12-25, from [mock-ups](mockups/editor/README.md)
    ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)); M6c.L builds it, with the port;
  - M6c.Q2f says at its start whether it waits for that port too.
- After uwui's move *Hunna Wood* leaves this repository, at Stage 6e's first milestone; then `games/open-world`
  is the realistic test game, and its zone, the present one without *Hunna Wood*'s identity, is the
  one that the editor works on ([ADR-0219](adr/0219-test-games-in-place-of-hunna-wood.md)). The
  milestones done below name *Hunna Wood* as it was then.
- Added on 2026-11-07: each step carries its author and time, and M6c.Q4 keeps
  the editor's work through any crash ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).
- Cuts made at a milestone's start, a part cut again at its own start where needed: M6c.1 into 1a
  and 1b; M6c.2 into 2a to 2c; M6c.3 into 3a to 3c; M6c.4 into 4a to 4d; M6c.5 into 5a to 5f;
  M6c.Q2 into Q2a and Q2b; M6c.Q2a into Q2a and Q2c, a hidden game apart
  ([ADR-0185](adr/0185-rest-checked-in-ci.md)); M6c.Q2b into Q2b and Q2d, the first measures after
  Q2c ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)); M6c.Q2d into Q2d and Q2e, time apart
  from resources ([ADR-0189](adr/0189-first-measures-of-time.md)).
- Added on 2026-11-06: M6c.Q2f, the editor at the display's rate; its rule is
  designed with uwui's desktop host, at Stage 6d
  ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).
- M6c.6 is cut in two, M6c.6a and M6c.6b; M6c.6a into 6a1, 6a2 and 6a3, 6a2 into 6a2a and 6a2b, and the merge tool of levels,
  M6c.M, comes after it (2026-12-25).

## Status

| Milestone | Status |
|---|---|
| M6c.0 — Before the stage | Done 2026-10-27, CI green on `bb4552b` |
| M6c.1a — The window and its operations | Done 2026-10-28, [ADR-0156](adr/0156-the-editors-window-and-its-operations.md), CI green on `a20c15c` |
| M6c.1b — Dialogs, the cursor held and the GPU's identity | Done 2026-10-28, [ADR-0157](adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md), CI green on `49620a2` |
| M6c.2a — The viewport and its navigation | Done 2026-10-28, [ADR-0158](adr/0158-the-viewport.md), CI green on `7d51d93` |
| M6c.2b — Picking and the selection | Done 2026-10-28, [ADR-0159](adr/0159-picking-and-the-selection.md), CI green on `00766ea` |
| M6c.2c — A second viewport and Blender's way | Done 2026-10-28, [ADR-0160](adr/0160-two-viewports-and-blenders-way.md), CI green on `271cdd7` |
| M6c.3a — Move with handles | Done 2026-10-28, [ADR-0161](adr/0161-the-open-step-and-the-handles.md), CI green on `55258a9` |
| M6c.3b — Create and arrange | Done 2026-10-28, [ADR-0162](adr/0162-creating-copying-and-arranging.md), CI green on `95b7bbc` |
| M6c.3c — Place prefabs and see the history | Done 2026-10-28, [ADR-0163](adr/0163-placing-prefabs-and-the-history-panel.md), CI green on `b5b350b` |
| M6c.4a — Play the level | Done 2026-10-28, [ADR-0164](adr/0164-play.md), CI green on `dd44fe6` |
| M6c.4b — Edit while playing | Done 2026-10-28, [ADR-0165](adr/0165-editing-while-playing.md), CI green on `ff64197` |
| M6c.4c — Build the game again | Done 2026-10-28, [ADR-0166](adr/0166-building-the-game-again.md), CI green on `b271491` |
| M6c.4d — Measure Play | Done 2026-10-28, CI green on `cb8d694` |
| [Checkpoint A — The owner tries the editor](#checkpoint-a--the-owner-tries-the-editor) | Done on Linux; on Windows, but for what waits for the owner's PC, in [H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines) |
| M6c.5a — The hierarchy | Done 2026-10-29, [ADR-0167](adr/0167-the-hierarchy.md), CI green on `2f78cce` |
| M6c.5b — Rearrange the hierarchy | Done 2026-10-29, [ADR-0168](adr/0168-rearranging-the-hierarchy.md), CI green on `b7952a9` |
| M6c.5c — The eye and the lock | Done 2026-11-04, [ADR-0169](adr/0169-the-eye-and-the-lock.md), CI green on `b2e1c1a` |
| M6c.5d — Regions of tabs | Done 2026-11-04, [ADR-0172](adr/0172-regions-of-tabs.md), CI green on `06faca1` |
| M6c.5e — Layouts kept, floating panels and closed panels | Done 2026-11-05, [ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md), CI green on `9edb2f8` |
| M6c.Q1 — The quality bar written | Done 2026-11-05, [ADR-0175](adr/0175-the-quality-bar.md), CI green on `23d4027` |
| M6c.N — The framework named uwui | Done 2026-11-05, [ADR-0179](adr/0179-the-framework-named-uwui.md), CI green on `0a858f8` |
| M6c.Q2a — Rest, checked in CI | Done 2026-11-05, [ADR-0185](adr/0185-rest-checked-in-ci.md), CI green on `4164455` |
| M6c.Q2b — Counters and ratios in CI | Done 2026-11-05, [ADR-0186](adr/0186-counters-and-ratios-in-ci.md), CI green on `7535915` |
| [M6c.Q2c — A hidden game at rest](#m6cq2c--a-hidden-game-at-rest) | Done 2026-11-05, [ADR-0187](adr/0187-a-hidden-window-at-rest.md), CI green on `5002bf1`; by hand done on Linux, and on Windows in [H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines) |
| [M6c.Q2d — First measures of time](#m6cq2d--first-measures-of-time) | Done 2026-11-06, [ADR-0189](adr/0189-first-measures-of-time.md), [ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md), [ADR-0192](adr/0192-the-budget-of-a-cold-start.md), CI green on `649467c` |
| [M6c.Q2e — First measures of resources](#m6cq2e--first-measures-of-resources) | Done 2026-11-06, [ADR-0193](adr/0193-first-measures-of-resources.md), CI green on `5d9ee34` |
| [M6c.Q2f — The editor at the display's rate](#m6cq2f--the-editor-at-the-displays-rate) | Planned |
| [M6c.Q3 — The hierarchy's search over frames](#m6cq3--the-hierarchys-search-over-frames) | Planned |
| [M6c.Q4 — Fuzzing and crash reports](#m6cq4--fuzzing-and-crash-reports) | Planned |
| [M6c.L — The editor's look](#m6cl--the-editors-look) | Planned |
| [M6c.5f — The inspector](#m6c5f--the-inspector) | Planned |
| [M6c.6 — Levels of several files, and links](#m6c6--levels-of-several-files-and-links) | M6c.6a1 done 2026-12-25, [ADR-0362](adr/0362-levels-of-several-files.md); M6c.6a2a done 2026-12-25, [ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md); M6c.6a2b, M6c.6a3, M6c.M and M6c.6b planned |
| [M6c.7 — Build from a kit](#m6c7--build-from-a-kit) | Planned |
| [Checkpoint B — The exit rehearsal](#checkpoint-b--the-exit-rehearsal) | Planned |
| [M6c.8 — Panels dragged to dock](#m6c8--panels-dragged-to-dock) | Planned |
| [M6c.Q5 — The audit of Stage 6c](#m6cq5--the-audit-of-stage-6c) | Planned |
| [M6c.9 — Windows check, documentation, release 0.7](#m6c9--windows-check-documentation-release-07) | Planned |

## Stage 6c — The editor

Exit criterion ([`ROADMAP.md`](ROADMAP.md#stage-6c--the-editor--07)): a level of the game is
built, saved and reloaded entirely in the editor, with undo and redo on every operation; the editor
uses no private engine API. Released as 0.7 ([ADR-0131](adr/0131-stage-6b-and-stage-6c.md)).

[ADR-0155](adr/0155-the-editors-design.md) records the owner's decisions of 2026-10-27: the
editor's design, the milestones, their order, the two checkpoints, one release and the
dependencies. Each milestone delivers what ADR-0155 decides for it, and:

- records the design of a part in a new ADR, which amends ADR-0155 where it changes it;
- adds a dependency only when it first uses it, and checks what it adds to CI's build;
- ends with an agent's session in `scripts/check.sh`, in a headless Yuna when windowed, and image
  tests of the panels it adds;
- measures the budgets of the [quality bar](ROADMAP.md#4-quality-bar) that it touches, and records
  how long CI's jobs take in [`measurements.md`](measurements.md), each within its limit of 20
  minutes, and the times of compiling;
- compares the editor's figures that it touches with those of Unreal, Unity, Godot and Blender on
  the same level, which Stage 6e measures first; the lead asked of them is the quality bar's
  ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md));
- may be cut in two at its start.

Out of scope: panels in windows of their own (one window per process); a highlight that follows
the pointer; the world updated in place keeping a game's handles (Stage 8); files dropped on
Wayland, and placed where they fall, which wait for winit 0.31 (a milestone of its own, not holding
0.7 back); named layouts and the view's modes (Stage 7,
[ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)); a
start page or a manager of projects; modal keys G, R and S; a wireframe of the whole scene; a fix
of [ADR-0041](adr/0041-render-graph.md)'s stall, unless the owner brings it in; editors of
materials, animation, effects and sound (Stage 11); a game's own editing tools (Stage 8); story
layers (Stage 9b); cells and streaming (Stage 10a).

Open risks (ADR-0155's context gives their figures):

- ADR-0041's stall makes a view drawn again cost milliseconds of CPU without resizable BAR, on the
  owner's machine too; the editor and the game at once, and Windows, are not measured.
- On Windows, a running executable may block Play's link of the game.
- Not measured: the outline and the handles at 3840 × 2160 with many entities selected; thumbnails
  of thousands of meshes; docking's drags.
- The stage's size: ADR-0155's study counted 31 000 to 39 000 lines of Rust with their tests.
- winit 0.31, in beta for months, and `accesskit_winit`'s release for it.


### Checkpoint A — The owner tries the editor

- **What.** The owner, for about an hour, on Linux and in the Windows virtual machine: flies
  through the zone, selects, rearranges it and plays it; the raw motion, the cursor held, the
  game's child process and the system's firewall, the dialogs.
- **Result.** A list of frictions, and this plan adjusted.
- **Linux, 2026-10-29.** All worked. Flying was slow: it now starts at a speed that suits the
  level, kept per level and shown in the status bar. No cut; "keep this value" moved to M6c.5f.
- **Windows.** Its steps made on hosted machines on 2026-12-24 and 25 ([H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)); the raw motion, the cursor
  held, the system's firewall and how it feels wait for the owner's
  [Windows PC](PLAN.md#checks-by-hand-waiting-for-the-owner).

### The quality milestones

The owner decided on 2026-11-05 the engine's budgets and how they are checked
([ADR-0175](adr/0175-the-quality-bar.md), [ADR-0176](adr/0176-fuzzing-and-crash-reports.md),
[ADR-0177](adr/0177-audits-and-releases.md)), and placed these milestones before M6c.5f, the
stage's audit before M6c.9. Their figures live in the
[quality bar](ROADMAP.md#4-quality-bar).

### M6c.Q2a — Rest, checked in CI

- **Goal.** The editor, its floating panels, and a game paused draw nothing and wake themselves
  not at all, and CI keeps them so.
- **Crates.** `slime-app`, `slime-mcp`, `hunnawood`; `scripts/check.sh`.
- **Delivers.** As [ADR-0185](adr/0185-rest-checked-in-ci.md) decides: a check in a headless
  Weston that runs the editor idle, a panel floating, and the game paused, and finds no own
  wake-up of any thread over 10 s, from `/proc/<pid>/task/<tid>/status`; the editor's check of at
  most 2 frames brought to none; a game's frames set on demand while it runs, as Hunna Wood does
  while paused; what wakes for nothing, fixed.
- **Done when.** The check fails on a program made to wake itself, and passes on the editor and the
  game; CI is green, each job within 20 minutes.
- **How to test.** `cargo test -p slime-mcp --test rest`; `scripts/check.sh windowed` and
  `scripts/check.sh game`.
- **Measured.** Rest; the jobs that run the check.

### M6c.Q2b — Counters and ratios in CI

- **Goal.** CI keeps every budget that counters and ratios of times can hold, and the editor's
  interface is measured.
- **Crates.** `slime-benches`, `uwui`, `slime-editor`, `hunnawood-editor`; `scripts/check.sh`.
- **Delivers.** As [ADR-0186](adr/0186-counters-and-ratios-in-ci.md) decides: the editor's whole
  window run offscreen (`slime_editor::Offscreen`), and its benchmarks on the zone and at 10 000
  and 100 000 entities, judged by hand against the budget of the editor's interface; their
  counters, elements, elements visited, items drawn and allocations of a frame standing still, and
  the ratio of the interface's cost at 100 000 entities to at 10 000, within its budget, in CI; the steady counters of the existing
  benchmarks in CI, from `benches/counters.txt`; the CPU benchmarks on 4 cores.
- **Done when.** A counter doubled fails CI; CI is green, each job within 20 minutes.
- **How to test.** `cargo test -p slime-benches -p uwui -p slime-editor`;
  `cargo run -p slime-benches -- --counters`; `scripts/check.sh game`.
- **Measured.** The editor's interface; the CPU benchmarks on 4 cores; the jobs that run the
  counters ([`measurements.md`](measurements.md#m6cq2b-ryzen-7-5800x-and-rx-6900-xt)).

### M6c.Q2c — A hidden game at rest

- **Goal.** A game hidden draws nothing and wakes itself not at all, and CI keeps it so.
- **Crates.** `slime-platform`, `slime-app`, `slime-mcp`; `scripts/check.sh`.
- **Delivers.** As [ADR-0185](adr/0185-rest-checked-in-ci.md) decides: on Wayland, frames drawn
  on the compositor's signal (`pre_present_notify`), the loop waking on no schedule of its own
  while it waits for one; on Windows, a minimized window drawing nothing; a way to hide the game in
  a headless Weston without an input injected; the check of rest run on the game hidden; ADR-0021's
  pacing measured again while visible.
- **Done when.** The check passes on the game hidden, and fails on it with the old pacing; CI is
  green, each job within 20 minutes.
- **How to test.** `scripts/check.sh game`.
- **Measured.** Rest of a hidden game; the frames' pacing while visible, against ADR-0021's
  ([`measurements.md`](measurements.md#m6cq2c-ryzen-7-5800x)).
- **By hand.** A hidden game on the owner's compositor, and minimized in the Windows virtual
  machine. Done on 2026-11-05 on the owner's compositor: *Hunna Wood* hidden, none of its threads
  switching in 10 s, and the frames' pacing on the owner's display that of ADR-0021
  ([`measurements.md`](measurements.md#m6cq2c-ryzen-7-5800x)); minimized on Windows,
  on a hosted machine on 2026-12-24: no time on the processor ([H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)).

### M6c.Q2d — First measures of time

- **Goal.** The budgets of a start and of input to present each have a first figure, and variable
  refresh rates are stated supported or not.
- **Crates.** `slime-app`, `slime-editor`, `uwui`, `hunnawood`; `flake.nix`, `scripts/`.
- **Delivers.** As [ADR-0189](adr/0189-first-measures-of-time.md) decides, cut from M6c.Q2b by
  [ADR-0186](adr/0186-counters-and-ratios-in-ci.md): `slime_app::since_start`; the first image
  presented logged by every windowed run, the level drawn whole by the editor and the zone drawn by
  Hunna Wood; the editor's `--frames`; input to present in the trace, read by
  `scripts/frame-pacing.py`; `scripts/start-times.sh`; `scripts/input-to-present.sh`, a person's
  input given in a headless sway by `wlrctl` ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)); `hyperfine`, sway and `wlrctl` in the development
  shell, `dependencies.md` and `CONTRIBUTING.md`; first measures of the warm start, the read of the
  system's fonts included, of a level opened, a game to control and input to present; variable
  refresh rates checked against [ADR-0021](adr/0021-frame-pacing.md)'s pacing as M6c.Q2c leaves it;
  figures decided by the owner for a level opened, a game to control and a cold start.
- **Done when.** The start and input to present have a figure measured, or say why not; CI is
  green, each job within 20 minutes.
- **How to test.** `cargo test -p slime-app -p slime-editor`; `scripts/check.sh windowed`;
  `scripts/start-times.sh [--gpu]`; `scripts/input-to-present.sh [--gpu]`;
  `scripts/frame-pacing.py <trace.json>`.
- **Measured.** Starts, warm, and input to present, on the RX 6900 XT; variable refresh rates on the
  owner's displays ([`measurements.md`](measurements.md#m6cq2d-ryzen-7-5800x-and-rx-6900-xt)).
- **By hand.** Variable refresh rates on the owner's displays, done on 2026-11-06: ADR-0021's
  pacing unchanged with adaptive sync, at 60 frames a second, which divides the refresh, so not yet
  judged (M6c.Q2f); cold starts, measured by the owner the same day
  ([ADR-0192](adr/0192-the-budget-of-a-cold-start.md)).

### M6c.Q2e — First measures of resources

- **Goal.** The budgets of memory and power each have a first figure, or say why not.
- **Crates.** `slime-mcp`; `flake.nix`, `scripts/`.
- **Delivers.** As [ADR-0175](adr/0175-the-quality-bar.md) decides, cut from M6c.Q2d by
  [ADR-0189](adr/0189-first-measures-of-time.md), and as
  [ADR-0193](adr/0193-first-measures-of-resources.md) measures them: first measures of memory over
  100 undos and redos and 10 runs of Play, of the editor's memory and video memory on the zone, and
  of the GPU's power at rest and of a game capped at 60 frames a second, by
  `crates/slime-mcp/tests/resources.rs` and `scripts/resources.sh`; `heaptrack` in the development
  shell, `dependencies.md` and `CONTRIBUTING.md`; figures decided by the owner for the editor's
  memory and video memory and a game's power.
- **Done when.** Memory and power have a figure measured, or say why not; CI is green, each job
  within 20 minutes.
- **How to test.** `scripts/resources.sh --gpu` and `scripts/resources.sh --gpu --heaptrack`, on a
  machine at rest; `scripts/check.sh headless`, which lints the measure.
- **Measured.** Memory, video memory and power, on the RX 6900 XT
  ([`measurements.md`](measurements.md#m6cq2e-ryzen-7-5800x-and-rx-6900-xt)).
- **By hand.** The GPU's power on the owner's machine, the desktop at rest, done on 2026-11-06 in a
  headless Weston beside it.

### M6c.Q2f — The editor at the display's rate

Once uwui's desktop host follows the rule
([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).

- **Goal.** The editor's input to present stays within one frame of 4.17 ms in motion, on a display
  at 240 Hz, and no image is drawn that the display does not show.
- **Crates.** Those that run the editor's frames when the milestone starts, the editor moved onto uwui
  ([ADR-0190](adr/0190-uwuis-requirements.md)).
- **Delivers.** The rule that the ADR of uwui's desktop host decides at Stage 6d, which amends
  [ADR-0021](adr/0021-frame-pacing.md), applied to the editor: its frames at the display's rate, on
  Wayland by the compositor's signal, on Windows and X11 by the refresh rate of the display that
  holds the window.
- **Done when.** The editor's input to present in motion is within its budget in a headless sway at
  240 Hz, its frames follow a display at 60 Hz, variable refresh rates are stated supported or not
  at a rate that does not divide the display's refresh, and it rests as before; CI is green, each
  job within 20 minutes.
- **How to test.** `scripts/input-to-present.sh --gpu`; `scripts/check.sh windowed`.
- **Measured.** Input to present, the frames' pacing at 60 and 240 Hz, rest; input to present and
  rest against the rivals' editors.
- **By hand.** Variable refresh rates on the owner's displays; the editor's rate on a
  Windows PC.
- **Debt settled.** A page of the editor's journal read on the editor's thread, which a slow disk
  may let take a frame ([`debt.md`](debt.md)).

### M6c.Q3 — The hierarchy's search over frames

- **Goal.** A search of a hierarchy of 100 000 entities keeps the editor's interface within its
  budget.
- **Crates.** `slime-editor`.
- **Delivers.** The search spread over frames, its rows shown as they are found, a new search
  ending the one that runs; `editor.hierarchy.100k` measures each frame of a search.
- **Done when.** No frame of a search at 100 000 entities passes the interface's budget on the
  Ryzen 7 5800X; a search spread finds what a search at once finds; CI is green.
- **How to test.** `cargo test -p slime-editor`;
  `cargo run --release -p slime-benches -- editor.hierarchy.100k`.
- **Measured.** The editor's interface during a search.
- **Debt settled.** The search run over the whole world at once ("The hierarchy").

### M6c.Q4 — Fuzzing and crash reports

- **Goal.** The readers of files are fuzzed every week; a crash leaves a report that the user can
  attach to an issue, and loses no work.
- **Crates.** A `fuzz/` package outside the workspace; the programs' start; `slime-editor`'s
  journal.
- **Delivers.** As [ADR-0176](adr/0176-fuzzing-and-crash-reports.md) decides, and
  [ADR-0215](adr/0215-the-engine-measured-against-the-market.md) widens: a target for each reader
  of untrusted files, `nix develop .#fuzz`, a few minutes each in CI's weekly run, crashing inputs
  kept and replayed by `cargo test`; the crash report, pointed to at the next start; each bug found
  fixed with its test. The hours of use counted; crashes that are not panics caught too; each step
  carrying its author, a person or an agent, and its time
  ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)); the journal synced to the disk, and
  read past a torn write at its end. Reports stay on the machine, and testers send theirs by hand;
  their sending by the user's choice comes at 0.14.
- **Done when.** Each target ran in CI's weekly run; a program made to panic, and one made to crash
  otherwise, writes its report, and points to it at its next start; a test in CI kills the editor
  at random while it edits and finds no work lost; a journal cut in the middle of an entry opens
  with every whole step; CI is green.
- **How to test.** `nix develop .#fuzz -c cargo fuzz run <target>`; `cargo test --workspace`.
- **Measured.** The weekly run's jobs; the hours of use without a crash, against the quality bar's
  budget.
- **Debt settled.** An editor's journal that grows across recoveries, and read whole as a level
  opens ([`debt.md`](debt.md)).

### M6c.L — The editor's look

- **Goal.** The editor looks and is arranged as its [mock-ups](mockups/editor/README.md) show, for what
  0.7 holds ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).
- **When.** With the editor's port onto uwui, so that no panel is drawn twice; before M6c.5f.
- **Crates.** The engine's crate of the editor's look, which M6d.11 makes; `slime-editor`; `uwui`, for what
  it holds by then, and its dock.
- **Delivers.** The three themes and the two densities, their values taken from the mock-ups' `look/values.css`
  and each part's own lengths from `look/look.css` into theme files, the only place that holds them from then
  on; tokens of its own for what lies over the view; the rules of the parts, for the parts that
  the editor has; the window's bar, with Play, its menus and the status line; tiles closed and opened whole,
  by a cross, a key, a button of the bar, or a border dragged shut, a map of the tiles; the view's axes in
  its corner; what is empty, waits or fails; the tile that has the keys told from the others. In the dock,
  sides that keep a length, a default with an arrangement for each width, and the layout file's next version,
  which holds what Stage 7's named layouts need. The bar that the window and the editor share
  ([ADR-0376](adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md)), if uwui has it by then; two bars otherwise.
- **Leaves.** Sizes that move, until uwui has them: a tile opens at once. Fields without an edge, a debt
  accepted ([`debt.md`](debt.md)).
- **Done when.** Each theme's contrasts are checked in CI, the pairs of the mock-ups' `tools/contrast.py`;
  image tests of the window in the three themes and the two densities; an agent closes and opens a tile; the
  editor at rest draws nothing, and its interface keeps its budget; CI is green.
- **How to test.** `cargo test -p slime-editor`; its session in `scripts/check.sh`.
- **By hand.** The owner, in front of the editor and the mock-ups, at 3840 × 2160.
- **Measured.** The interface's CPU and GPU time, before and after.

### M6c.5f — The inspector

- **Goal.** The user changes the components of what is selected in an inspector, and keeps a value
  of the running game.
- **Crates.** `slime-devui`, `slime-editor`.
- **Delivers.** `slime-devui`'s builder of an entity's components made public, and the inspector
  on it: components added and removed; several entities selected, a mixed value shown as "—", a
  check box's third state; overrides marked by a dot and a bold label, Revert and Apply for each
  field, in its label's menu ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)); driven fields read-only; the interim world panel retired. "Keep this value", placed here by
  the owner on 2026-10-29: a value read in the game that Play runs made a step of the level; its
  design decides what a step keeps, a field's value, a component's or an entity's.
- **Done when.** An agent reverts an override and keeps a value of the running game; image tests of
  the inspector; CI is green.
- **How to test.** `cargo test -p slime-devui -p slime-editor`.
- **By hand.** The inspector, read by Orca on Linux and by Narrator on a Windows PC.
- **Debt settled.** A check box without a third state; an entity that a run created, wrote into its
  level and destroyed coming back
  ([ADR-0124](adr/0124-driven-components-keys-and-created-entities-in-levels.md)), which a value
  that the editor keeps settles.

### M6c.6 — Levels of several files, and links

- **Goal.** A level is made of several files, which the editor writes together, and an entity
  refers to entities of other files.
- **Crates.** `slime-world`, `slime-serialize`, `slime-reflect`, `slime-cook`, `slime-devui`,
  `slime-editor`; `.gitattributes`; the examples' yard and `games/open-world`'s zone.
- **Delivers.** As [ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md) decides too, in
  two parts, each a milestone; the first part's ADR amends
  [ADR-0091](adr/0091-scene-documents-and-placements.md) for the layout.
  - *M6c.6a, levels of several files*, cut in three at its start, each part of use alone, by
    [ADR-0362](adr/0362-levels-of-several-files.md), which holds the layout and the owner's choices.
    Its two risks were tried first and hold.
    - *M6c.6a1, the format.* The layout of scene files, whole: the level's parts, one block for an
      entity, versions and former identities in it. A level cut by hand is read, cooked, played,
      saved and written back; the files of layout 1 are read, and converted when asked; the yard and
      the zone are. The editor opens a level of one file, and refuses the others as they are.
    - *M6c.6a2, the editor on several files*, cut in two at its start by
      [ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md), which holds the save and the owner's choices.
      - *M6c.6a2a, a level opened whole.* A level of several files is opened, changed and saved: a
        file made for it, an entity moved from one to another, a step across files, undone, proposed
        by an agent and played as any step. A save writes the files that changed, all or none,
        through a record beside the level; the journal holds a text for each file. A comment follows
        its entity to another file. A part opened alone is refused, its level named.
      - *M6c.6a2b, some of its files.* The whole level is shown, and the files not opened are locked:
        nothing in them changes, and they are never written. The file that new entities go to. A part
        opened with its level. The conversion of an earlier layout proposed at opening. Some files
        written alone, refused when it would cut a move, the missing file named.
    - *M6c.6a3, what the editor does not know.* A level holding a component or a field that the
      program does not know opens, its text written back byte for byte. A reference or a parent into
      what is missing is kept as text, and written back, rather than emptied. A check before writing
      that the placements of a changed prefab still spawn. Prefabs changed on disk followed; a prefab
      opened in context. The layout may change until this part ends.
      How what is not known is kept is written down apart from the editor and from its text: Stage 7's
      saves, compact and no longer text, keep it whole and write it back too, by the same means
      (decided on 2026-12-25; [M7.0c](stage-7.md#m70c--the-contracts-decided)).
  - *M6c.M, the merge tool of levels*, just after M6c.6a: two people's or agents' edits of one level
    merged by entity and component rather than by line, as a merge driver that Git runs. It answers
    what text cannot: two entities added at one place, whose like lines Git keeps once.
  - *M6c.6b, links.* `EntityRef`, and its picker in the inspector: an eyedropper in the viewport, a
    drag from the hierarchy, and a search over the parts loaded or not; a prefab made of a
    selection; Apply to prefab.
- **Done when, M6c.6a1.** `slime-world`'s round trips on levels of several files; one edit changes one
  hunk of a file; a save made before a change of identity loads after it; the yard and the zone
  converted, and played; CI is green.
- **Done when, M6c.6a2a.** Tests of the core's steps across files; a failure injected between two
  renames leaves the files as they were, or names those that wait; an agent splits the yard into
  parts; CI is green.
- **Done when, M6c.6a2b.** A step that reaches a locked file is refused, the file named, and no save
  writes one; an entity made goes to the file chosen; CI is green.
- **Done when, M6c.6a3.** A level with an unknown component opened, changed and written back with that
  component's text unchanged; CI is green.
- **Done when, M6c.M.** Two edits of one part merged, those that conflict named by entity and
  component; CI is green.
- **Done when, M6c.6b.** An agent links an entity across two parts of the yard; Play's time to control measured again in a debug
  build on a level of 100 000 entities in parts, to say whether the editor's writing or the game's
  spawning needs work, as the owner chose on 2026-10-29; CI is green.
- **How to test.** `cargo test -p slime-world -p slime-serialize -p slime-editor`; the MCP server's
  session tests.
- **By hand.** The owner moves an entity from one part of the zone to another, and links two parts.
- **Debt settled.** By M6c.6a1, G31, G42, G43 and G45; the parents and the order of a placement's
  entities, which stay their prefab's. By M6c.6a3, the editor not following the prefabs that change
  on disk, and what a world loses of references into what is missing.

### M6c.7 — Build from a kit

- **Goal.** The user builds a level from a kit of prefabs found in an asset browser, cooked by the
  editor as its sources change, and `games/open-world`'s zone is made so.
- **Crates.** `slime-editor`, `slime-cook`, `slime-assets`, `slime-render`, `uwui-render`,
  `slime-platform`; `games/open-world`, its zone's Blender script, its tests and its save fixture.
- **Delivers.**
  - The asset browser: an index of the cooker's manifest and a scan of the sources, by folder and
    kind, with a search.
  - Thumbnails: a texture's small level of its KTX2, a mesh or a prefab drawn offscreen, a few a
    frame and only for the tiles that show, encoded as PNG with `Compression::Fast`, cached in the
    user's cache directory under the cooked file's name.
  - Assets dragged into a viewport; stamp mode, which may be cut; New level.
  - Cooking in the editor's process, at the background priority, with its progress, once two cooks
    in one process no longer share their temporary files (G49).
  - The tools' watch told of changes by notify 8.2.1, once polling's cost is measured on Windows;
    a scan again when its queue overflows; polling as its fallback.
  - Files dropped on Windows and X11 imported; the interface's images asked of the asset cache.
  - The zone's kit: its Blender script exports pieces of terrain and one prefab per variant of
    tree, rock and prop, with its collider; an agent converts the scatter into placements once,
    through the editor's operations; the zone's tests on the kit, and a new save fixture, which
    [ADR-0100](adr/0100-updates-of-shipped-games.md) allows before the game's first release, said
    in the game's README.
  - In [`debt.md`](debt.md): winit's drag and drop makes Windows' main thread a single-threaded COM
    apartment, which Stage 7's audio must not start as a multi-threaded one.
- **Done when.** Thumbnails found in the cache after a restart; tests of the watch: a file written,
  renamed and removed, and a queue that overflowed; an agent places an asset by its ID and cooks;
  the zone's tests pass on the kit, with the new fixture; CI is green.
- **How to test.** `cargo test -p slime-editor -p slime-cook -p slime-assets`;
  `scripts/fetch-assets.sh`;
  the zone's Blender script and the game's ignored tests, as `games/open-world`'s README gives
  them.
- **By hand.** The browser, its thumbnails and stamping, on Linux; G20, in
  [the list](PLAN.md#checks-by-hand-waiting-for-the-owner).
- **Debt settled.** G16, G20 with the owner's check, G23, G49 to G53 and G56; the interface's images
  given by the program.

### Checkpoint B — The exit rehearsal

- **What.** The owner, on Linux, then on a Windows PC: erases the campfire clearing
  of `games/open-world`'s zone, builds it again by hand in the editor, plays it, writes it, opens it
  again, and undoes and redoes through it all.
- **Result.** The exit criterion met, or what keeps it from being met.

### M6c.8 — Panels dragged to dock

- **Goal.** The user drags panels and tabs to arrange the editor. If the stage runs long, the
  milestone moves to Stage 11, with an amendment of ADR-0131 and the roadmap, the regions of M6c.5d
  and the layouts of M6c.5e serving meanwhile.
- **Crates.** `uwui`, `slime-editor`.
- **Delivers.** Zones to drop a panel or a tab on, shown as it is dragged; tabs reordered and moved
  by drags, and a button of their own that closes them; floating panels docked again by a drag; a
  least size for each panel. M6c.5e delivered the rest that this milestone once listed
  ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).
- **Done when.** `uwui`'s tests of the drops' rules; an agent drops a panel on a zone as a drag
  would; CI is green.
- **How to test.** `cargo test -p uwui -p slime-editor`.
- **By hand.** Panels docked by drag on the owner's Linux desktop, and on Windows on a hosted machine.
- **Debt settled.** Tabs without a button that closes them, nor dragged; two panels without a least
  size; a floating panel that docks by "Move to" alone.

### M6c.Q5 — The audit of Stage 6c

- **Goal.** The whole engine examined in every dimension before 0.7.
- **Delivers.** As ADR-0177 decides: the scope, its dimensions and its commit written; a reviewing
  agent for each dimension; each finding verified, ranked, and put to the owner; every budget
  measured again; `cargo-mutants` in the development shell, `dependencies.md` and
  `CONTRIBUTING.md`; the record, `docs/audits/<date>-stage-6c.md`; the fixes done, or planned in
  [`debt.md`](debt.md).
- **Done when.** The record is written; the fixes that the owner chose are done; CI is green.
- **How to test.** `cargo mutants` over the crates that the audit names; `scripts/check.sh`.
- **Measured.** Every budget of the quality bar.

### M6c.9 — Windows check, documentation, release 0.7

- **Goal.** Stage 6c is done, checked on Windows, and released as 0.7.
- **Delivers.** The owner's check, on a Windows PC, of the programs that CI builds,
  with the checks that wait in [the list](PLAN.md#checks-by-hand-waiting-for-the-owner) if the owner makes
  them then; the documents reread as a newcomer would read them; `CHANGELOG.md`'s section of 0.7;
  the release's checklist of [ADR-0177](adr/0177-audits-and-releases.md), which
  [Releasing](../CONTRIBUTING.md#releasing) gains: the update from 0.6 tested, the debug symbols
  kept, a run on each platform; the dependencies and `flake.lock` updated, each in a commit of its
  own; the release, as Releasing says; Stage 6c moved to [`history.md`](history.md);
  Stage 7 planned with the owner.
- **Done when.** The owner ran `games/open-world`'s editor on Windows; the documents are reread and
  corrected; CI is green on the release commit; the tag and the GitHub release exist, with the
  Windows programs.
- **By hand.** On a hosted Windows machine: `games/open-world`'s editor, its dialogs, its
  viewport, Play, and the asset browser.

### What the exit needs at minimum

If the stage must be cut, the exit needs M6c.1 to M6c.3, M6c.5 and M6c.6, with prefabs placed from
a list. It can do without panels docked by drag (M6c.8), thumbnails (a list of names serving),
stamp mode, several viewports, a view of the running game and "keep this value", the notify watch,
and modal keys. Play ([ADR-0110](adr/0110-how-the-editor-runs-a-games-code.md)) and the layout of
files ([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md)) belong to the stage by
decision, not by the exit. What is cut is decided at
[Checkpoint A](#checkpoint-a--the-owner-tries-the-editor), which cut nothing on Linux.
