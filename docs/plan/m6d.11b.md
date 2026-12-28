# M6d.11b — The move, its second step: the engine on uwui's repository

After [M6d.11b1](m6d.11b1.md), which puts uwui's code in its repository, and soon after: until this step ends, the code is in both.

- **Goal.** The engine depends on uwui's repository, and its own copy is gone.
- **Delivers.**
  - The engine following uwui by one exact commit ([ADR-0276](../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)): the commit written once and
    checked, `slime-app`'s re-exports for games, the script for a change of both sides, `deny.toml`'s source, both `AGENTS.md` naming the libraries that move
    together, the engine's weekly job against uwui's `main`.
  - `scripts/check.sh` checks by `cargo tree` that, in the engine, `slime-gfx` alone depends on wgpu and `slime-platform` alone on winit; the quality bar's
    [scenario](../quality-bar.md#architecture-and-stability) of a new major version then names that check in place of review.
  - The engine's side of what M6d.11b1 copied: `ui.tree.look` split, its tree and its targets gone; `render.canvas`, `render.frame` and the `ui.draw` benchmarks stay, and
    [the scenarios](../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md) that judge uwui's code leave; the engine's rows alone in its series of compositors.
    The benchmarks that stay, the examples, and `slime-app`'s copy of uwui-render's tests (`crates/slime-app/tests/uwui-fb76b552`) read uwui's fonts and texts of test by their
    paths: they need them otherwise.
  - What stays here and names uwui's files: `scripts/compile-times.sh`, which edits `crates/uwui-types/src/lib.rs`; in `ci.yml`, the licences of
    `crates/uwui/tests/fonts` and the program `application.exe`, shipped in the Windows artifact; the steps that name uwui's crates in every part of `scripts/check.sh`, some 90 lines, and
    in `ci.yml`'s jobs of Windows and macOS: they leave with it, and the part `uwui` and its job end.
  - uwui's files removed here, once a check says that uwui's repository holds each of them, with no change made since; and every document updated.
- **To put to the owner.** Where a fix that the engine needs before its port is written. Proposed: a branch of uwui's at the move's commit, though ADR-0276 follows
  `main` alone.
- **Done when.** Both repositories' CI are green; the editor draws as before, in its image tests; the budgets of both are unchanged.
- **Measured.** Both CIs' times; the engine's build time, on a machine at rest: [M6d.11a's](../measurements.md#m6d11a-what-the-move-of-uwui-needs-ci-and-the-engines-build) were disturbed.
