# slime-tasks

The engine's task pool: the threads on which the engine computes, with a priority for the work that
a frame waits for ([ADR-0107](../../docs/adr/0107-the-execution-model.md)).

## Status

Partial. One pool of threads, started by the first task, as many as the machine's logical cores but
one, at least one; tasks of two priorities, *frame* and *background*, a free thread taking a frame
task first, background tasks never holding every thread of a pool of two or more; items computed in
parallel, borrowed from the caller if need be, the calling thread taking its share; teams, threads that
stay awake from one stage of a work to the next. No dependencies
between tasks, no work stealing: Stage 7's job system grows them from this pool when a measurement asks
for them.

## Role

- Runs the engine's compute work: the loads of cooked data, the sky's environment, the cooker's
  encoding. No crate of the engine starts threads that compute; one that only waits, as the thread
  that submits the copies to the GPU, says why in its rustdoc (ADR-0107).
- Keeps a thread free for the work that the frame being made waits for, whatever the background
  holds, in a pool of two threads or more: on a machine of one or two logical cores, the pool's one
  thread runs both.

## Entry points

```rust
use slime_tasks::Priority;

// A load's task, which no frame waits for.
slime_tasks::run(Priority::Background, || {
    // Read and decode a cooked file...
});
// The items of a computation that this frame waits for, in order, the calling thread taking its
// share: here, sixteen squares.
let squares = slime_tasks::map(Priority::Frame, 0..16, |index| index * index);
assert_eq!(squares[15], 225);
// An array changed in place, a block of it at a time.
let mut heights = vec![1.0; 1000];
slime_tasks::map(Priority::Frame, heights.chunks_mut(256), |block| {
    for height in block {
        *height *= 0.5;
    }
});
assert!(heights.iter().all(|&height| height == 0.5));
```

- `run(priority, task)` queues a task, which a free thread runs once.
- `map(priority, items, work)` computes `work(item)` for each item on the pool and on the calling
  thread, and gives the results in order. Both may borrow from the caller. It finishes when called from a
  task too.
- `team(priority, threads, work)` runs `work` on the calling thread, with so many threads at most beside it that stay awake until it
  returns. The `Team` that it is given has `map`, as above, and `rounds`, for hundreds of short stages that each wait for the one before. For a
  work of a few milliseconds cut in many parts, as a step of physics: `map` wakes sleeping threads at each call, which takes 5 µs.
- `threads()` says how many threads the pool has.
- `Priority`: `Frame` or `Background`.

The documentation of each item holds its contracts.

## Dependencies

None: the standard library alone, at the bottom of the workspace, so that every crate can use it.

## `unsafe` code

In `src/shared.rs` alone, whose documentation gives the rule that makes it sound: the compiler cannot
follow what a caller lends to other threads. `scripts/check.sh miri` runs the crate's tests under Miri.

## Must not

- Depend on any crate, of the engine's or not: every crate that computes depends on it.
- Let a task wait for another task, which could be queued behind it; `map` takes its items itself
  while it waits.
