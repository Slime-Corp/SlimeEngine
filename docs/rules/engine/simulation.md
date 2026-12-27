# A simulation and a presentation: steps, commands, inputs

How a game is cut in two, where its world may change, what a step may read, and how a run will be played again. A game's rules
advance by *steps*, each [the same length of game time](time.md). `slime-sim` runs them; `slime-app` adds the window and the
image.

## In force

### The two parts

- **The simulation is a game's rules.** It receives the world, game time and its input as data, no GPU and no window. It asks
  to stop; its *host*, what runs it, decides what that means. ([ADR-0107](../../adr/0107-the-execution-model.md))
- **The presentation is what the player sees and hears.** It reads the world and its own state, as the camera's, never the
  simulation's fields: what both need is a component of the world.
  [The editor's window](editor-program.md#the-window-and-the-core) is the one exception.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **State that a step reads lives in the world,** or in a system registered as state, as physics will be.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A run is a value,** a `Host`: a world and its count of steps, later its physics and its seed. A process holds several,
  which share nothing but the [pool of tasks](tasks.md) and what never changes, as cooked assets.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **`slime-sim` builds without a window, a GPU or uwui.** A server keeps its rules in a crate that takes no more: `slime-app`
  builds all three, headless too.
  ([ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md))

### Where the world changes

- **A game changes its world in two places only: within a step, and by commands applied between two steps.** So what it shows
  at each image changes nothing of what happens. `update` and the whole presentation receive `&World`, or no world: a game that
  writes there does not compile.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **A frame runs in this order:**
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
  1. Input: the devices' events become named actions.
  2. Steps: none, one or several, as game time asks.
  3. Logic, as menus and the camera: `Presentation::update`, then `Simulation::update`.
  4. Commands, then the tools' requests.
  5. Transforms: the engine computes where each thing is.
  6. Extraction: the presentation makes what it draws.
  7. Rendering, without the world.

### Commands

- **A command is a named operation with its data,** the engine's or the game's own, which may replace the whole world, as a
  load does. A game declares its own as one enum, described by [reflection](reflection.md). The edits of the dev overlay, the
  editor and an agent are commands, and hot reload's.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **Commands act in the order they came, in the image of their frame,** game time paused or not. One sent from `extract` or
  `render` waits for the next frame: a menu acts in `Presentation::update`.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **They go through the simulation,** a tool's too. A run keeps nothing to undo them; an editor makes each a step of its
  history. ([ADR-0135](../../adr/0135-the-editors-program.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **No refusal is silent.** The simulation's is logged and handed back with its reason; a tool's command refused is answered to
  the tool, not logged. A full queue hands back at once what it refuses: who sends says what it then does.
  ([ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))

### What a step reads

- **An input is the value of a named action,** never a key; where the player looks is one, an angle. Keys give values by a
  table in the game's code (`slime_app::Controls`). The simulation cannot tell them from a test's or an agent's.
  ([ADR-0107](../../adr/0107-the-execution-model.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **A step reads the inputs of its own span of time,** each at its place in it, and the look as it was then. Outside the steps,
  the input reads as it stands now: the camera turns with the latest look.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **While game time stands still,** inputs wait for the steps that a tool or the dev overlay asks for. As it runs again, those
  that no step read are forgotten, but where they leave each action: a key held stays held, one struck meanwhile does nothing.
  ([ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **Nothing came is not nothing pressed:** a step told that no input came reads what stood before, and knows it.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **What work in the background made enters as a step begins,** never within one (`Arrivals`); while the game itself holds game
  time, in the next frame, where no step runs. What serves the image alone arrives when it is ready.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **A step never reads what differs from one machine to another:** a clock, the system's randomness, the light drawn, pixels,
  the sound that comes out, the settings of a [hardware tier](tiers.md), the count of threads. How lit a place is, the
  simulation works out; a setting that a rule reads is a value of the world, changed by a command. Nothing checks it before
  [the lint](tasks.md#the-same-bits-on-every-system) of M7.2b2.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **An identity drawn at random** is drawn outside the run, by who sends the command that holds it. Nothing refuses
  `World::new_id` in a step before [M7.2b2](../../stage-7.md#m72b2--the-same-bits-on-every-system).
  ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))

## Decided, not built

A run played again needs [the same bits on every system](tasks.md#the-same-bits-on-every-system).

- **A recording by inputs,** at [M7.2b3](../../stage-7.md#m72b3--recordings), holds the state that it starts from, the seed,
  each step's inputs, guesses included, the commands, what arrived and when, the changes of speed, the settings that rules
  read, the image's shape, and the world's hash at each step.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A recording is exact on the version that made it,** engine, game, content and mods, on any system. Another version plays it
  with a warning and names the first step that differs; a game may refuse it to its players. A match to be watched for ever is
  turned into poses. ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A run forgets physics' contacts at the step where a recording begins,** since no file holds them: by a command of that
  step, the same on every machine. ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **An exact copy of a run,** at [M7.6](../../stage-7.md#what-follows-cut-when-it-begins), physics' memory and the storages'
  order included, is put back and run on to the same bits. It is taken at every step in a small world, for fighting, 2D,
  platform and turn-based games, and for a race, whose last 30 seconds are played on from any moment; once a second in a large
  one, in development alone. In play, a large game goes back to [a save](saves.md), or shows its past by the poses and what the
  image needs of it. CI copies, runs on, puts back and compares, over births, deaths, joints and changed settings.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A sound or a flash is an event of a step:** one run again repeats none, and one whose cause is undone stops.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **Where every machine runs the whole simulation from the inputs alone,** at
  [Stage 10b](../../ROADMAP.md#stage-10b--networking--013), they fix, as they ask for work in the background, the step that
  takes it, and wait for it. A server takes it at the first step where it is ready, and tells the others.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))

## See also

- [The run: how it starts, stops and fails](main-loop.md)
- [A step's systems](tasks.md#a-steps-systems), on every core at M7.6
