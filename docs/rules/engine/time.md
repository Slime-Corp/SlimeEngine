# The time of a frame and of a game

Concerns: `crates/slime-sim/src/time.rs`, `crates/slime-sim/src/host.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How long a frame lasts, which steps of a game it runs, and where what moves is drawn: `slime-sim`. The interface reads
[another clock](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/time.md).

## Two times

- **Real time** is the time between two frames, cut at `HostConfig::max_frame_delta`; what is cut, as while a laptop slept,
  is not counted. The camera and the dev overlay live on it, later the network. ([ADR-0009](../../adr/0009-frame-timing.md),
  [ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Game time** is the simulation's: real time times a speed, from 0.01 to 100. A pause stops it and keeps the speed.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **Time is counted in whole nanoseconds,** never as a sum of floating-point seconds, which drifts. Game time is worked out
  from the last change of speed, never from each frame's rounded share: the count of steps would depend on the images.
  ([ADR-0009](../../adr/0009-frame-timing.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **The host reads no clock:** what drives it gives each frame's length: with a window, the time measured; without one, one
  step, the same at every run. ([ADR-0009](../../adr/0009-frame-timing.md))

## The steps

- **A step always lasts the same game time.** The speed changes how many run in a second, never the simulation's results.
  ([ADR-0107](../../adr/0107-the-execution-model.md))
- **One length of step for the whole world,** 60 a second by default. A game chooses its rate once
  (`HostConfig::fixed_step`), a whole number, which nothing checks: 120 or 240, perhaps, for a fighting game or a shooter.
  Every machine that plays the game keeps it: a server that must do less looks at less at each step, never at longer steps.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A machine that is late** runs 8 steps in a frame at most, by default, and drops the rest, since catching up would delay
  it further. ([ADR-0009](../../adr/0009-frame-timing.md))

## Pause and hold

- **During a pause, frames go on,** and so does `update`, on a game time that stands still. The image stays as the pause
  found it, but for what a command or a step asked for moves. Steps asked for and not run are dropped as game time goes on.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md),
  [ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A game that is not ready to be played holds its time** (`Context::hold`), as while a zone loads, and leaves the pause to
  the player and the tools. Held, game time stands still, but for the steps asked for during a pause.
  ([ADR-0122](../../adr/0122-the-development-channel.md))

## Between two steps

- **What moves is drawn between its last two steps,** at the share of the next one that has passed (`GameTime::alpha`). The
  count of steps never limits the images.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **What a command, a teleport or a birth puts somewhere is drawn there at once,** with what it carries. A step that puts a
  thing elsewhere rather than moves it calls `World::teleport`.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **No rule of a game reads where a thing is drawn:** that is for the image alone, and a step is not given it.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md),
  [ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))

## Not built yet

The milestones named are [Stage 7's](../../plan/m7.6.md); a rule without one has none yet.

### What the player drives

- **What the player drives is drawn at the present,** from M7.7, so that a press shows sooner. A person is moved on by the
  part of a step that has passed, within what carries them, as a truck. What they drive or ride is run one whole step ahead,
  once a step, and drawn between the last step and that one; in a fighting, 2D or platform game, everything is.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **In other games, only the player's own body or vehicle is run ahead,** with what is fixed to it; loose loads are drawn by
  their place in it. The first milestone to draw one measures its cost.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **What passes fast beside the player,** as a race's other cars, is drawn along its own speed, so that two cars touch where
  they seem to. What a shock, a server or a late input corrects glides to its place.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))

### Faster, slower, alone

- **A fast group runs a whole number of times in a step:** a car 16 times, at M7.8, fewer when it is far. It reads the world
  as the step finds it and each input at its place, meets the world at numbered points, and gives back its forces at the
  end. What it makes for a device, as a wheel's force, leaves as a series with its times, paced by a thread that waits on
  the device.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **One body's own time,** at M7.8. Slowed to 0.2, it moves by one whole step in five, drawn between its own two; its
  timers, sounds and what it threw follow it. Held, it stays and keeps its speed; the hold lasts in its own time. Two bodies
  of different times that meet are each, for the other, a wall that moves; the game is told of the blow, both speeds in the
  world's time.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **One body's own pull,** at M7.8, in direction and strength, comes from its place or from the game. A long orbit is the
  game's to compute, not the physics library's.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **One body can be run again alone,** as online play asks, over the others' poses, kept for each of those steps.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))

### Hours, seconds and waits

- **The world's hour is a value of the world,** at M7.6, apart from the count of steps. It may leap: a night slept through
  is a leap, or steps that look at less, never twenty times the steps. What is due says whether at an hour or at a step;
  what happened meanwhile, the game works out.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A duration in a file is in seconds,** turned once, by its length, into whole steps, at least one. A tool shows both.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **Slow work is spread over the steps by the state,** a thing's number giving its group, never by the time measured.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A step may wait for the image** by a duration known from the data, so that a run without a window takes the same steps.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **Where every machine runs the whole simulation from the inputs alone,** for fighting or strategy, none drops a step: the
  late one catches up, the others wait. A server never waits for a player: it [guesses](simulation.md#what-a-step-reads).
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A step longer than a frame** may run beside the frames, which read the last one finished: Stage 10a, for strategy and
  management.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))
- **A run without a window, paced in real time,** comes with the first dedicated server.
  ([ADR-0009](../../adr/0009-frame-timing.md))

## See also

- [A simulation and a presentation](simulation.md)
- [When the engine draws](frames.md)
