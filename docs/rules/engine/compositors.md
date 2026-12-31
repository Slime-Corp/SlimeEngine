# The headless compositors that the checks run in

Concerns: `scripts/check.sh`, `scripts/compositors.sh`, `scripts/compositor-input.py`, `scripts/yuna.sh`, `flake.nix`

A *compositor* is the program that shows windows on Linux; a *headless* one has no screen. This page says which ones the
project's checks run in, and where a new check goes. It concerns `scripts/check.sh`, `scripts/compositors.sh`,
`scripts/compositor-input.py`, `flake.nix`, and every test that opens a window on Linux.

## The checks of every change

- **Every check of `scripts/check.sh` that needs a window runs in Yuna,** the owner's own compositor, which that script starts
  headless, in CI too. `flake.nix` pins it. Its *seat*, a keyboard and a pointer, gives a test a person's keys and pointer where
  it needs them.
  ([ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **Yuna is used wherever it can be,** for [measures](measures.md) too. ([ADR-0337](../../adr/0337-yuna-in-westons-place.md))
- **The checks' compositors run in a private runtime directory** (`XDG_RUNTIME_DIR`), never in the developer's session's.
  ([ADR-0013](../../adr/0013-windowed-smoke-test-in-weston.md))
- **A check of a window that needs no input** is a scenario of the program `crates/slime-app/tests/windowed_lifecycle.rs`, or of
  `windowed_channel.rs` beside it when a tool drives the run through its [development channel](engine-channel.md). Each runs
  in a process of its own, since a process can run one windowed application. A scenario uses the engine's public API alone,
  but to lose the GPU's device or the window's surface on purpose. ([ADR-0024](../../adr/0024-windowed-lifecycle-check-in-weston.md))
- **These programs stay out of `cargo test`'s default run,** and `scripts/check.sh` names them: a test that skipped itself without a
  compositor would hide its own absence. They have no test harness, which would run it on another thread than the main one, the
  only one where a window opens. ([ADR-0024](../../adr/0024-windowed-lifecycle-check-in-weston.md))
- **A window that changes its size** is checked in a Yuna of its own, whose output goes from scale 1 to 2 once the window is open:
  every image drawn is as large as its window, before and after. The other scenarios and the samples stay at scale 1.
  ([ADR-0024](../../adr/0024-windowed-lifecycle-check-in-weston.md))
- **How the screen looks** stays checked by hand; that a prompt shows there is a scenario's, by Yuna's capture of the window. On Windows, where these programs do not run, a window's life is checked by
  hand too, [on a hosted machine](platforms.md). ([ADR-0024](../../adr/0024-windowed-lifecycle-check-in-weston.md),
  [ADR-0363](../../adr/0363-windows-checked-by-hand-on-hosted-machines.md))

## The series

- **The series is five compositors:** Yuna, sway, KWin, Mutter, and X11 through Xvfb. Yuna is the one that the checks run in; each
  other stands for a family: wlroots', KDE's, GNOME's, X11's. ([ADR-0337](../../adr/0337-yuna-in-westons-place.md))
- **The same tests run in each,** on the editor and the sample game. Nothing in them is specific to the
  owner's compositor: a program must work in any, and adapt to what each gives or lacks.
  ([ADR-0195](../../adr/0195-a-series-of-headless-compositors.md))
- **They check** the programs at rest, an agent's session, and how a program adapts: the window's frame, drawn by the compositor or
  by the program; a fractional scale; frames on the compositor's signal, and the times when images show; the clipboard; the
  cursor's shapes. Each run lists the compositor's protocols beside its results.
  ([ADR-0195](../../adr/0195-a-series-of-headless-compositors.md))
- **The table is the check.** [`docs/compositors.md`](../../compositors.md) holds what each compositor gives and what the engine does
  there. `scripts/compositors.sh` observes each row, and fails where an observation differs from its cell, has no row, or is
  missing; a cell that starts with "—" is not observed. A quirk found becomes a row.
  ([ADR-0240](../../adr/0240-the-series-input-its-table-and-its-jobs.md))
- **One program gives a person's input,** `scripts/compositor-input.py`: wlroots' virtual pointer and keyboard for Yuna and sway,
  libei for KWin and Mutter, XTest through `xdotool` for X11. It holds one keyboard and one pointer for the whole session: the
  keys of a device made for one command and gone after it are lost.
  ([ADR-0240](../../adr/0240-the-series-input-its-table-and-its-jobs.md), [ADR-0337](../../adr/0337-yuna-in-westons-place.md))
- **A game minimized** is watched at once in `scripts/check.sh`, and must be at rest. In the series alone, the watch starts a few
  seconds later, past a new state that Mutter gives the window about 3 seconds after, which wakes the game once; the test tells
  what it saw, and the table judges it. ([ADR-0240](../../adr/0240-the-series-input-its-table-and-its-jobs.md))
- **One job of CI for each compositor,** side by side, in a workflow of its own, `compositors.yml`, each within 20 minutes, [the
  limit of every job](ci.md#the-jobs): a failure is named by its compositor. It runs when the platform layer, the windowed loop,
  the series or `flake.lock` change, every week, and on demand.
  ([ADR-0240](../../adr/0240-the-series-input-its-table-and-its-jobs.md))
- **What the series alone needs stays in a shell of its own,** `nix develop .#compositors`, so that the default one does not
  grow. libei is reached from Python, through its C library: nothing of it enters `Cargo.lock`, nor is compiled in the other
  jobs.
  ([ADR-0195](../../adr/0195-a-series-of-headless-compositors.md),
  [ADR-0240](../../adr/0240-the-series-input-its-table-and-its-jobs.md))
- **A display's variable refresh rate** is checked by hand, on the owner's displays: no headless compositor emulates one.
  ([ADR-0195](../../adr/0195-a-series-of-headless-compositors.md))

- **uwui's repository has a series of its own,** on the same five compositors, for its desktop host, whose rows are on
  [its page of platforms](https://github.com/Slime-Corp/uwui/blob/main/docs/platforms.md). Each has its own copy of the tools, without
  what only the other uses. Nothing keeps the copies alike: a fault found in one is told to the other by hand.
  ([ADR-0395](../../adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md))

## Not built yet

- **The engine's series is judged again** as [the engine's port](windows.md) moves Linux onto uwui's windowing layer: its rows are
  then compared before and after.
  ([ADR-0395](../../adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md))

## See also

- [Checks and CI](ci.md): the parts of `scripts/check.sh`, the jobs, their time
- [How times and resources are measured](measures.md): the measures made in Yuna
- [When the engine draws](frames.md): what *at rest* means, and a window that no one can see
- [The platforms that the engine runs on](platforms.md)
