# 0378. The simulation's host in a crate of its own, its queue bounded, an editor a trait apart

- Status: Accepted; supersedes in part [0121](0121-a-game-as-a-simulation-and-a-presentation.md) (the
  crate that holds the host and `Simulation`), [0135](0135-the-editors-program.md) and
  [0310](0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)
  (the trait that holds what an editor alone answers) and
  [0373](0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md) (M7.2b1 before uwui's
  move); superseded in part by
  [0381](0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md)
  (the input as keys and buttons, and `slime-sim`'s dependency on `slime-input`)
- Date: 2026-12-25

## Context

[ADR-0364](0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md) makes a run a
value, several in one process, and puts what runs a simulation in `slime-sim`, for a server and for
the replay check, which build no window. Until then `slime-app` held the host, and always built
wgpu, winit and uwui. Four things stood in the way:

- the input was in `slime-platform`, beside winit, its keys named by `slime-input`, which leaves the
  engine with uwui
  ([ADR-0296](0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md));
- `Simulation` had five methods that only an editor answers, in the types of the development
  channel;
- the host's context held the window and the GPU, and the process kept one current run, which a
  signal woke;
- the queue of commands had no bound.

## Decision

**`slime-sim` holds `Simulation`, the host, both times, the input, the commands, and what wakes or
stops a run.** It depends on `slime-world` and `slime-input`. `slime-app` drives a host, and gives
its names again, so that a game takes one crate.

**The input goes with the host, on `slime-input`'s keys, for a time.** `slime-sim` uses two names of
that crate, `KeyCode` and `MouseButton`; the window's events are `slime-app`'s to read. The crate
depends on nothing, so that the link costs a server nothing while it is in this repository. Once uwui
has moved, a server would follow uwui's commit through it, which ADR-0296 refused for the colour.

**The link goes at [M7.2b1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m72b1--steps-and-commands-alone-change-the-world), before
uwui's move, M6d.11**: the owner's decision of 2026-12-25. A step's input then becomes values of the
game's own. Which crates leave with uwui does not change.

**A full queue refuses at once, and hands the command back.** `Control::send` returns `QueueFull`
past 4,096 commands waiting for a frame, and the next frame logs how many were refused. That is far
more than a person or a menu asks within a frame. The bound stops a sender that never ends. It
bounds neither the memory that the commands hold nor a frame's time, which depend on what they are:
some thousands of deletions can take seconds in a large world ([`debt.md`](../debt.md)).

**A run stopped by its `Stopper` ends as one that asked to.** Both ends of a program share one path:
the last calls run, and the reason is logged.

**What an editor answers is a trait of its own.** `Editing: Simulation`, in `slime-app` with its
`development` feature, holds `edit`, `wait`, `edits_wait`, `sessions`, `apply_for` and
`limit_agent`; `run_editor` runs one. A game run by `run` refuses what a tool asks of an editor, as before.

**What acts on a run is cut in two.** `Control`, in `slime-sim`, holds the times, the commands and
the stop. `Context`, in `slime-app`, borrows it for a presentation's call, and adds the window and
the GPU. What only a driver may do, taking a wake or dropping the steps asked for, is the `Host`'s,
out of a game's reach.

**What the whole process hears reaches each run by a handle.** A run gives a `Stopper`, which stops
that run alone. `slime-app` keeps the list of the runs in progress, and a signal, or the end of the
tool that started the program, stops them all, and any run that begins after.

## Rejected alternatives

- **The input left in `slime-platform`**: `slime-sim` would build winit.
- **Keys of `slime-sim`'s own**: a third list of two hundred names, translated at the window, for
  the time until M7.2b1.
- **The editor's methods behind a feature of `slime-sim`**: cargo unites features, so that a
  workspace that builds the editor would build the channel into every simulation, and the check,
  which reads the tree with every feature, could not hold.
- **A queue that waits for room**: the frame that makes room runs on the thread that sends, which
  would wait for ever.
- **A queue that drops the oldest or the newest without a word**: a menu's command would vanish.
- **One current run for the process, changed as each run's turn comes**: two runs on two threads
  would take it from each other.

## Consequences

- `scripts/check.sh` reads `slime-sim`'s tree, with every feature and on every platform, and fails
  if it holds the windowing libraries, wgpu or uwui.
- A caller of `send` says what it does when the queue is full.
- The spans `fixed_step` and `update` carry `slime_sim`'s name in a log filtered by module.
- A game that takes `slime-app` still builds the window, the GPU and uwui, headless too: a server
  takes `slime-sim`, and keeps its rules in a crate that takes no more.
- `scripts/check.sh` allows `slime-input` under `slime-sim` alone, by name, until M7.2b1 removes it.
