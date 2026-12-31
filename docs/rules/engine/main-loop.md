# The run: how it starts, stops and fails

Concerns: `crates/slime-app/src/app.rs`, `crates/slime-app/src/runs.rs`, `crates/slime-app/src/windowed.rs`,
`crates/slime-app/src/signal.rs`

What a game's program does from its start to its end: who owns the loop, what ends a *run*, and what an error or a panic
does to it. A run is one call of `slime_app::run`. What a frame holds is in
[A simulation and a presentation](simulation.md); when frames run, in [When the engine draws](frames.md).

## The loop

- **The engine owns the main loop,** with a window or without. A game's program gives `run` its rules, the *simulation*, and
  what the player sees, the *presentation*; the engine calls them back. A game that ran its own loop would freeze on Windows
  while a person moves the window, and could run a frame in the wrong order. Only a test or a server, which runs the rules
  alone, drives their [host](simulation.md) itself. ([ADR-0010](../../adr/0010-main-loop-ownership.md),
  [ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **Every mode runs a frame through the same code,** so that a game behaves the same with a window or without. What differs
  is the *driver*, the loop of each mode: it decides when a frame runs and what time it represents.
  ([ADR-0010](../../adr/0010-main-loop-ownership.md))
- **A windowed run opens its window and its GPU before any `start`.** A run without a window, *headless*, opens neither, and
  calls no method of the presentation. ([ADR-0020](../../adr/0020-rendering-in-the-main-loop.md),
  [ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **The presentation reads the world at every frame, before the window's image is asked for.** In a frame that has no image
  to draw into, the presentation's loads, commands and controls thus still go on; `render` alone is left out.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **The order of the calls is a promise,** which tests check: each `start` once, the frames, then each `stop` once.
  ([ADR-0010](../../adr/0010-main-loop-ownership.md))
- **What acts on a run is in three places.** `Control`, in `slime-sim`, holds its times, its commands and its stop.
  `Context`, in `slime-app`, lends it to the presentation, with the window and the GPU. What only a driver may do is the
  `Host`'s, out of a game's reach.
  ([ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md))

## The end

- **A run ends between two frames:** once the game asked for it (`request_exit`), another thread stopped it (`Stopper`), the
  window was closed, a termination signal came, or `AppConfig::frame_limit` is reached. The frame in progress finishes, then
  each `stop` is called; [a panic](#a-panic) or a second signal cuts it short.
  ([ADR-0010](../../adr/0010-main-loop-ownership.md),
  [ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md))
- **A fixed step that ends the run is the last,** however many steps its frame still holds.
  ([ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **What the whole process hears reaches each run through its own `Stopper`,** which stops that run alone. A termination
  signal, or the end of the tool that started the program, stops every run in progress, and any that begins after.
  ([ADR-0012](../../adr/0012-clean-shutdown-on-termination-signals.md),
  [ADR-0378](../../adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md))
- **A termination signal ends a run as the game's own request does:** SIGINT (Ctrl+C), SIGTERM or SIGHUP, and Ctrl+C or
  Ctrl+Break on Windows. `run` returns without an error, so that the program chooses its exit status. Closing the console,
  logging off or shutting down on Windows ends the program without `stop`: [known debt](../../debt.md).
  ([ADR-0012](../../adr/0012-clean-shutdown-on-termination-signals.md))
- **A second signal, half a second or more after the first, ends the process at once,** with status 130 and no `stop`: a
  game stuck in a frame still ends. One that comes sooner is ignored, since a terminal that closes sends SIGHUP twice.
  ([ADR-0012](../../adr/0012-clean-shutdown-on-termination-signals.md))
- **The engine's handler of signals replaces any other,** but one that the program set through the `ctrlc` crate before the
  run: the engine keeps it, logs a warning, and signals then follow it alone.
  ([ADR-0012](../../adr/0012-clean-shutdown-on-termination-signals.md))

## An error

- **A `start` may return an error.** No frame then runs, no `stop` is called, and `run` returns `RunError::Init`: a start
  that failed has nothing to undo. ([ADR-0020](../../adr/0020-rendering-in-the-main-loop.md))
- **Once started, a game fails through `exit_with_error`.** The methods that run its frames and stop it return no error, but
  the refusal of a command, which ends nothing: one that meets an error that it cannot handle passes it there. The run ends
  as at the game's request, and `run` returns `RunError::App`. To log the error and ask for an exit instead would tell a
  launcher that all went well.
  ([ADR-0043](../../adr/0043-application-errors-during-a-run.md))
- **A `stop` may call it too:** a run that ended well but could not save has failed.
  ([ADR-0043](../../adr/0043-application-errors-during-a-run.md))
- **The game's first error is the one returned;** a later one is logged. It comes before the loss of the GPU's device or of
  the window's surface, which the log tells, and before the error of a lost device that could not be replaced; the error of
  a `start` stays first. An error that the device's loss caused is not the game's: [the run handles the loss](gpu-loss.md).
  ([ADR-0043](../../adr/0043-application-errors-during-a-run.md),
  [ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))
- **`run` logs a failed run, with each of the error's causes.** The program has only to exit with a failure status.
  ([ADR-0043](../../adr/0043-application-errors-during-a-run.md))

## A panic

- **A panic ends the run without `stop`,** nor any other call of the game's: the state that panicked is never handed back to
  be kept, where it could be written over the last good save. The run lets go of what it holds, and `run` returns
  `RunError::Panicked`. ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md))
- **Nothing is saved at the moment of the panic:** the player goes back to their last save. A program that wants more keeps
  it as it goes, as [the editor's journal](editor-journal.md) does.
  ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md))
- **It is caught within each call that the platform's loop makes of the run:** a panic that left some of these calls would
  abort the process. One that starts inside the windowing layer itself is not caught.
  ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md))

## See also

- [A simulation and a presentation](simulation.md): what runs in a frame, what may change the world, and why a game's rules
  only ask to stop
- [The engine's windows](windows.md)
- [A device, a surface or memory lost](gpu-loss.md): when the run goes on, and when it gives up
- [Errors, logs, assertions and panics](errors.md), and [crash reports](crash-reports.md)
- [The channel to a running game or editor](engine-channel.md): the tool that starts a program, and `run_editor`
