# M6d.11b — The move, its second step: the engine on uwui's repository

[uwui's repository](https://github.com/Slime-Corp/uwui) holds its code, its history, its documents and its own CI since 2026-12-28, the move's first step. Until this one ends, the code is in both, and
nobody changes the engine's copy of uwui's crates nor of its documents, nor uwui's: the two would part. A fix that cannot wait goes into both.

- **Goal.** The engine depends on uwui's repository, and its own copy is gone.
- **Delivers.**
  - The engine following uwui by one exact commit ([ADR-0276](../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)): the commit written once and
    checked, `slime-app`'s re-exports for games, the script for a change of both sides, `deny.toml`'s source, both `AGENTS.md` naming the libraries that move
    together, the engine's weekly job against uwui's `main`.
  - `scripts/check.sh` checks by `cargo tree` that, in the engine, `slime-gfx` alone depends on wgpu and `slime-platform` alone on winit; the quality bar's
    [scenario](../quality-bar.md#architecture-and-stability) of a new major version then names that check in place of review.
  - The engine's side of what the first step copied: `ui.tree.look` split, its tree and its targets gone; `render.canvas`, `render.frame` and the `ui.draw` benchmarks stay, and
    [the scenarios](../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md) that judge uwui's code leave; the engine's rows alone in its series of compositors.
    The benchmarks that stay, the examples, and `slime-app`'s copy of uwui-render's tests (`crates/slime-app/tests/uwui-fb76b552`) read uwui's fonts and texts of test by their
    paths: they need them otherwise.
  - What stays here and names uwui's files: `scripts/compile-times.sh`, which edits `crates/uwui-types/src/lib.rs`; in `ci.yml`, the licences of
    `crates/uwui/tests/fonts` and the program `application.exe`, shipped in the Windows artifact; the steps that name uwui's crates in every part of `scripts/check.sh`, some 90 lines, and
    in `ci.yml`'s jobs of Windows and macOS: they leave with it, and the part `uwui` and its job end.
  - The other parts of the first step that end here: uwui's pages, `docs/rules/uwui/`, and their lines in [the list of pages](../rules/README.md); the files of M6d.10b, M6d.7d3 and
    M6d.7d4 in `docs/plan/`; `crates/uwui/logo`, which uwui keeps at its root; the rows on uwui's host in [`compositors.md`](../compositors.md).
  - uwui's files removed here, once a check says that uwui's repository holds each of them, with no change made since; and every document updated.
- **What the first step found.**
  - *The crates' files are the same, to the byte,* as those of the engine's commit `75ac7667`, but for their READMEs, whose links point at one repository or the other, and thirteen files
    whose comments say "SlimeEngine's" before a path of its documents: in `uwui`, `src/agents.rs`, `src/host.rs`, `src/text/layout.rs` and `tests/questions.rs`; `uwui-agent/tests/request_memory.rs`;
    in `uwui-agent-channel`, `src/lib.rs` and `src/wire.rs`; `uwui-desktop/tests/macos.rs`; `uwui-kdl/src/write.rs`; in `uwui-render`, `build.rs`, `src/lib.rs`, `src/canvas.wgsl` and
    `src/vulkan/device.rs`. `diff -rq crates <uwui's clone>/crates` lists them: any other file in that list was changed since, in one of the two.
  - *The debt:* 91 items of [`debt.md`](../debt.md) have their title in uwui's [`debt.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/debt.md) too. Such an item leaves whole, unless it also
    names `slime-…`, the editor, the renderer, winit or an example of the engine's: that half stays. 28 titles are in uwui's alone. Most are uwui's half of an item cut in two, whose title
    changed with it, as *A secret field's text stays in memory*: the other half stays here. So read uwui's items one by one, and cut here what each holds. This gives the titles of a file, to compare the two:
    `grep -oP '^- \*\*\K.+?(?=[.,:]?\*\*)' docs/debt.md | sort`.
  - *The benchmarks:* `ui.text.*`, `ui.tree.editor`, `ui.tree.list.100k` and `ui.kdl.read` leave whole, with `benches/src/kdl.rs`, `uwui-kdl` in `benches/Cargo.toml`, `Row::per` and their lines of
    `counters.txt`. `ui.tree.look` keeps its three counts of reading, of the look's documents, the shortcuts and the layout, under a new name. Of `benches/src/ui.rs`, `ui.draw.*` need `Editor`,
    `labels`, `latin`, `RUNS`, `times` and `still_counters`; the benchmarks of `devui.rs` and `editor.rs`, the last three. They need `NotoSans.ttf` and `english.txt` from elsewhere than
    `crates/uwui/tests`.
  - *A counter differs between the two builds,* of one benchmark that leaves: `ui.tree.editor`'s bytes, 744 more of 2,490,148 in uwui's, because the engine's build turns on the feature `union` of
    `smallvec`. Nothing in the code differs.
  - *`scripts/fetch-dxc.sh` stays here alone:* no code of uwui's loads DXC, its shaders being kept compiled.
- **To put to the owner.** Where a fix that the engine needs before its port is written. Proposed: a branch of uwui's at the move's commit, though ADR-0276 follows
  `main` alone.
- **Done when.** Both repositories' CI are green; the editor draws as before, in its image tests; the budgets of both are unchanged.
- **Measured.** Both CIs' times; the engine's build time, on a machine at rest: [M6d.11a's](../measurements.md#m6d11a-what-the-move-of-uwui-needs-ci-and-the-engines-build) were disturbed.
