# Lints, `unsafe` and panics

Concerns: `Cargo.toml`, `crates`, `scripts/lengths.py`, `scripts/lengths.txt`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

What the compiler and clippy refuse in every crate, how to silence a lint, when `unsafe` code is allowed, and how a call that
may panic is written. What is an error and what is a panic is on [the page of errors](errors.md).

## Lints

- **The lints are set once, for every crate,** in `[workspace.lints]` of the root [`Cargo.toml`](../../../Cargo.toml). Each crate
  inherits them (`[lints] workspace = true`), and none has a table of its own. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md),
  [ADR-0282](../../adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md))
- **Warnings while you write, errors in the checks:** `scripts/check.sh` runs clippy and rustdoc with `-D warnings`, so that a broken
  link in the documentation fails too. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **Every public item is documented.** One that returns a `Result` has a section `# Errors`; one that can panic, a section
  `# Panics`. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **A lint is silenced with `#[expect(lint, reason = "…")]`,** never with a bare `#[allow]`: it says why, and fails once the lint no
  longer fires. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **Clippy's default groups apply; `pedantic` as a whole does not,** since noise teaches people to silence lints. A single lint
  joins the table when a real problem shows that it is needed, with a comment saying why.
  ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **Six lints go only on the owner's decision:** `missing_docs`, `unsafe_code`, `missing_errors_doc`, `missing_panics_doc`,
  `undocumented_unsafe_blocks`, `allow_attributes_without_reason`.
  ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))

## Lengths

- **A file holds at most 1,000 lines, and a function 100, tests and benchmarks left out** (owner): past that, nobody reads it whole before changing it. `scripts/lengths.py`
  checks it on Rust code. Those longer when the check came are in `scripts/lengths.txt`, and may only shrink: what is new goes elsewhere. The script
  cannot tell a line raised or added in that list from one that follows what moved: the review looks at each.
  What builds the elements of the editor's window is cut by [its port onto uwui](following.md), the renderer by [M7.6](../../plan/m7.6.md).
- **It bounds a size, not the quality of a cut.** A file is cut by responsibility, never in two halves that must be read together. Refused: a lower bound on
  the size of a file, or a count of fields, which push code around without making it clearer.

## `unsafe`

- **`unsafe` code is allowed for three things only:** to call the operating system or a foreign interface; to reach a
  performance target that a measurement shows safe code cannot meet; in a measuring tool that neither the engine nor its games
  ship. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md), [ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **The first `unsafe` of a crate that has none** is an architecture decision: ask the owner first.
  `grep -rl unsafe_code --include=*.rs crates benches` lists those that hold some.
  ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **It is denied by default, and opened on the smallest possible item,** with `#[expect(unsafe_code, reason = "…")]`, never for a
  whole crate. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))
- **Every `unsafe` block has a `// SAFETY:` comment** that explains why it is sound. Every `unsafe` function has a section
  `# Safety` that states what its callers must guarantee. ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md))

- **CI runs the tests of `unsafe` code under Miri,** Rust's interpreter that finds undefined behaviour, where that code can run
  there: `scripts/check.sh miri`, for `slime-tasks`, in 32 orders of its threads, and `slime-math`. A crate that gains such code joins it.
  `slime-gfx`'s calls of a driver cannot run there: [the validation layers](gpu-backends.md#vulkan-beside-wgpu) judge them. `slime-app`'s calls to the system [do not run there yet](../../debt.md). The benchmarks' allocator, which counts allocations, is exempt.
  ([ADR-0005](../../adr/0005-lints-and-unsafe-policy.md), [ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **`slime-tasks` holds the `unsafe` code of work shared between threads (owner, 2026-12-29),** in one small module; every other crate, physics
  included, reaches the cores through its safe functions. Refused: rayon, six packages with threads of their own, which know nothing of
  [the pool's priorities](tasks.md); and the standard library's scoped threads, started again at each call, 100 µs at best.
- **`slime-gfx` calls Vulkan and Direct3D 12 by `unsafe` code (owner, 2026-12-31),** in [its backends](gpu-backends.md) alone, `crates/slime-gfx/src/native`: what it gives the other crates stays safe.
- **The bench beside Jolt calls C++ (owner, 2026-12-30),** in `crates/slime-physics/reference/src/jolt.rs` alone, a program apart that the engine never holds. `slime-physics` itself has no `unsafe` code.

## Panics

- **Outside tests, a call that may panic says why:** `expect("…")`, whose message names the invariant that it relies on, never a bare
  `unwrap()`, which clippy refuses. In tests, `unwrap()` is allowed.
  ([ADR-0291](../../adr/0291-a-panic-says-why-no-bare-unwrap-outside-tests.md))
- **An `expect` never stands on what comes from outside the program,** as a file: that [returns an error](files-read.md). No lint sees
  it: review checks it, and the tests that damage files catch what review misses.
  ([ADR-0291](../../adr/0291-a-panic-says-why-no-bare-unwrap-outside-tests.md))

## See also

- [The task pool](tasks.md)
- [Checks and CI](ci.md)
