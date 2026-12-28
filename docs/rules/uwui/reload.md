# Code and files reloaded in development

Concerns: `crates/uwui`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How a change of an application's code or styles reaches it while it runs, its state kept. `uwui dev` is uwui's development tool,
to be built. It runs `dx`, the Dioxus project's, which compiles a change of Rust into a *patch*; `subsecond`, the same
project's library, has the running program call the functions of the last patch.

- **A running interface takes new style sheets and themes** (`Ui::set_style`), and keeps its state. Texts that do not read change
  nothing: the last good style stays, and each error tells its document and its line. Any host may give them, as the engine from
  its cooker. None does so yet as a file changes: the editor and the dev overlay read their look as they start
  ([known debt](../../debt.md)).
  ([ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))

## Not built yet

All of it comes with uwui's [Stage 1](stages.md), but the web and Android.

### The tool

- **One connection:** the application connects to `uwui dev` alone, which connects to `dx`'s server in its name and passes its
  patches on. The desktop, a web page and Android, through `adb reverse`, take the same path.
  ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))
- **Nothing of it ships.** A release build holds its files, no connection, and no way to be styled again from outside. The client
  and `subsecond` stay in a crate of development tools.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))
- **uwui writes its own client of `dx`'s protocol,** and pins the version of `dx` that it reads: another version changes both the
  client and `uwui dev`. ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))
- **The owner decides each dependency then,** with its version: `subsecond`, a websocket client, what watches the files.
  ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))

### Files

- **`uwui dev` watches them and sends their text.** The application holds no watcher: on the web and Android, it does not see its
  author's files. They are the themes, the style sheets, the shortcuts and the docks that it names; [a game's
  screens](screens.md) from Stage 2. ([ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))
- **Files saved together are applied together:** sent in one message once they have stayed as they are for 50 ms, and applied in one
  call, between two frames. Else a value renamed in a theme would be refused until the sheet that uses it is saved.
  ([ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))
- **A file that does not read keeps the last good style.** Its error, with its file and its line, is shown by the application, by
  `uwui dev`, and in the answer to agents.
  ([ADR-0224](../../adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md))

### Rust

- **A function's body is reloaded by a patch, applied between two frames,** never during one. The client, on a thread of its own, hands
  it over through the host's waker. The host then runs each root's view again: the new body runs, and [each kept
  signal](#what-a-reload-keeps) takes its value back. ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md))
- **A patch is applied only if it names the program's build and its process:** a table made for another program would replace
  functions with wrong ones. ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md))
- **`uwui dev` compiles with line tables alone:** full debug information breaks the [budget of a change seen](budgets.md) at the size
  of a real program. A debugger then sees lines and calls, not variables. `dx` builds in its own folder, so that `cargo build`
  and `cargo run` keep everything. ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md))
- **An application's crates hold no thread-local:** a patch that defines one does not link. uwui reaches its own only through
  functions neither generic nor inlined, else a patch would read an empty copy of its own; a build that ships may inline them.
  ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md))
- **A patch links again the whole crate that changed:** a smaller crate for the interface reloads faster.
  ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md))
- **Stage 1 measures it on Windows and in the engine's host,** where it was not tried, any more than on macOS, the web and
  Android. ([ADR-0212](../../adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))

### What a reload keeps

- **A [signal](state.md) keeps its value if its author names it:** `RwSignal::kept("selected", || 0)`, or `Stored::kept` for a value
  that no closure follows. Its first value comes from the closure, run only when no reload kept one. A signal without a name
  starts again; none is ever matched by the order in which it was made.
  ([ADR-0210](../../adr/0210-signals-named-for-a-reload.md))
- **A name is unique in its [scope](state.md),** the root's, a row's or a dynamic view's: a second one alike panics, at the first run.
  A part that keeps a signal, used twice in one scope, panics so: whether it gets a scope of its own is left to Stage 1.
  ([ADR-0210](../../adr/0210-signals-named-for-a-reload.md))
- **A scope is found again by the keys of its element,** from the window's root down. A key [names the entry
  shown](tree.md), not its place, so that a row moved keeps its values.
  ([ADR-0210](../../adr/0210-signals-named-for-a-reload.md),
  [ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **The value goes through `serde`,** by its fields' names, into the type that the new code has: a field added takes its
  `#[serde(default)]`. A list of signals keeps their values. A value that holds a `std::time::Instant` cannot be kept: it holds a
  time from the clock's start. ([ADR-0210](../../adr/0210-signals-named-for-a-reload.md))
- **What cannot be written or read back starts again, with a note;** so does, dropped, a value that no signal took back, as after
  a new name. ([ADR-0210](../../adr/0210-signals-named-for-a-reload.md))
- **The executor outlives a reload; the view's tasks do not.** What must go on is received through a channel made before the view,
  which gets its receiver in an `Rc`: the new view's task reads the same one, and what was sent meanwhile waits for it. A channel
  made within a view closes with it. What a task took and held across an `.await` is lost.
  ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md))

## See also

- [Signals, live values, tasks and other threads](state.md)
- [uwui's documents in KDL, and their versions](documents.md): an application's files built into it
- [What a change of file does to a running program](../engine/hot-reload.md), in the engine
