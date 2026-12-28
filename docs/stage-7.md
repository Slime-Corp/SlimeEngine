# Stage 7, the runtime's systems

This file holds Stage 7's plan: its order, its rules and each milestone in full.
[`PLAN.md`](PLAN.md) holds its status beside the other tracks'. The stage's goal, contents and exit
are the [roadmap's](ROADMAP.md#stage-7--runtime-systems--08). When the stage ends, its summary goes
to [`history.md`](history.md) and this file is removed; its text stays in git.

## Where it stands

- Opened on 2026-12-24, as Track D, beside Stage 6d and then beside uwui's stages
  ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).
- Its decisions: the games that lead it and the minutes of play
  ([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md));
  characters and their performances
  ([ADR-0347](adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md));
  the level of each system ([ADR-0348](adr/0348-the-engine-its-official-modules-and-the-game.md)); what
  each system brings with it
  ([ADR-0349](adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md));
  what the genres ask ([ADR-0350](adr/0350-what-the-genres-ask-written-into-the-roadmap.md)).
- The minutes of play are written ([`minutes-of-play.md`](minutes-of-play.md)); the eight needs that
  no stage served are placed
  ([ADR-0352](adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md)).
- An asset kind is made in one place: [M7.1](#m71--an-asset-kind-in-one-place).
- The trial is done, on code thrown away: [M7.0b](#m70b--the-trial).
- The contracts are decided, the stage is cut: [M7.0c](#m70c--the-contracts-decided).
- Beside it, a track of its own, [levels of several files](stage-6c.md#m6c6--levels-of-several-files-and-links),
  whose first part, M6c.6a1, is done.
- The simulation's host is a crate of its own: [M7.2a](#m72a--the-simulations-host-apart).
- A game's steps, and commands between two of them, alone change its world:
  [M7.2b1](#m72b1--steps-and-commands-alone-change-the-world).
- M6d.10a2 is done since 2026-12-27, before M7.2b2, M7.2b3 and M7.3 began: they follow uwui's move, by
  [the order](#the-order).
- Next, beside the move: [M7.5a to M7.5d](#the-new-crates-during-uwuis-move), the crate of the engine's
  mathematics first, alone; then [M7.2b2](#m72b2--the-same-bits-on-every-system).

## The order

| Step | Milestones | May begin |
|---|---|---|
| The design | [M7.0a](#m70a--the-minutes-of-play), [M7.0b](#m70b--the-trial), [M7.0c](#m70c--the-contracts-decided) | now, in this order |
| The foundations | [M7.1](#m71--an-asset-kind-in-one-place); [M6c.6a](stage-6c.md#m6c6--levels-of-several-files-and-links), levels of several files | now, beside the design, one at a time |
| The host | [M7.2a](#m72a--the-simulations-host-apart), then [M7.2b1 to M7.2b3](#m72b1--steps-and-commands-alone-change-the-world) | after M7.0c, [M6d.9a3b](stage-6d.md#m6d9a3b--rights-and-previews-before-applying) and [F1](stage-6d.md#f1--images-that-never-queue-up); if it is not merged when [M6d.10a2](stage-6d.md#m6d10a--what-the-move-needs) is ready, M6d.10a2 goes first and it follows the move, but M7.2b1, which M6d.11 waits for |
| Agents compare | [M7.3](#m73--what-agents-compare-and-find) | after [M6d.9b](stage-6d.md#m6d9b--actions-declared-once); before M6d.10a2, or after the move |
| The first new crates | [M7.5a to M7.5d](#the-new-crates-during-uwuis-move), side by side | from M6d.10a2 to M6d.12, on their branch, nothing merged |
| The systems | [M7.4](#m74--gamesopen-world-in-hunna-woods-place), then [M7.6 to M7.11](#what-follows-cut-when-it-begins) | after uwui's move, M6d.11 and M6d.12 |
| What draws an interface, and the end | [M7.12 to M7.17](#the-last-part) | panels after the editor's port onto uwui, games' interfaces after uwui's Stage 2 |

**Changed by the owner on 2026-12-28,** and right over the table where the two differ: after uwui's move and its audit, K1, M7.4, M7.2b2, M7.2b3, then M7.3 and M7.6;
[O1 and O2](stage-6d.md#o1--the-editors-state-each-part-with-one-owner) beside them. M7.5a to M7.5d may still advance during the move, on their branches.

M7.0c cut the stage: what comes first is written whole, the rest is cut when it begins
([ADR-0373](adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md)). In the host's row, a
part not merged when M6d.10a2 is ready follows the move, but M7.2b1: M6d.11 waits for it
([ADR-0378](adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md)).

## Rules of the track

- It writes to a track's session before it touches a crate of that track: Track A works in
  `slime-app`, `slime-channel`, `slime-editor` and `slime-mcp`; Track B in `slime-app` and
  `slime-platform`.
- Its timed measures run while no other session measures or builds.
- The trial of M7.0b is never merged. Its figures are kept in [`measurements.md`](measurements.md).
- The dependencies of a trial stay on its branch; one that is kept is put to the owner with its ADR.
- A file from the web, a model or a recording among them, is downloaded with the owner's go.
- Each milestone ends with the definition of done in [`AGENTS.md`](../AGENTS.md#definition-of-done).

## The design

### M7.0a — The minutes of play

- **Done** on 2026-12-24.
- **Goal.** What each kind of game asks of the engine is written as one minute of its play, so that
  a contract that forgets a need is seen before any code. Builds nothing.
- **Crates.** None.
- **Delivers.** `docs/minutes-of-play.md`: one minute for each profile of the
  [roadmap](ROADMAP.md#1-vision), each in the same form:
  - what runs, how often, and how many of each;
  - what the player presses, and how late an answer may come;
  - what is saved, what is replayed, and what is taken back;
  - what is drawn and heard;
  - what other machines must know.

  Then one table: each question of ADR-0345 against each profile, with what the profile asks of it.
  What no stage of the roadmap serves goes to the owner. `AGENTS.md`'s list of documents gains the
  file.
- **Done when.** Every profile has its minute; no minute names a game; the table has no empty cell;
  a reviewer who has not seen how they were written looks for what three of them forget, and what
  they find is added; `scripts/check.sh docs` passes.
- **How to test.** `scripts/check.sh docs`; the reviewer's list, in the milestone's report.

### M7.0b — The trial

- **Goal.** The questions that reading cannot settle are answered by figures, on code thrown away.
- **Crates.** None kept. A branch of its own, never merged.
- **Delivers.** On one small world, on the owner's machine:
  - a car written for the trial, its tyres computed at 1 000 steps a second, on the static track of a
    physics library, the rest of the world at its usual rate; then the same car in a second, faster
    world of the library;
  - a body of jointed parts that follows a clip, is struck, and rises: animation that moves bodies
    within the step;
  - the world copied, restored, and run again over several steps within one frame, after a body was
    added since the copy;
  - what [the minutes of play](minutes-of-play.md#what-the-questions-leave-out) found missing here: a
    body whose time runs at a fifth of its neighbours', struck by a fast one, both held for some steps;
    another struck upwards and kept in the air by a pull of its own; one body put back and run again
    alone, the others where they stood at each step; loose bodies for the image alone, out of the world
    that is copied, against the same walls; a step, the copy and the restore again on a world of ~8 MB
    and on one of a million things, larger than the processor's cache;
  - the same runs on Rapier and on Jolt, on the cases that the
    [roadmap](ROADMAP.md#stage-7--runtime-systems--08) lists: free flight, walking inside a moving
    vehicle, 2D, positions in double precision;
  - one system run on every core, against the same on one thread.
- **Done when.** Each limit, for a step, a copy, a restore and eight steps run again, was written
  from the minutes of play before the runs; each question has its figure and its answer, yes or no:
  the world's hash is the same on one thread and on every core, at 40 and at 240 frames a second,
  and after a restore, or the trial says for which library and which case it is not.
- **How to test.** The trial's own runs, each repeated, their commands in the report.
- **Measured.** The time of a step, of a copy, of a restore and of eight steps run again; the car's cost
  at each rate; the memory of a copy. On the measuring machine, and pinned to 4 cores of it, checked
  through [its calibration](measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d)
  ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md),
  [`debt.md`](debt.md)).
- **What it cannot say.** Across platforms, the hash stays unknown until CI runs it on Windows.
- **Result.** Done on 2026-12-25. Each question has its figure and its answer
  ([figures](measurements.md#m70b-the-trial-of-physics-and-of-the-worlds-copies-ryzen-7-7800x3d)); the
  code stays on the branch `m7-0b`, in `trial/`. Its times were taken on a busy machine: what stands
  near a limit is not settled.
  - The world's hash is the same on one thread and on every core, and after a restore, with Rapier and
    with Jolt, in every scene tried; at 40 and at 240 frames a second too, once each press has its step.
  - Yes with both: a car of its own code or in a faster world, a jointed body that follows a clip, is
    struck and rises, eight steps run again within a frame, 2D, a body slowed that keeps its path.
  - No with both: a large world's step on one thread and its copy; 1,000 loose bodies within their
    time; walls shared with a second world and not held twice; a body at its own speed struck by
    another; two bodies held that go on with the same bits; a loose heap that settles
    alike far from the origin; a long flight under a pull to the centimetre; single precision far from
    the origin.
  - Rapier alone fails one body run again alone, the copy of a world tried among thousands, and, in
    double precision, walking on a truck. Jolt alone loses a wheel's ray now and then.
  - Without a library, a million things pass their step. Their copy passes when it is kept up to date at
    each step and what moves lies side by side. Eight threads are 3.1 to 3.7 times faster than one,
    where four were asked.
- **What M7.0c starts from.**
  - A large world's copy. The nearest is Jolt's without the bodies that never move: a fifth over the
    limit, and more at worst. What would pass is open: spread the copy, give it fewer bodies, or keep
    the library out of it.
  - A large world's step needs several threads, whichever the library.
  - A body at its own speed keeps its path when it is stepped one step in five; a blow between two
    speeds is the engine's to work out, no library does it.
  - A press must carry its step: read when a frame falls, the same presses give another world.
  - What moves in a million things is kept side by side, or its copy misses its time. A copy that is
    kept or saved leaves the next one to catch up, several times over the limit.
  - `slime-tasks`' pool takes only work that owns its data ([`debt.md`](debt.md)): a system cannot
    borrow the world there.
  - Not tried: a person who stands on their feet, held by nothing.
  - Each library asks for care. Both size a joint's motor by the two parts that it joins, not by the
    chain that it carries; both cap a body's speed unless told otherwise. Jolt copies neither a
    body's kind of motion nor its friction nor its pull, and wants the bodies added since a copy
    removed before it is put back; its walker moves before the step; a wheel's ray must be cast again,
    or be a shape; the gyroscopic force must be asked for. Rapier's walker is not carried by a truck,
    which the engine must do; asked for contacts before the first step, it no longer moves the bodies
    already there; built with its threads, it is called from inside its pool, or a small world waits.
  - A recommendation, no more: **Jolt**. It copies a large world some 3 times faster, its own part 22 times
    smaller, and it runs a player's own body again alone within 5 cm, but for one contact in hundreds,
    where Rapier strays by up to 8 cm one time in ten. Its price: on one thread, a large step 1.7 times
    slower than Rapier's, loose bodies twice as slow and 2D three times, a lead that several threads
    shrink or turn; on the handheld's four, a large step over its limit at worst, where Rapier's passes
    by little; C++ in every build, behind a layer of some 400 lines as the trial's. No published
    binding was tried. Both put a whole world back exactly, which is what fighting games ask. Rapier,
    in Rust, is the choice if that price is too high; its copy of a large world is then the first
    thing to solve.

### M7.0c — The contracts decided

- **Goal.** What is costly to undo is decided whole before the first system, and the stage is cut.
- **Crates.** None.
- **Delivers.** Put to the owner one at a time, then recorded in ADRs:
  - the simulation's contract: each question of ADR-0345, and
    [what it leaves out](minutes-of-play.md#what-the-questions-leave-out), answered on the trial's
    figures and read against every minute of play;
  - the physics library, and what the engine keeps of its own;
  - what files hold: identities, the skeleton and the face's controls, a character as a recipe of
    parameters, the names of curves, units; which of a game's data each version migrates;
  - physics', sound's and animation's criteria in figures, for the
    [quality bar](ROADMAP.md#4-quality-bar);
  - the systems cut into milestones, below, each with its test game: every line of the roadmap's
    Stage 7 has its milestone, and `games/stylised` and `games/metroidvania` their first.
- **Done when.** The owner has validated each decision; no profile is blocked by a contract, or the
  ADR says which is and why; this file holds the stage's milestones. If
  [D1](stage-6d.md#d1--the-decisions-consolidated) is done first, these ADRs follow its topics.
- **Result.** Done on 2026-12-25. The field was surveyed, a proposal written, then attacked by two
  reviewers; the owner took eleven decisions, one at a time:

  | Decided | In |
  |---|---|
  | The world changes in its steps, and by commands between two of them | [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md) |
  | Systems in the order written, each one's loop on every core | [ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md) |
  | The same bits on every system, by default | [ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md) |
  | What the player drives drawn at the present; the times of a game | [ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md) |
  | Going back, saves in parts, what an update never breaks | [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) |
  | Jolt | [ADR-0369](adr/0369-jolt-for-physics-behind-the-engines-own-layer.md) |
  | The list of bones, the face, the file of a performance | [ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md) |
  | Units, names, surfaces, a character's recipe: settled by the session | [ADR-0371](adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md) |
  | The figures | [ADR-0372](adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md) |
  | The stage's order and its cut | [ADR-0373](adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md) |

  - Read against every minute of play, then again by the closing review, the contract blocks no profile.
    It declines two needs, and says what serves instead: two lengths of step for one body, asked by
    online worlds, and a planet that turns under what stands on it. [Each need has its
    answer](minutes-of-play.md#what-the-questions-leave-out).
  - Tried on code thrown away, on hosted machines: the same bits on four systems, and Jolt with its last
    corrections ([figures](measurements.md#m70c-the-same-bits-on-four-systems-hosted-machines)).
  - A target that the trial missed: 1,500 and 2,000 bodies in physics' share of a step
    ([ADR-0372](adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md)).
  - Not measured, for want of a quiet machine: what the same bits cost in time, which M7.2b2 measures
    first, and the large step again, M7.5a's.

## The foundations

### M7.1 — An asset kind in one place

- **Goal.** A new kind of asset, sound first, a skeleton or a clip next, is added in one place.
- **Crates.** `slime-assets`, `slime-cook`. Where the kinds are named: `slime-world`'s library, the
  benchmarks, *Hunna Wood*, `slime-render`'s tests, and `slime-editor`'s `session.rs`, agreed with
  Track A first.
- **Delivers.** One registry of importers, each naming its extensions, and the kind and the version
  of each asset that it makes; the lists written by hand today removed. An older runtime refuses an
  asset of a kind that it does not know by the kind's name, not as damaged, and loads the rest.
- **Done when.** A test adds a kind from outside the crates and cooks, lists and loads it; the
  present kinds cook to the same bytes as before; CI is green.
- **How to test.** `cargo test -p slime-assets -p slime-cook -p slime-editor`.
- **Measured.** The zone's cooking time, before and after.
- **Debt settled.** An asset kind added in five crates.
- **Decided** at its start ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)),
  the owner's choice of 2026-12-24: the manifest writes a kind by its name, and a program refuses
  only the asset whose kind it does not know, where this card asked for a refusal as of another
  version.
- **Result.** Done on 2026-12-24
  ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)):
  - A kind of asset is a name. One type of the cooker's, its *importer*, holds all that the cooker
    knows of a source: its extensions, how it cooks, and the kind, the version and the check of each
    asset that it makes. `Cooker::with` adds one from any crate.
  - The cook refuses what an importer gets wrong and would lose or mix assets: two under one ID, two
    that nothing tells apart, one that needs an asset that nothing makes. The closing review found
    these holes.
  - The runtime's reader of a kind stays with who uses it: `CookedAssets::load` takes the kind and
    the function that reads it, one for every kind.
  - `slime-cook`'s `tests/outside.rs` adds a kind from outside, cooks it, lists it and loads it, and
    opens the same directory as a program that does not know the kind.
  - The kinds of today cook to the same bytes: the zone's 172 files and the examples' 27 were
    compared with those of the cooker before. A test holds the names and the sizes of a small set.
  - The zone cooks with the same work as before
    ([figures](measurements.md#m71-an-asset-kind-in-one-place)).
  - A source file that has an ID and that no importer reads is reported as such; before, the cooker
    said that its metadata had lost its source, and advised to delete it, and the ID with it.
  - Debt left ([`debt.md`](debt.md)): a game that adds a kind compiles a cooking program of its own,
    and the engine derives no ID for the several assets that an importer from outside makes of one
    source.

### M7.2a — The simulation's host apart

- **Goal.** A game's simulation runs without a window, a GPU or uwui in its build.
- **Crates.** `slime-sim`, new; `slime-app` and `slime-platform`, agreed with Tracks A and B first.
- **Delivers.** The loop that runs a simulation's steps, its two times, its input as data and its queue of
  commands, now bounded, moved out of `slime-app`, which keeps the window, the frames and the interface;
  a run as a value, several in one process
  ([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)). The input
  was `slime_platform::Input`, beside winit, on keys that `slime-input` names and that leave with
  uwui: where it lives is settled at the start. Nothing changes in what a game does.
- **Done when.** `cargo tree` shows neither wgpu, winit nor uwui under `slime-sim`, checked by
  `scripts/check.sh`; two runs side by side in one test never meet; every game and example runs as
  before; CI is green.
- **How to test.** `cargo test -p slime-sim -p slime-app`; `scripts/check.sh`.
- **Measured.** The time to control and a game's frame, before and after; `slime-sim`'s build time.
- **Debt settled.** `slime-app` always builds the GPU, the window and uwui; the queue of commands without
  a bound ([`debt.md`](debt.md)).
- **Result.** Done on 2026-12-25
  ([ADR-0378](adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md)):
  - `slime-sim` holds the rules' trait, the host, both times, the input, the commands, and what wakes
    or stops a run. `slime-app` drives it and gives its names again.
  - A queue of 4,096 commands refuses the next at once, and hands it back.
  - What only an editor's simulation answers is a trait apart, `slime_app::Editing`.
  - Each run is stopped by its own handle; a signal stops every run of the process.
  - Two runs in one process, in turns on a thread or on two, each give what they give alone.
  - Found by the way and written as debt: *Hunna Wood*'s rules still build the window, and many
    deletions in one frame are slow.
  - Measured ([`measurements.md`](measurements.md#m72a-the-simulations-host-apart)): a game does the
    same work as before, and a server compiles 28 crates where `slime-app` compiles 201. The times,
    disturbed by other sessions, are to be read again on a machine at rest.

### M7.2b1 — Steps and commands alone change the world

- **Goal.** What a game shows at each image no longer changes what happens in it.
- **Crates.** `slime-sim`, `slime-world` for commands, `slime-app`; *Hunna Wood*, the examples;
  `slime-editor`'s `session.rs`, agreed with Track A first.
- **Delivers.**
  [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md): the
  frame's order, `update` given `&World`, commands applied before the image, a game's own commands;
  inputs by step, each with its place in it, and the look as an input; an input that did not come told
  from one not pressed; what arrives from work in the background taken as a step begins; a tool's
  requests answered among the commands. Keys and buttons become values by a table in the game's code:
  named actions, their files and gamepads are M7.7's.
- **Done when.** A game that writes in `update` does not compile; a menu's command shows in the image of
  its frame, paused or not; *Hunna Wood* and the editor play, load and restart as before; one script of
  inputs, run at 40 and at 240 images a second, gives the same world; `slime-sim` no longer depends on
  `slime-input`, and `scripts/check.sh` refuses it; CI is green.
- **How to test.** `cargo test --workspace`; `scripts/check.sh`.
- **Measured.** Input to present in *Hunna Wood*, before and after.
- **Debt settled.** What `update` writes, `fixed_step` reads.
- **Result.** Done on 2026-12-25
  ([ADR-0381](adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md)):
  - A frame runs its steps, the updates, the commands, then the tools' requests, before its image.
    A game that writes in `update` does not compile, a test says.
  - An input is the value of a named action, and a step reads those of its own span of time, each with
    its place. The keys fill them by a table in the game's code.
  - A game sends commands of its own, one enum: *Hunna Wood* starts again, saves, loads and takes up its
    cooked data by four; the editor answers its window and Play by one.
  - One script of inputs gives *Hunna Wood* the same world at 40 and at 240 images a second, at any
    speed of game time.
  - A run at rest draws one image more after a change made once its updates ran.
  - `slime-sim` depends on `slime-input` no longer, and `scripts/check.sh` refuses it.
  - What changes for the player: a press acts later by 2 ms on average at 240 images a second, by 8 ms at
    60; a rest by the fire asked while the dev overlay pauses the game acts no longer at once.
  - Measured ([`measurements.md`](measurements.md#m72b1-input-to-present-before-and-after)): input to present, on a
    loaded machine, shows no difference before and after in *Hunna Wood* nor in the editor; 4,096 deletions
    of a run go from 9.9 s to 2.6 ms.

### M7.2b2 — The same bits on every system

- **Goal.** One script of inputs gives the same world on Linux and on Windows.
- **Crates.** One new, for the engine's mathematics, that depends on nothing; `slime-sim`, `slime-world`;
  `slime-tasks`, for its threads' flags; *Hunna Wood*, whose rules call the system's mathematics.
- **Delivers.** [ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md): the functions of
  mathematics with their golden hashes, vectors and rotations by plain arithmetic, the lints, the
  threads' floating-point flags; the world's hash at a step; draws from a seed and a key; `created/<n>`
  given by the step, and `World::new_id` refused there; queries
  that walk in the order of the first type named
  ([ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md)).
- **First,** on a quiet machine: what these functions and plain arithmetic cost a large step. Over a tenth
  of it, the owner decides again before the rest is written.
- **Done when.** *Hunna Wood*'s script gives the same hash at each step on Linux and Windows in CI, and in
  a debug and a release build; each lint refuses its case in a test; the golden hashes hold on both.
- **How to test.** `cargo test --workspace`; `scripts/check.sh`.
- **Measured.** The cost above; `slime-world`'s benchmarks of queries, before and after.
- **Debt settled.** What the entry on determinism in [`debt.md`](debt.md) says of randomness and order;
  the rules in `f32` on places in `f64`.

### M7.2b3 — Recordings

- **Goal.** What happened in a game is run again exactly, by a test, a person or an agent.
- **Crates.** `slime-sim`, `slime-app`, `slime-mcp`; a program without a window.
- **Delivers.** The recording by inputs of
  [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md): its file, versioned,
  what it holds, the version that proves it, and the first step that differs on another; written while a
  game is played, played back in its window or without one, with the world's hash at each step. What
  *Hunna Wood*'s load reads, a save's file, comes in its command; a reload of cooked data ends the
  recording ([ADR-0381](adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md)).
  Two things are missing for it: the list of a game's actions, by which a name read in a file is one of
  them; and the count of the steps before each command, which only a refused one has.
- **Done when.** A run of *Hunna Wood* recorded on Linux gives the same hashes in CI on Windows; a
  changed rule is found at its step; a damaged or a cut recording is refused, never a crash; CI is green.
- **How to test.** `cargo test -p slime-sim`; the program on the committed recording.
- **Measured.** The size of a recording a minute; its cost to a step.

### M7.3 — What agents compare and find

- **Goal.** An agent sees by itself what its change did to an image or to a time, and finds an asset
  without reading folders
  ([ADR-0349](adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md)).
- **Crates.** `slime-mcp`, `slime-channel`; `slime-assets` for the search.
- **Delivers.** Three tools, whose answers serve without seeing an image: two captures compared,
  where they differ and by how much; two runs' performance compared, each pass and counter, with
  what the load of the machine makes doubtful; assets searched by name, kind and metadata.
- **Done when.** An agent of any provider, through MCP's basic tools alone, finds in the session's
  test a change of one light by its place, a pass made slower, and an asset by its kind; CI is green.
- **How to test.** `cargo test -p slime-mcp`; the MCP server's session tests.
- **Measured.** The size of each answer.

## The new crates, during uwui's move

From M6d.10a2 to M6d.12, on their branch, nothing merged: each stands alone, on `slime-tasks`,
`slime-assets`, `slime-cook`'s `Cooker` and the engine's mathematics at most, and changes no crate that
exists. Each is tried by its own tests, and they may run side by side. Each puts its dependencies to the
owner first. If M7.2b2 has not built the engine's mathematics, that crate comes first here, alone, with
its golden hashes.

### M7.5a — The layer over Jolt

- **Goal.** The engine's own tests of physics pass on Jolt, on Linux and Windows.
- **Crates.** `slime-physics`, new.
- **Delivers.** [ADR-0369](adr/0369-jolt-for-physics-behind-the-engines-own-layer.md): Jolt's sources at an
  exact version with its corrections, their licence kept; the layer of C++; bodies, shapes, joints with
  motors, exact queries, a step on the engine's pool, a copy taken and put back; shapes made, changed and
  removed while running. The floor of processor on x86-64, named. C++ built within CI's times, and none
  compiled by Clippy for Windows on Linux.
- **Done when.** These questions of [the trial](measurements.md#the-questions), with its limits, are tests
  of the engine, and pass: Q3 to Q8, Q12, Q13's hash, Q15 to Q17, Q19's flight and wall, Q20 to Q22 but
  for the loose heap. The trial's car, walker and box come with them, as code of the tests; what has a limit in
  time is measured by hand. A wall of 10 cm holds against a body at 83 m/s.
  Hashes
  are the same on Linux and Windows, over births, deaths, joints and changed settings between a copy and
  its return; rays and swept bodies hold up to 10 million kilometres from the origin; ten crates stay
  piled for a minute, awake.
- **How to test.** `cargo test -p slime-physics`.
- **Measured.** On a quiet machine: the large step on one thread, on four cores, on six and on eight threads, in
  double precision, against
  [ADR-0372](adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md)'s three counts,
  which the trial missed but for the first; the build from nothing, and CI's job `windows`.

### M7.5b — Clips, their map and their blending

- **Goal.** A walk made for one body is computed for another, without a renderer.
- **Crates.** `slime-animation`, new, for the kind of asset, its reader and its compression: a game
  links it, never the cooker
  ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)). A small crate beside it,
  on `slime-cook`, for the importers. `slime-cook` takes them in at M7.10, part 1; until then, a test
  reads glTF's clips by their function, since the cooker has an importer of that extension.
- **Delivers.**
  [ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md)'s
  list of bones and its map; clips imported from glTF, then FBX and BVH, compressed; keys held, linear
  and curved; poses blended and added; the hips' travel scaled.
- **Done when.** A clip on two bodies of unlike heights puts each foot on the ground within 1 cm on a
  steady walk; a cooked clip is within 0.1 mm of its source at the skin, on clips that the milestone
  names; damaged files are refused.
- **How to test.** `cargo test` on the two crates.
- **Measured.** A character of 60 bones, four clips blended; a clip's size.
- **From the owner.** The clips and bodies tried, their licences.

### M7.5c — The importer of sound and its mixer

- **Goal.** Sounds are imported, mixed and heard in a test, without a device.
- **Crates.** `slime-audio`, new, for the kind of asset and the mixer; its importer beside M7.5b's, taken in by
  `slime-cook` at M7.11, part 1.
- **Delivers.** First the ADR of the library of sound, against
  [ADR-0098](adr/0098-the-games-the-engine-aims-at.md)'s needs, put to the owner, which also says why
  a mixer computes on a thread of its own, where
  [ADR-0107](adr/0107-the-execution-model.md) sends such work to the pool. Then: the importer, the
  codec named; sources, buses, streaming; the mixer on a thread that never waits; its output to a file in
  tests.
- **Done when.** A mix of 64 voices among 500 is written with no gap; a sound asked at a moment starts at
  the sample of that moment; a missing or a late file gives silence and a warning.
- **How to test.** `cargo test` on the two crates.
- **Measured.** 64 voices placed, of one core; the memory of 500.

### M7.5d — The shader's three layers, designed

- **Goal.** The surface, the model of light and the gathering of light are split before anything is
  skinned ([ADR-0216](adr/0216-light-geometry-and-the-gpus-floor.md),
  [ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).
- **Crates.** None: a design session.
- **Delivers.** The ADR of the three layers, of the system of modules that joins them, and of each layer's
  position at the previous frame. Before it, the very modest laptop measured on ADR-0216's common floor.
- **Done when.** The owner has decided; the renderer's change is cut into milestones, which take
  their place in the order below, what skinning needs before M7.10.

## The systems

After uwui's move, M6d.11 and M6d.12, in this order
([ADR-0373](adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md)). Each brings its format,
its preview, its tools for agents and its check
([ADR-0349](adr/0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md));
a preview waits for the editor's port onto uwui without holding its system back. Each brings too an example that
runs and a short page, both checked, for the agents that use it (the owner, 2026-12-28). One marked ★ may run
beside another. Stage 6c's milestones that draw no panel, M6c.Q3 and M6c.Q4, may run beside them.

### K1 — A presentation given by the engine

- **When.** After uwui's move, before M7.4, the owner's choice of 2026-12-28.
- **Goal.** A new game shows its world without writing how: Stage 7 adds three test games.
- **Why.** *Hunna Wood*, the example `world` and the editor each write the same mechanics, and they differ already: an agent picks what is on the screen in the
  example, not in *Hunna Wood*; *Hunna Wood* reloads its shaders, the example does not.
- **Delivers.** One presentation of a world: its views opened, its assets loaded, a lost GPU given back, files changed while it runs, and what tools ask (views, reports,
  settings, picking). A game replaces its camera, its interface and what it draws of its own. *Hunna Wood* and the example are moved to it; the editor's viewports take
  the parts that fit, or the milestone says why not.
- **Done when.** The image tests are unchanged; picking and the reload of shaders work in both programs; an example shows a world in a few lines.

### M7.4 — `games/open-world` in *Hunna Wood*'s place

- **Changed by the owner on 2026-12-28.** It comes before M7.2b2 and M7.2b3, which would otherwise be built on a game that leaves: where they name *Hunna Wood*,
  read `games/open-world`. The game is three crates: its *rules*, on `slime-sim`, which register its component types and build without a window, a GPU, sound or
  uwui, as `scripts/check.sh` checks by `cargo tree`; its *program*, on K1's presentation; its *editor*. What the renderer tells the rules, such as how lit a place is
  at Stage 9a, enters a step as a recorded value.
- **Goal.** The engine's repository holds a test game of its own, and *Hunna Wood* lives in its own
  ([ADR-0219](adr/0219-test-games-in-place-of-hunna-wood.md)).
- **Crates.** `games/hunnawood`, `games/open-world`, `scripts/`, CI's jobs, the benchmarks that read the
  zone.
- **Delivers.** The first item of [Stage 6e](ROADMAP.md#stage-6e--the-market-measured): the present zone and
  its assets under a new name, without *Hunna Wood*'s identity, story or characters; its tests, benchmarks,
  recordings and measures moved to it; *Hunna Wood* in a private repository, a client from outside.
- **Done when.** `games/open-world` holds every check, benchmark and measure that *Hunna Wood* held, and
  they pass; no path of the engine names *Hunna Wood* but its history; *Hunna Wood* builds from its own
  repository on the engine's commit, its saves loaded.
- **For the agents that make games,** the owner's choice of 2026-12-28. The *agent bench* of [`ROADMAP.md`](ROADMAP.md) comes at 0.14, too late to change how the engine is written.
  - *A game played by a test*: its inputs written step by step, from a seed, without a window, and the world asked at any step, not at the end alone: a game that runs may
    still break its rules. The same bits each time.
  - *A small bench of agents*, 10 to 20 tasks on `games/open-world`: an enemy added, a rule corrected, a room built. Hidden tests judge it, themselves tried on wrong answers;
    no network; the same agents as [uwui's](stage-6d.md#m6d10b--stage-1-designed-with-pluto), three runs each. Run here, then after each large system. It shows large differences alone.
  - How a game feels has no pass or fail: the agent gives images and curves, a person judges.
- **How to test.** `scripts/check.sh`; `cargo test -p open-world`; the private repository's own checks.
- **Measured.** Every figure of the zone, taken again at the move: none changes.
- **From the owner.** The go for the new repository, and for what leaves this one.

### What follows, cut when it begins

**M7.6 — The step.** Tried in `games/open-world`, and in a test world of a hundred thousand things.

1. The trace, read as text and by agents: processor, tasks, memory, GPU, frames. Its panel comes in the
   last part. After it: a build guided by its profile, and an allocator where it shows a cost.
2. The pool: work that borrows, dependencies, an end, bounds
   ([ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md)), its `unsafe` code or
   the library that holds it put to the owner first; one memory budget for every load and renderer; the
   cooked files that no source makes any more, removed.
3. Systems declared, loops on every core, deferred changes, hooks, messages; the world's hour.
   What is forgotten is told, with the file, the line and the fix, and fails a test: a system written and never declared, a query that never matches, a component type
   that a file names and nobody registers, an asset asked for that no source makes (the owner, 2026-12-28).
4. The save's file, in parts
   ([ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)): written in the
   background, several saves, checkpoints, what is unknown kept, by the means that M6c.6a3 gives; a game
   suspended or its surface lost.
5. Identities compact in memory; the exact copy, steps run again, a development build rewound.
6. Recorded runs replayed at each push, one with two tiers' settings, and the commit found that breaks or
   slows one.
7. The renderer's thread, decided by measure
   ([ADR-0111](adr/0111-the-frame-contract.md)).
8. `Renderer` cut once, by data and not by pass, since one list of instances serves most passes: the list of what is drawn, the shadows, what a client draws, the
   effects after the image, the pipelines. With it, on the world of a hundred thousand things, a frame that keeps what did not change: today each makes the whole again
   on one thread, some 25 ms where 60 images a second leave 16.7. Before M7.10, which adds skinning (the owner, 2026-12-28).

**M7.7 — Actions and gamepads.** `games/metroidvania` begins: a hero who is a box, a room, a lift, the
engine's casts on boxes, in `slime-physics`.

1. Named actions in files, remapped by the player; a press a little early or late forgiven.
2. Gamepads, their vibrations; the hero drawn at the present
   ([ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md)).

**M7.8 — Physics in a game.** In `games/open-world`; its 2D in `games/metroidvania`.

1. `slime-physics` bound to the world: bodies and shapes as components, surfaces and their table
   ([ADR-0371](adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md)),
   queries, layers; bodies in 2D.
2. A person who walks, "down" by the place, on moving floors, drawn at the present; what moves drawn
   through the hierarchy, decided here (G38 in [`debt.md`](debt.md)).
3. Joints, motors, one body's own time, its blows and its pull, which the trial did not answer; bodies
   for the image alone.
4. A car whole, 960 times a second, which a wall of 10 cm stops; an official module once a second game
   needs it.
5. Seats and mounts: a door, a seat, a back, without their animations.

**M7.9 — Cameras of play.** In `games/open-world`: one that follows and stays out of walls, locks on a
target, first and third person changed at any moment, a cockpit, a camera worn on the body, blends.

**M7.10 — Animation.** `games/stylised` begins: a hero, three enemies, a blow that holds, slows and lifts.

1. Skinning, after M7.5d; clips imported by `slime-cook`; skeletons in the world, bones that things are
   attached to. A walk in
   `games/open-world`.
2. Poses within the step: a blow, a body struck that falls and rises. `games/stylised`'s first fight.
3. Getting into a car and riding, with their animations, in `games/open-world`.
4. A character's recipe, its fields marked to be written even at their default; faces, then a
   performance played by two unlike heads in grey, one track replaced, the corrections kept.
5. Springs for hair, clothes and soft parts, measured, their figure put to the owner.

**M7.11 — Sound in a game.** ★ In `games/open-world`, then `games/metroidvania`.

1. Sounds imported by `slime-cook`; events by step, a listener, sounds placed around the head, steps by surface.
2. Rooms, walls that muffle.
3. Music that follows the action and its beat.

### The roadmap's lines, and where each is

| Line of [Stage 7](ROADMAP.md#stage-7--runtime-systems--08) | Milestone |
|---|---|
| Job system | M7.6, 2 |
| The rule of arrival | M7.2b1 |
| A render thread | M7.6, 7 |
| Hooks, messages, deferred changes | M7.6, 3 |
| Memory | M7.6, 1 and 2 |
| Visual profiler | M7.6, 1; its panel, M7.12 |
| Physics | M7.5a; M7.8, 1 to 3 |
| A car whole; "down" set by the place | M7.8, 2 and 4 |
| Riding | M7.8, 5; M7.9; M7.10, 3 |
| Cameras of play | M7.9 |
| Audio | M7.5c; M7.11 |
| The core of skeletal animation | M7.5b; M7.10 |
| The skeleton, the face, a performance | M7.0c; M7.10, 4 |
| Input action mapping | M7.7; its other devices and several players, M7.14 |
| UI of games | M7.13 |
| Physics', sound's and animation's criteria | M7.0c; M7.16 |
| Registry of operations, tester agents | M7.15 |
| Several saves, checkpoints, a game suspended | M7.6, 4 |
| Each system with its format, preview, tools and check | each; previews, M7.12 |
| The design session | M7.0a to M7.0c |
| The simulation on every core, the same bits; the world's hour | M7.2b2; M7.6, 3 |
| Rewinding, a return to a past step | M7.6, 5 |
| Replays that find a commit | M7.2b3; M7.6, 6 |
| The editor's named layouts, the view's modes | M7.12 |

## The last part

Cut when each begins, after what it needs of uwui
([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).

- **M7.12 — Previews.** After the editor's port onto uwui, once Pluto runs on it on its three platforms:
  the systems' previews that waited, and the trace's panel. Then, once they give at least two of each,
  the editor's named layouts, and its view's modes in one menu
  ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md),
  [mock-ups](mockups/editor/README.md)).
- **M7.13 — Interfaces of games.** After uwui's Stage 2, focus driven by gamepads and drawing in the host's
  pass, and before uwui's 1.0 freezes its core. A HUD and a pause menu driven by a gamepad alone; subtitles
  and accessibility; interfaces on surfaces in the world, 3D within them; the foundations of menus.
- **M7.14 — Devices.** ★ Wheels with force feedback, how late the force is measured, flight sticks,
  gyroscopes; several players on one machine.
- **M7.15 — Agents play.** They send mouse, gamepad and text, record images in sequence and sound, read a
  trace; games get the registry of operations; tester agents play the test games end to end.
- **M7.16 — The stage judged.** Stage 6e's tools and figures; CI's runners on the Steam Deck and on a
  desktop GPU; the scenes rebuilt alike in Unreal; the stage's criteria judged against its rivals.
- **The stage's audit,** then 0.8.
- **M7.17 — An agent in the editor.** Beside the others, after 0.7: of the agents' track, it holds back
  neither 0.7 nor this stage. First, a file of the open level that another program writes is told at once
  and asked about, where the editor refuses to write until then. Then a conversation with the agent
  installed on the machine, five used as they are, any other by ACP
  ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)).

Then [Stage 7b](ROADMAP.md#stage-7b--the-demo-in-2d), the free demo in 2D.
