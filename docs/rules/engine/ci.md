# Checks and CI

Concerns: `scripts/check.sh`, `scripts/fuzz.sh`, `.github/workflows`

Where each automated check runs, and what a change of the checks must respect. They are in `scripts/check.sh` and in the workflows
of `.github/workflows/`, which GitHub's machines run: CI, for continuous integration.
[`CONTRIBUTING.md`](../../../CONTRIBUTING.md#checks) says what each job checks.

## One script, here and in CI

- **`scripts/check.sh` runs every automated check** of the definition of done, inside the Nix development shell. CI's Linux jobs
  run that same script in that same shell, with the toolchain and the tools that the repository pins, so that one command does on
  one's own machine what they do. A new check goes into the script.
  ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md))
- **The script has parts, each a job of CI,** side by side; one that fails does not stop the others. Without an argument, the
  script runs them all, one after the other. A check joins the part that it belongs to:
  - `lint`: what reads the code and the documents without running anything;
  - `headless`: the build, the tests, and the runs that need neither a compositor nor the *zone*, the level of the
    sample game, *Hunna Wood*;
  - `windowed`: what needs a compositor, [a headless one](compositors.md);
  - `windowed-vulkan`: the same runs, [by the engine's own Vulkan](gpu-windows.md#what-checks-it), until wgpu leaves Linux;
  - `game`: everything that reads that zone, in a compositor or not;
  - `game-vulkan`: the games [by the engine's own Vulkan](gpu-windows.md#what-checks-it), beside wgpu, as long as `windowed-vulkan`;
  - `vulkan`: the tests that draw without a compositor, which `headless` runs by wgpu, [by the engine's own Vulkan](gpu-backends.md#vulkan-beside-wgpu);
  - `miri`: [`unsafe` code under Miri](lints.md#unsafe), which needs a nightly Rust. A shell of its own holds that Rust, and nothing else is built with it.

  What checks uwui alone is in its own repository.

  ([ADR-0123](../../adr/0123-the-linux-checks-in-two-jobs.md),
  [ADR-0228](../../adr/0228-ci-split-again-each-job-within-20-minutes.md))
- **The checks draw without a GPU,** on drivers that draw on the processor: on Linux, Mesa's lavapipe, which the script names to
  Vulkan's loader, whatever GPU the machine has; on CI's Windows machines, Microsoft's WARP.
  ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md))
- **The sample program of a stage of the roadmap joins the checks once it exists:** they run it, and CI builds it and runs its tests
  on Linux and on Windows. ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md),
  [ADR-0014](../../adr/0014-amend-roadmap-for-stage-2-and-windows.md))
- **A program reads and uses the `interface` example as a screen reader does,** in the `windowed` part, through AT-SPI, the service
  that screen readers use on Linux. It runs on a session bus of its own, so that the desktop's services stay out. Orca and Narrator,
  the screen readers of Linux and Windows, stay the owner's checks by hand.
  ([ADR-0147](../../adr/0147-the-screen-readers-check-in-ci.md))

## Windows

- **What does not compile on Windows shows on Linux:** `lint` runs clippy for Windows too. What fails there only as it runs shows
  in CI's Windows jobs. ([ADR-0015](../../adr/0015-platforms-and-ci.md))
- **The Windows jobs list their checks in the workflow,** apart from the script, since Nix does not run there: rustup installs the
  toolchain of `rust-toolchain.toml`. What does not depend on the platform is checked on Linux alone. Whoever adds a check decides
  whether it runs on Windows too. ([ADR-0015](../../adr/0015-platforms-and-ci.md))
- **A test that cannot run on a platform** is left out of its build by `#[cfg]`, and its file says why, and how the behaviour is
  checked there instead. ([ADR-0015](../../adr/0015-platforms-and-ci.md))

## The jobs

- **CI runs on every push to `main` and every pull request,** and whole once a week.
  ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md),
  [ADR-0188](../../adr/0188-a-light-check-for-documentation.md))
- **GitHub merges nothing into `main` whose `all checks` did not pass** (owner). That last job of CI runs whatever the others did, and fails if one failed, was cancelled,
  or is not in the list that it waits for. So `main` moves by pull requests alone, and a test that fails by chance is run again before the merge. A branch need not hold the last
  `main`: that would run everything again after each merge.
