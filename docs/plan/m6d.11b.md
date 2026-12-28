# M6d.11b — The move

The move itself: uwui's crates already build and pass their tests without a file of the engine's, which `scripts/check.sh uwui` checks.

- **Goal.** uwui's code lives in its repository, and the engine depends on it.
- **Its size** is judged on the list below as it starts: it is cut again, with the owner, if one session cannot hold it.
- **Delivers.**
  - The history of uwui's files filtered from a clone by `git filter-repo`, following their former paths, merged into uwui's repository: checked for personal data,
    authored by the owner's identity alone, under MIT OR Apache-2.0 ([ADR-0214](../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).
    The prototype's branch, `e1c-prototype`, goes with it: Stage 1 takes from it.
  - uwui's pages of rules, `docs/rules/uwui/`, whose links to an ADR are made absolute, as those to the engine's pages, to its debt and to its plan, a hundred or so,
    and those of the crates' READMEs, 156 to `docs/`, which their rustdoc shows; a page not checked says so there too. The three
    [topics of uwui without a page](../adr/README.md#topics-without-a-page) are written first, from their ADRs and the code. **Every ADR stays in the engine's
    repository,** as history. What is uwui's in `docs/plan/` too: [M6d.10b](m6d.10b.md), [M6d.7d3](m6d.7d3.md), [M6d.7d4](m6d.7d4.md).
  - uwui's CI on Linux, Windows and macOS on Apple's chips, and its builds for the web and Android
    ([ADR-0353](../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
  - The engine following uwui by one exact commit ([ADR-0276](../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)): the commit written once and
    checked, `slime-app`'s re-exports for games, the script for a change of both sides, `deny.toml`'s source, both `AGENTS.md` naming the libraries that move
    together, the engine's weekly job against uwui's `main`.
  - `scripts/check.sh` checks by `cargo tree` that, in the engine, `slime-gfx` alone depends on wgpu and `slime-platform` alone on winit; the quality bar's
    [scenario](../quality-bar.md#architecture-and-stability) of a new major version then names that check in place of review.
  - uwui's `docs/platforms.md`: each cell read again, M6d.8d's tests among them, the script that checks it, the rows of uwui's host from
    [`compositors.md`](../compositors.md) ([ADR-0393](../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md)).
  - The benchmarks that need uwui's crates alone, with their counters, and a copy of their harness free of the engine's crates; `ui.tree.look` split, its tree and
    its targets leaving; `render.canvas`, `render.frame` and the `ui.draw` ones stay; the scenarios of architecture and stability that judge uwui's code
    ([ADR-0394](../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)). Those that stay, the examples, and `slime-app`'s copy of
    uwui-render's tests (`crates/slime-app/tests/uwui-fb76b552`) read uwui's fonts and texts of test by their paths: they need them otherwise.
  - The series of compositors in both repositories, each with its rows and its copy of the tools
    ([ADR-0395](../adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md)).
  - uwui's scripts moved: `host-cost.py`, `windows-host-times.ps1`, `subset-fonts.sh`, and `uwui-program.sh`, which then builds a program of uwui's in place of an
    example of the engine's; `screen-reader-check.sh`, with its Python half, in both.
  - uwui's `AGENTS.md`, by the nine points of [ADR-0396](../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md), and its parts of
    `ARCHITECTURE.md`, `debt.md`, `dependencies.md` and `CONTRIBUTING.md`.
  - uwui's roadmap without its account of Stage 6d ([its page](../rules/uwui/repository.md)).
  - What uwui's crates take from the root of this repository: their lines of `.gitattributes`, without which a checkout on Windows changes bytes that tests compare;
    from `flake.nix`, lavapipe, Vulkan's layers, the shell `.#web` and the `SLIME_*` variables that uwui's tests read; `clippy.toml`; `scripts/fetch-dxc.sh`.
  - What stays here and names uwui's files: `scripts/compile-times.sh`, which edits `crates/uwui-types/src/lib.rs`; in `ci.yml`, the licences of
    `crates/uwui/tests/fonts` and the program `application.exe`, shipped in the Windows artifact; the steps that name uwui's crates in every part of `scripts/check.sh`, some 90 lines, and
    in `ci.yml`'s jobs of Windows and macOS: they leave with it, and the part `uwui` and its job end.
  - uwui's files removed here, and every document updated.
- **To put to the owner.** Where a fix that the engine needs before its port is written. Proposed: a branch of uwui's at the move's commit, though ADR-0276 follows
  `main` alone.
- **Refused.** One repository for both, looked at again on 2026-12-28: uwui breaks its API for Pluto before the engine is ported
  ([ADR-0399](../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)), and of the 37 commits that touched both sides from 1 to
  27 December, some 32 were work of the decoupling or of the channel for agents, now done.
- **Risk.** The filtered history must hold no personal data: checked before it is pushed, since the repository is public.
- **Done when.** Both repositories' CI are green; the editor draws as before, in its image tests; the budgets of both are unchanged.
- **Measured.** Both CIs' times; the engine's build time.
