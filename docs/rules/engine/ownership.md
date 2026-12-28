# Who owns what, and what is bounded

Concerns: `crates/slime-world`, `crates/slime-gfx/src/gpu.rs`, `crates/slime-app`, `crates/slime-files`, `crates/slime-channel`,
`crates/slime-editor`

The rules that cross the engine's crates: who may change what, what a program keeps for the whole process, and what happens when a
limit is reached or something is lost.

## Ownership

- **The world has one writer at a time, on the main thread:** the simulation's step, the editor's session, a command, or the
  development channel's requests, taken after the commands within a share of a frame. Every write goes through `&mut World`.
  ([The world](world.md), [the channel](engine-channel.md))
- **An `Entity` holds within one run.** Files, saves, journals and tools name entities by their `PersistentId` alone.
  ([Identities](identities.md))
- **The GPU's device is shared through the `Gpu` and its clones.** Whoever finds it lost records the loss there, and the run replaces
  it once nothing holds the old one. ([A GPU lost](gpu-loss.md))
- **The editor reaches the engine through its public API alone,** and runs a game's code in a process of its own for Play.
  ([Play](editor-play.md))
- **State of the whole process is limited to three kinds:** facts of the process (signals, the trace, the log, the runs in progress,
  the host's clock); counters that number worlds, devices and loads, and tables computed once; two queues, the task pool's and the
  renderer's lane of loads. Anything else belongs to a value that a program makes, holds and drops.

## Limits

- **What grows with what comes from outside has a bound, and the code says what happens there.** The channel's connections, requests in
  flight and bytes not yet written; the world's log of removals, which tells a reader that fell behind; the copies to the GPU, a
  budget of bytes a frame. ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md),
  [ADR-0252](../../adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)) What a load reads before its
  copies are submitted has none yet ([known debt](../../debt.md)).

## Recovery

- **A crash or a full disk leaves the file of before, whole:** what the user cannot get back is written by `slime_files::write`, and a
  file that does not read is set aside, never written over. A cooked file that does not read is cooked again.
  ([The files read and written](files-read.md))
- **After a crash, the editor's journal gives back** the steps that the level had not received. ([The journal](editor-journal.md))
- **A lost device is replaced, within a bound of new devices over a time;** then the run stops with an error. uwui's desktop host has
  the same bounds, and waits for a device that does not come back at once.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
  [ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **A termination signal ends a run through its `stop` methods; a panic ends it without them,** the last save left as it was.
  ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md))
