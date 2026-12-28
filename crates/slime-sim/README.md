# slime-sim

The simulation's host: what runs a game's rules in fixed steps, without a window, a GPU or an
interface in its build.

## Status

A run is a value: a process holds as many as it wants. The world changes within a fixed step, and by
commands between two of them, nowhere else
([ADR-0364](../../docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)):
the same inputs at the same times give the same world at any number of images a second, on one
machine. Two things follow the images still: a frame longer than the steps that it may run, whose late
ones are dropped, and when a pause, a speed or a command acts, between two frames' steps. Between
machines, and for a run recorded and played again, the rest of the contract comes with M7.2b2 and
M7.2b3 ([`stage-7.md`](../../docs/PLAN.md)).

## Role

- Holds the trait that a game's rules implement, `Simulation`, and what its methods receive:
  `StepContext` within a step, `SimulationContext` outside one.
- Owns what a run holds: the world (`slime-world`), real time and game time, the input, the commands
  queued, and the decision to stop. Two runs share nothing.
- Runs a frame's first phases: the fixed steps, each with the input of its own span of time, the
  simulation's update, the commands, the world's transforms. What drives the host says when a frame
  runs and how much time it represents.
- Lets other threads hand a run what they made, ask it for a frame or stop it, by handles that reach
  that run alone.

`slime-app` drives a host for a game's program, and adds the window, the keys, the GPU, the
presentation, the development channel and the process's termination signals. A test, a server or a
tool drives one itself.

## Entry points

```rust
use slime_sim::{Action, Host, HostConfig, Simulation, StepContext};
use slime_world::World;

const WALK: Action = Action::new("walk");

/// Counts the steps during which the player walks.
#[derive(Default)]
struct Walk {
    steps: u32,
}

impl Simulation for Walk {
    fn fixed_step(&mut self, ctx: &mut StepContext<'_>, _world: &mut World) {
        self.steps += u32::from(ctx.input().held(WALK));
    }
}

let config = HostConfig::default();
let (mut host, mut walk) = (Host::new(&config), Walk::default());
host.start(&mut walk).expect("it starts");
host.input_mut().set(WALK, 1.0);
for _ in 0..3 {
    host.frame(&mut walk, config.fixed_step);
}
host.stop(&mut walk);
assert_eq!(walk.steps, 3);
```

- `Simulation`: a game's rules. Every method has a default; `()` is a game with none.
- `Host`: a run. `new`, `start`, `frame`, or its phases one by one, `stop`, and what its driver reads
  between two frames: `ending`, before each, says whether to go on. After `stop`, `take_error` gives
  the error of a run that failed.
- `Control`: what a presentation, a tool or a test acts on, reached by `Host::control_mut`: both
  times, the pause and the speed, `send` for a command, `request_exit`.
- `RunCommand`: what `send` takes, a command of the engine's (`slime_world::Command`) or one of the
  game's own (`GameCommand`).
- `Action`, `InputQueue` and `Input`: what a player can do, by name; where a driver puts its values,
  with their times; what a step, or an image, reads of them.
- `Arrivals`: hands the simulation, from any thread, what work in the background made, as a step
  begins, or while the game holds game time.
- `Waker` and `Stopper`: a frame asked for, or the run stopped, from any thread.
- `time`: real time, game time and the fixed step.

## Depends on

- `slime-world`: the world that a run owns, and its commands.
- `slime-reflect`: the data that a game's own command carries.
- `thiserror` and `tracing`.

## Must not

- Depend on a window, a GPU, uwui or the development channel, whatever its features: a server builds
  this crate, and `scripts/check.sh` checks it.
- Hold a state for the process: what the whole process hears, a termination signal, is its driver's
  to pass on, through a `Stopper`.
- Name a key or a button: a game reads its actions, and which key does what is its program's to say
  (`slime_app::Controls`).
- Read a clock: its driver says how much time a frame represents.
