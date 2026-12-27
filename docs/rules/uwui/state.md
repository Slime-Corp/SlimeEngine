# Signals, live values, tasks and other threads

How an application's state changes its interface, how a value that moves at each frame reaches the screen, what runs the
interface's asynchronous tasks, and how other threads take part. The crate is `uwui`.

## In force

- **Other threads hold one thing of the interface's, its waker** (`Ui::waker`). Any may call it, and it only asks the
  [host](host-api.md), what runs the interface, to wake. The interface itself runs on its host's thread.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md),
  [ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md))

## Decided, not built

All of it comes with uwui's [Stage 1](stages.md), but the adapters for heavy work. Until then, a program
[describes its interface again](tree.md) as its state changes, and runs its tasks itself.

### Signals

- **State changes the interface through signals.** A *signal* is a value that knows what reads it. A view's function runs once. A
  closure given where a value would be, a text, a class, a selection, changes that part of its element alone when a
  signal that it read changes. Where the elements themselves depend on a signal, the program adds
  [a child made again](tree.md), `Children::live`. ([ADR-0205](../../adr/0205-signals-change-uwuis-interface.md),
  [ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **Each signal, handler and task belongs to a *scope*,** what made it: the view, a list's row, a part made again. A list
  disposes of the rows that leave, and a scope disposed cancels what it started. An *effect* is a closure that runs again as
  its signals change: what it made goes when it runs again.
  ([ADR-0205](../../adr/0205-signals-change-uwuis-interface.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **The tree holds the graph of its signals.** A signal that a widget reads by its own `get`, within a call of the tree's, is written
  down too: its change makes that call again. A signal of another tree's is an error, not another value.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **A signal whose scope is gone:** `get` panics, and names where the signal was made and where it was read. `try_get` gives
  none: the call for a task that may outlive its view. A late write is dropped, with a message.
  ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))
- **Stage 1 also settles** a list fed by its changes, by key, at their cost and not the list's; and whether a library serves for
  signals, a dependency that the owner decides. uwui's benchmarks watch the memory that signals take, and the
  allocations of a screen that opens. ([ADR-0205](../../adr/0205-signals-change-uwuis-interface.md))

### Live values

- **What moves at each frame is a *live value*:** a cell of the tree, below the signals, that any thread writes without a lock.
  It keeps its latest value; or the highest since it was last read, so that a meter misses no peak; or a short history.
  ([ADR-0205](../../adr/0205-signals-change-uwuis-interface.md))
- **An element reads it as it is drawn,** once a frame, whoever asks. A change asks for a frame, and draws that element alone
  again: no code of the application's runs, nothing is styled, laid out or allocated.
  ([ADR-0205](../../adr/0205-signals-change-uwuis-interface.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))

### Tasks

- **`spawn` starts a task on the interface's thread;** its future need not be `Send`. The scope that runs the call owns it: once
  that scope is disposed, the task is cancelled and its future dropped, with what it holds. A task started by another
  belongs to its parent's scope. An application closed drops the tasks that still wait.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **The *executor* runs them within a frame, after its input, or at a *wake*,** which draws nothing: the tasks run, then the
  closures that read what they changed; styles, layout and drawing wait for a frame.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md),
  [ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **A task woken outside a frame asks for a wake, not a frame,** as by another thread's message. The wake asks for a frame when
  what changed shows in a tree on screen. A hidden window never draws for it.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **No task holds the interface.** Each is polled once a frame at most, after the closures that the view's own changes touched.
  Woken again in that frame, it waits for the next one and asks for it. One poll takes a bounded number of messages, then
  waits for the next frame: a sender faster than the interface slows the frames, never stops them. Stage 1 sets the
  bound, and whether channels are bounded.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **`sleep` waits on [its clock](time.md),** simulated in tests. uwui starts no thread for its timers: the host waits for the next
  one, and forgets one dropped with its task. A run of `slime-app` without a window waits on its waker alone today: it
  would run no timer. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **Heavy work runs where the application chooses:** tokio, the engine's task pool, a thread. Its result comes back through a
  channel. uwui gives a neutral adapter for it, and tokio's, apart from the core, at Stage 4.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### Other threads

- **They hold a channel's sender, never a signal:** uwui's channel, or tokio's. A task of the view receives, and sets the signals.
  A burst sent between two frames is received in one poll, and the closures that read what it changed run once, after it.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **The interface's thread never waits for them.** Its `Receiver` reads without waiting, and `recv` ends with `None` once every
  sender is gone. One task receives at a time: a second would take the first's wakes. A `Sender` can be cloned and sent to
  any thread; `send` fails with `Closed` once the receiver is gone, and waits only behind another sender that wakes it.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **Batches, parts and keys are the application's messages:** a batch is one message, a part sets one signal, a key names the
  signal that changes. ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))
- **A `Ui` stays on the thread that made it,** for good: the contrary could not be promised after the 1.0.
  ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

## See also

- [Code and files reloaded in development](reload.md): what a reload keeps of signals, tasks and channels
- [The time that motion reads](time.md): when a task's timer ends, `next_frame`, a clock on screen
- [What an agent's act may do beside a person](agent-acts.md): whose change a signal, a task or a channel carries
- [Errors, panics and crash reports](errors.md)
