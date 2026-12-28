# Errors, open enumerations, panics and crash reports

Concerns: `crates/uwui-*/src/error.rs`, `crates/uwui-desktop/src/crash.rs`, `crates/slime-input`

How uwui's crates tell what went wrong, how their public enumerations stay open, and what `uwui-desktop`, the *host* that
runs an application in windows of its own, does when a run fails. The enumerations of `slime-input`, which leaves this
repository with uwui, follow the same rules.

## Errors, assertions and the log

- **An error or a panic.** What depends on the environment fails with an error: no display, a file that cannot be read, a
  device that refuses. A broken invariant, which only a bug can bring, panics.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Each library crate defines its own error types,** enumerations, so that a caller can match on what went wrong. A
  dependency's error type never appears in a public one: it is kept as the error's `source()`, as a
  `Box<dyn std::error::Error + Send + Sync>`, so that the cause is still printed and the dependency can be replaced.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **`assert!` checks what is cheap enough to keep in a release build; `debug_assert!`, what lies on a hot path.**
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **uwui logs through the crate `tracing`,** by the same levels and with the same fields as
  [the engine](../engine/errors.md). None of its crates installs what receives the log: that is the application's choice.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md),
  [ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))

## Open enumerations

- **Every public enumeration is `#[non_exhaustive]`,** errors included: after uwui's 1.0, a case added to a closed one would
  break every program that matches it. Each crate turns on `#![warn(clippy::exhaustive_enums)]`, which `scripts/check.sh`
  makes an error. ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **One whose cases cannot grow stays closed,** as a button pressed or released, with
  `#[allow(clippy::exhaustive_enums, reason = "…")]`, whose reason says why.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Whoever matches an open one says what an unknown case does,** beside the known ones: nothing drawn, a plain container
  read, a refusal that says so. This holds for programs, for uwui's own crates and for the engine. No compiler tells them of
  a new case: who adds one follows it through uwui's crates by hand and by their tests.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))

## What ends an application's run

- **A panic on the host's thread ends the run without `App::stop`,** nor any other call of the application, whether it came
  from its code, uwui's or the host's: the state that panicked could be written over the last good document. The application
  is not even dropped, since its `Drop` is its code too. Nothing is saved then: what survives is what the application kept
  before. The host lets go of the device and the windows, tells the panic on standard error, and ends the process with
  status 101, `EXIT_PANICKED`. ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md),
  [ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **The panic is caught within each call that the platform makes of the host:** one that left some of these calls would
  abort the process. ([ADR-0298](../../adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md))
- **A failure is not a crash.** When the host fails, or the application's `start`, the run ends cleanly, and the host tells
  why. A panic that follows gives its own status, the failure told all the same.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **A second termination signal, half a second or more after the first, ends the process at once,** with status 130,
  `EXIT_TERMINATED`, and no call of the application, even one that stayed open at the first: to insist always ends a run.
  The next start counts it as a crash.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md),
  [M6d.7a2b3](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7a2b3--crashes-and-panics))

## Crash reports

- **They stay on the machine,** in a directory for each application, named by its identity, in the user's state directory;
  the user's home directory is written `~` in them. A test or a tool that runs an application gives it an `XDG_STATE_HOME`
  of its own, or it writes in the user's.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **They are never a reason to stop:** what fails there is told on standard error, and the run goes on.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **The hook of panics writes nothing,** since a panic within a hook aborts the process, and a write may fail. It keeps what
  a report needs; the host writes the report once it caught a panic that ends the run. A panic that the application catches
  itself, or one on another thread, leaves none: it ends no run.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **A *marker* finds the runs that did not end.** A run makes this file before its window opens, holds its lock, and removes
  it at a clean end; the system lets the lock go however the process ends. A start that finds a marker that no live run holds
  tells it on standard error, with where the system may keep its own report, counts a crash, then removes it.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **The hours of use are never overstated.** A run that was killed counts no time, its length unknown, and markers are
  counted before they are removed. What a later version wrote, a marker or the count, is left as it is, and so is a count
  that does not read: nothing is counted then.
  ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))

## Not built yet

- **How uwui's errors are written,** derived with `thiserror` or by hand, is set at
  [M6d.10b](../../plan/m6d.10b.md). Until then they are derived, but in `uwui-kdl`, which
  depends on nothing; some others are written by hand: [known debt](../../debt.md). `uwui-types`, the crate of shared types
  that [M6d.11a](../../plan/m6d.11a.md) makes, writes its own by hand.
  ([ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **A panic in a widget is caught by the host, never by uwui,** with uwui's first stage. The interface, a `Ui`, is then only
  dropped. uwui drops each state, each description and each signal in a catch of its own, and `Ui::close` tells how many
  panicked again. For this, a state never leaves the tree while a call runs, `unmount` included. Not contained, beside what
  [the contract with Yuna](yuna.md) names: a state that holds two values that both panic as they go, and a program built to
  abort at a panic. ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))
- **The last lines of the log** join a report once uwui keeps a log of its own; until then, the report says that none is
  kept. ([ADR-0306](../../adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md))
- **Whether a second process writes *minidumps*,** which would tell a crash that is not a panic, is decided later, on
  figures: its wakes at rest, its memory beside a blank window's, the symbols to keep for each build.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))

## See also

- [uwui's desktop host](desktop.md): an application's calls, and what closes its windows
- [Signals, live values, the executor and threads](state.md): a signal whose scope is gone
- [The contract between uwui and Yuna](yuna.md), the owner's compositor: what it does when an interface fails
