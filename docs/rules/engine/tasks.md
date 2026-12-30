# How the engine computes: the task pool, a step's systems, the same bits

Concerns: `crates/slime-math`, `crates/slime-tasks`

What runs away from the main thread, how a step of a game will use every core, and how it will give the same result on every
machine. The pool is `slime-tasks`.

- **One pool, the engine's.** All that computes in the background or on several threads runs on `slime-tasks`: no crate starts
  threads of its own to compute, the editor included. ([ADR-0107](../../adr/0107-the-execution-model.md))
- **A crate starts a thread of its own only for work that waits** rather than computes, as the one that submits copies to the
  GPU, and its rustdoc says why. ([ADR-0107](../../adr/0107-the-execution-model.md))
- **A core stays for the main thread:** the pool has as many threads as the machine has logical cores but one, and at least
  one. ([ADR-0107](../../adr/0107-the-execution-model.md))
- **Two priorities.** *Frame*: what the frame being made waits for, as a sky's environment. *Background*: what no frame waits
  for, as a load or cooking. A free thread takes any frame task first. ([ADR-0107](../../adr/0107-the-execution-model.md))
- **Background tasks hold all the threads but one, at most,** when the pool has more than one, so that a frame task always
  finds a thread. The loads, which compete with the drawing, keep [a lower limit of their own](loading.md).
  ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **A task never waits for another,** which could be queued behind it. Who needs the results of several calls
  `slime_tasks::map`, whose calling thread takes its share: it ends even when a task calls it.
  ([ADR-0107](../../adr/0107-the-execution-model.md), [ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **Shared work borrows what its caller holds,** and `map` returns once no thread uses it any more: to change an array on every core, it
  is given the array's blocks. This asks for `unsafe` code, which `slime-tasks` alone holds, [the owner's choice](lints.md#unsafe).
  Checked by its tests, under Miri too. ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **What is cut in many short stages asks for a team,** `slime_tasks::team`: its threads stay awake from one stage to the next, spinning for some microseconds
  then giving their core to whoever wants it, and go back to sleep with the call. A step of physics has over a hundred stages, and would lose half
  a millisecond waking threads at each. A team is held for some milliseconds at most, since its threads take no other task meanwhile. Refused: threads that
  stay awake after any task, which would burn a core while there is nothing to do.
- **What several threads write at places that no borrow can part is atomic,** read and written in no order (`Relaxed`), the end of each stage giving the order: as the
  bodies' speeds in physics. It costs what plain numbers do, and a fault gives a wrong number, never undefined behaviour. Refused: `unsafe` code for it, which
  a measure did not ask for.
- **`slime-tasks` depends on the standard library alone,** at the bottom of the workspace.
  ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))

## Not built yet

### The pool

At [M7.6](../../plan/m7.6.md), part 2. Until then, the pool lives as long as the process, and nothing bounds the tasks that wait in its
queues ([known debt](../../debt.md)).

- **It runs tasks that wait for others.** ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **Its threads end with it.** ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **Every queue has a bound, and says what happens there:** who asks waits, is refused, or is told of the loss, never a
  silence. ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))

### A step's systems

At M7.6, part 3. A *system* is a function, the game's or the engine's, that a step runs. Until then, a step is one function,
`Simulation::fixed_step`, on one thread.

- **A step is a list of systems, in the order in which the game writes them.** They run one after the other, each one's loop
  split over the cores, and the result is that of one thread. Two run at once only when a measure asks for it.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **A system says by its signature what it reads and what it writes.** One that takes `&mut World` runs alone, on one thread: a
  game may begin with a single one. ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **A loop is cut in blocks whose size never follows the count of threads.** A sum of floating-point numbers is made by block,
  then block after block. ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **What a loop cannot do at once is deferred:** creating, destroying, adding or removing a component, changing a parent,
  sending a message. Each block keeps its own; they are applied at the points that the list names, block after block, never
  thread after thread. An entity made so is named there, `created/<n>`, the same when the step runs again.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **The engine names the places of a step, in this order,** and a game writes its systems into them:
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
  1. what arrived, then the step's inputs;
  2. the game's rules;
  3. the poses that move or strike bodies;
  4. physics, with its [fast groups](time.md#faster-slower-alone);
  5. the rules that answer it, a blow or a fall;
  6. what follows another, a rider or a thing held, from parent to child;
  7. messages for the image and the sound, each with its world, its step, its entity and its name.
- **Faces, springs, hair and cloth that no rule reads** belong to the image. A pose for nobody near is not computed.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **A thing simulated more or less finely,** as a passer-by who becomes someone, keeps its identity, its place and its speed,
  and changes between two systems of one step.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))

### The same bits on every system

At [M7.2b2](../../plan/m7.2b2.md), on the engine's own mathematics, [`slime-math`](../../../crates/slime-math/README.md), whose cost over a tenth of a large step
would have the owner decide again: [measured, it takes less](../../measurements.md#m72b2a-slime-math-beside-glam). Until then, the same inputs give the same world on one machine, at any rate of images, but for what
follows the images: the late steps that a long frame drops, and when a pause, a speed or a command acts.

- **One version of a game gives the same bits on every system,** whatever the game, with no option. Work whose order is free
  runs in the phases of the image alone. ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **The engine keeps its own functions of mathematics,** sine to power, for the simulation and the game's rules, with *golden
  hashes*, those of the results expected, that CI compares on each system. Vectors and rotations use plain arithmetic, or
  instructions whose results those hashes prove equal. A multiply and an add are one operation (FMA), rounded once, only where the code
  writes so: [every processor supported](tiers.md#the-processor) has it, and one without it would give the same bits, slowly.
  ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **A lint refuses, in a simulation's code,** the system's functions of mathematics, a loop over a
  `HashMap`, a clock and the system's randomness. ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **The pool's threads all run under the same floating-point flags,** and [physics](physics.md#not-built-yet) keeps the same
  bits on any count of them. ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **Randomness is a function, never a shared generator.** A draw is made from the run's seed and a key that the game gives: by
  default the use's name, the step, the entity's identity, never its handle, and the draw's rank in that use. Online, a draw
  whose result a player must not foresee uses a second seed, which the server alone holds.
  ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **CI proves it:** one recording, one hash a step, compared between Linux and Windows at each push that touches it, and with
  macOS once a game runs there. From M7.6, it also compares two tiers' settings.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md),
  [ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))

## See also

- [A simulation and a presentation](simulation.md): when a step runs, and what it may read
- [The world](world.md): the order of a query, what a system stamps, hooks and messages
