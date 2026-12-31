# AGENTS.md

For AI agents, and binding for everyone who contributes. How to set up, run and check in detail: [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Project

A general-purpose, modular game engine in Rust: runtime, asset pipeline, editor, SDK. Pre-alpha: [`README.md`](README.md) says what works today. Its source is
public under a licence of its own; [uwui](https://github.com/Slime-Corp/uwui), its library of interfaces, MIT OR Apache-2.0, is in a repository of its own, which the engine takes at one commit.
AI agents do most of the work; the owner validates direction and architecture. You remember no past session: the repository tells what you need.

## Where things are

- [`docs/PLAN.md`](docs/PLAN.md): what to do now. Then the milestone's own file, in `docs/plan/`.
- [`docs/rules/`](docs/rules/README.md): the rules in force, a page for each topic. `scripts/rules.py <path>` names the pages that concern a file: read them
  before you change it. Some are not checked yet, and say so: there, the ADRs that they cite rule.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): the parts and the main flows, in one page. Before a crate, its `README.md`.
- [`docs/debt.md`](docs/debt.md): what is missing or wrong, and why. Search it before you report a fault.
- To plan only: [`docs/ROADMAP.md`](docs/ROADMAP.md), [`docs/quality-bar.md`](docs/quality-bar.md) with its budgets, and `docs/minutes-of-play.md`, what each kind of game asks.
- `docs/adr/` is history: why, never what is in force. No new one is written.

The code and its checks are the truth. Where a document and the code disagree, follow the code and say so, unless the document says that the rule is not
built yet.

## Commands

```sh
nix develop
scripts/check.sh --fast                     # before each commit; says what it skipped
scripts/check.sh                            # every check, as CI; before a merge
scripts/check.sh [lint|headless|windowed|windowed-vulkan|game|game-vulkan|vulkan|miri|docs]   # one part
cargo test -p <crate> <test>
cargo run -p slime-cook -- cook examples/assets target/cooked/examples
cargo run --example <name>
cargo run -p hunnawood -- --new --save <file>
cargo run --example editor -- --level <copy> --journal <file>
```

The others are in [`CONTRIBUTING.md`](CONTRIBUTING.md#commands), where new ones go. It runs on Linux, NixOS under Wayland first, and on Windows, which CI checks at each push;
the checks also compile for Windows from Linux. Tests draw on lavapipe, a Vulkan driver on the CPU.

## Traps

- **The game without `--save`** resumes and writes the user's save.
- **The editor** runs on a copy of a level, with a journal of its own: the default journal keeps the user's unwritten steps.
- **The editor and its MCP server** keep keys, layouts, recent levels and crash reports in `XDG_STATE_HOME`: give them another.
- **The MCP server** opens windows: run it in a headless Yuna, the owner's compositor, off the desktop.
- **A new `Cargo.lock` package, a font, an asset**: its licence is checked, and [`docs/dependencies.md`](docs/dependencies.md) lists it.

## Rules everywhere

- Dependencies between crates go one way, as [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md#who-may-depend-on-whom) says. wgpu's types stay in `slime-gfx`, winit's in `slime-platform`.
- accesskit and rmcp, whose types cross between the engine and uwui, are raised on both sides together, uwui first: [how the engine follows uwui](docs/rules/engine/following.md).
- The engine runs without a window, a renderer or sound: core systems never depend on them. The editor is a client: public API only.
- Internal APIs may change freely, nothing is stable before 1.0. The user's files are never lost: [their rules](docs/rules/engine/files-read.md).
- Before a helper, a type or a pattern, search the workspace for one. One way to do a thing: unify two that you find, or report them.
- An abstraction needs a gain today: reuse, or a dependency, an invariant or a test kept apart. Delete dead code and unused parameters.
- Every `unsafe` block has a `// SAFETY:` comment; the first of a crate waits for the owner.
- A fact has one home: a public item's contract in its rustdoc, a rule on its page, a crate's role in its README. Elsewhere, a sentence and a link, without the figure.
- Write for a competent Rust developer new to the project: plain words, each coined term explained where it is used, no past session nor conversation.
- **Never name a game as an inspiration,** nor tell the story, the characters or the world of the owner's games. A game is named only as a bench of measure, in the roadmap's [rivals](docs/ROADMAP.md#rivals)
  and `docs/measurements.md`, with version, settings and date; an engine, wherever it is compared with.
- A change that users see adds a fragment to `changelog.d/`.

## Done

- `scripts/check.sh` passes before the merge, and the program or the example was run and did what was expected.
- New behaviour has a test; the budgets that it touches are measured, and one missed is debt.
- The pages of rules, the README of the crate and the rustdoc say what is now true; what is left is in `docs/debt.md`.
- `docs/PLAN.md` is up to date. The milestone's file is deleted, once what it alone says is on a page or in the debt.
- What was not verified is said, and why.

## Stop and ask

Before a change of architecture, format, look or platform; a new dependency; a request against a rule marked `(owner)` or against the roadmap; a milestone larger than expected or a plan that
turns out wrong; deleting or rewriting much code. Give two or three options in plain terms and a recommendation, one decision at a time. Tags and releases wait for the owner.