- **Two workflows block nothing:** `uwui-main.yml`, which builds the engine with [uwui's `main`](following.md#a-change-of-both-sides) once a week, and `fuzz.yml`, which
  [fuzzes the readers of files](fuzzing.md) twice a week: what it finds is no fault of the change just pushed.
- **On a pull request, CI's job `changes` says what runs,** never a filter of the workflow: GitHub would wait without end for a required check that a filter kept from
  starting. CI calls the series of [compositors](compositors.md) too, where a change touches what it watches.
- **A change of Markdown files outside `crates/` alone runs the `Docs` workflow instead of the jobs that build,** which is `scripts/check.sh docs`: [the
  documents' checks](documentation.md#what-is-checked). That part needs lychee and Python alone, not
  the development shell. A crate's README is its rustdoc too, whose examples run as tests, so it runs everything. If anything
  else came to read a Markdown file outside `crates/`, CI's filter would have to let that file through.
  ([ADR-0188](../../adr/0188-a-light-check-for-documentation.md))
- **Each job ends within 20 minutes,** the owner's limit. A job over it is debt; the longer timeouts in the workflows are only a
  safety net. Each milestone records its jobs' times in [`measurements.md`](../../measurements.md). GitHub's machines are
  not all as fast, so a job needs room under the limit.
  ([ADR-0175](../../adr/0175-the-quality-bar.md),
  [ADR-0228](../../adr/0228-ci-split-again-each-job-within-20-minutes.md))
- **When a job nears its limit,** the same choice comes back: split the jobs again, or keep the compiled dependencies in a cache, which
  was refused each time. ([ADR-0228](../../adr/0228-ci-split-again-each-job-within-20-minutes.md))
- **Every job builds from nothing.** Three things alone are kept from one run to the next: the sample game's zone, fetched and cooked,
  the build of Yuna, the compositor of the checks, and the inputs that the fuzz targets found.
  ([ADR-0228](../../adr/0228-ci-split-again-each-job-within-20-minutes.md),
  [ADR-0327](../../adr/0327-yunas-build-kept-in-cis-cache-an-exception-to-adr-0228.md))
- **The cooked zone is kept under a key that holds what makes its bytes,** and nothing else: the machine's system and
  processor, and what `scripts/cooked-zone-key.sh` alone lists, the zone's sources, the cooker's crates, the packages that
  the cooker is built from, the toolchain and cargo's settings. A change of the cooker that the key missed would go unseen: the old files would pass the
  cooker's checks and be used again.
  ([ADR-0104](../../adr/0104-the-build-ci-and-measurements.md),
  [ADR-0144](../../adr/0144-the-cooked-zones-key-in-ci.md))
- **Yuna's build is kept under `flake.nix` and `flake.lock`,** which pin it: a change of either builds it again. Every Linux job that needs
  the development shell enters it through `.github/actions/nix-shell`, which imports that build, or makes it when none is kept.
  ([ADR-0327](../../adr/0327-yunas-build-kept-in-cis-cache-an-exception-to-adr-0228.md))
- **An action from a third party is named by its full commit hash,** its release in a comment, so that a moved tag cannot change what
  runs. The workflows may only read the repository. ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md))

## Not built yet

- **A quick check without Nix,** `scripts/check.sh quick`, when the engine opens to contributions, at its 0.14: formatting, clippy, the
  tests that need no GPU and the documentation, with rustup alone. The whole check stays the development shell's and CI's.
  ([ADR-0292](../../adr/0292-a-quick-check-without-nix-when-contributions-open.md))
- **CI on a real GPU,** a Steam Deck at the owner's, beside [the owner's machine that measures while it rests](quality-bar.md#not-built-yet), which is no runner of CI, before
  [Stage 7's criteria are judged](../../plan/m7.6.md). Both will measure what is measured by hand until then.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))

## See also

- [The platforms](platforms.md): what is checked by hand on Windows, and where
- [The quality bar](quality-bar.md): what CI checks of the budgets
- [Reference images](image-tests.md) and [the headless compositors](compositors.md)
- [uwui's repository](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/repository.md): uwui's own checks, on macOS and in a browser among them
