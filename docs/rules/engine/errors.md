# Errors, logs, assertions, panics and crash reports

Concerns: `crates/slime-app/src/diagnostics.rs`, `crates/slime-app/src/error.rs`, `crates/slime-*/src/error.rs`

How the engine's crates, `slime-*`, tell what went wrong: to their caller, in the log, and after a crash. uwui's crates have
[a page of their own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/errors.md). What an error or a panic does to a game that runs is in [The run](main-loop.md).

## Errors

- **An error or a panic.** What depends on the environment fails with an error: no display, a file that cannot be read, a
  device that refuses. A broken invariant, which only a bug can bring, panics.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Each library crate defines its own error types,** enumerations, so that a caller can match on what went wrong. A few
  public functions still return a text: [known debt](../../debt.md).
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **`Display` and `Error` are derived with `thiserror`,** but in `slime-reflect` and `slime-files`, which write them by
  hand: the first is kept to very few dependencies, the second to none. `slime-serialize`'s `ReadError` is by hand too: its
  message holds the file, the place and the path that are known, a form that the derive cannot give.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md),
  [S1a](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#s1a--safe-files))
- **A dependency's error type never appears in a public error type.** It is kept as the error's `source()`, as a
  `Box<dyn std::error::Error + Send + Sync>`: the cause is still printed, and the dependency can be replaced.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **No engine crate uses a crate of dynamic errors,** such as `anyhow`: callers could no longer match on the failure.
  Examples and tools may, or may return `Box<dyn Error>`.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **An error enumeration is `#[non_exhaustive]` when new cases are expected,** until the engine keeps semantic versioning.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))

## The log

- **Everything goes through the crate `tracing`:** its macros write the log, its spans the profiling.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Only `slime-app` installs what receives the log,** in `init_diagnostics`, which writes it to standard error. A game that
  installed its own first keeps it.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **The default filter hides only what the engine cannot act on.** `DEFAULT_LOG_FILTER` records `info` and above, but for
  modules of dependencies, each named in its documentation with why.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **`SLIME_LOG` replaces that filter whole,** once it holds a directive. The warnings of Vulkan's validation layers, which
  the default hides, show with `SLIME_LOG=info,wgpu_hal=warn`.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **What each level means.** `error`: something failed, and the work asked did not happen. `warn`: something unexpected was
  handled. `info`: the few events of a program's life, a start, a stop, a window created. `debug`: details for an
  investigation. `trace`: what comes at each frame or event.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Values that matter are fields of their own,** `info!(width, height, "resized")`, not only words in the message.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))

## Assertions and panics

- **`assert!` checks what is cheap enough to keep in a release build; `debug_assert!`, what lies on a hot path.** The engine
  has no assertion macro of its own until a need comes that these two cannot meet.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Each panic is in the log too.** `init_diagnostics` installs a hook that logs its message, its place and its thread as an
  `error`, then runs the hook that was there before.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))

## Not built yet

- **A crash leaves a report on the user's machine,** at [M6c.Q4c](../../plan/m6c.q4c.md). The
  editor and the games write a text file in the user's state directory: the panic's message and backtrace, the program's
  version, the system and the machine, the GPU and its driver, the last lines of the log; the user's home directory is
  written `~`. The next start says where the report is. No dependency is added for it. Until then, a panic is only logged.
  ([ADR-0176](../../adr/0176-fuzzing-and-crash-reports.md))
- **The editor's reports go beyond panics,** at the same milestone: they catch the crashes that are not panics too, and
  count the hours of use. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))
- **Nothing leaves the machine but by the user's choice,** offered from version 0.14; until then, testers send their reports
  by hand. Reports and hours of use are then sent anonymous; the user sees what leaves, and can stop it. The editor asks at
  its first start: it says what the data serves, and shows yes as the choice recommended. After a crash, it offers to send
  that report. Nothing is ticked in advance, and no is as easy as yes.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **A game sends its own reports, or statistics, through an optional crate,** if it wants to, and only with the player's
  consent, which the player can withdraw. No milestone holds that crate yet.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))

## See also

- [Lints, unsafe and panics](lints.md): why a panic outside tests is an `expect` that says why
- [The files read and written](files-read.md): a damaged file gives an error, never a panic
- [uwui's errors and open enumerations](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/errors.md): what the engine does with a case of uwui's that it does not know
- [The quality bar](quality-bar.md): the hours of use without a crash
