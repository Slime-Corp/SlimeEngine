# M6d.11b1 — uwui's code in its own repository

The first of the move's two steps, cut on 2026-12-28 with the owner; [the second](m6d.11b.md) makes the engine depend on that repository. uwui's crates already build and pass their
tests without a file of the engine's, which `scripts/check.sh uwui` checks.

- **Goal.** uwui's repository holds its code, with its history, its documents and a green CI of its own. Nothing is removed from the engine's repository, which still builds its own copy.
- **Until the second step ends,** nobody changes the engine's copy of uwui's crates nor of its documents: the two would part. A fix that cannot wait goes into both.
- **Delivers,** in uwui's repository:
  - The history of uwui's files filtered from a clone by `git filter-repo`, following their former paths, merged into uwui's repository: checked for personal data,
    authored by the owner's identity alone, under MIT OR Apache-2.0 ([ADR-0214](../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).
    The prototype's branch, `e1c-prototype`, goes with it: Stage 1 takes from it.
  - uwui's pages of rules, `docs/rules/uwui/`, whose links to an ADR are made absolute, as those to the engine's pages, to its debt and to its plan, a hundred or so,
    and those of the crates' READMEs, 156 to `docs/`, which their rustdoc shows; a page not checked says so there too. The three
    [topics of uwui without a page](../adr/README.md#topics-without-a-page) are written first, from their ADRs and the code. **Every ADR stays in the engine's
    repository,** as history. What is uwui's in `docs/plan/` too: [M6d.10b](m6d.10b.md), [M6d.7d3](m6d.7d3.md), [M6d.7d4](m6d.7d4.md).
  - uwui's CI on Linux, Windows and macOS on Apple's chips, and its builds for the web and Android
    ([ADR-0353](../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
  - uwui's `docs/platforms.md`: each cell read again, M6d.8d's tests among them, the script that checks it, the rows of uwui's host from
    [`compositors.md`](../compositors.md) ([ADR-0393](../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md)).
  - The benchmarks that need uwui's crates alone, with their counters, and a copy of their harness free of the engine's crates; `ui.tree.look` split, its tree and
    its targets leaving; `render.canvas`, `render.frame` and the `ui.draw` ones stay; the scenarios of architecture and stability that judge uwui's code
    ([ADR-0394](../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)). Those that stay, the examples, and `slime-app`'s copy of
    uwui-render's tests (`crates/slime-app/tests/uwui-fb76b552`) read uwui's fonts and texts of test by their paths: they need them otherwise.
  - Its series of compositors, with its rows and its copy of the tools
    ([ADR-0395](../adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md)). **Copied last, once the branch `yuna-agent-tools` is merged** (pull request 130):
    it changes `scripts/compositor-input.py`, `scripts/compositors.sh`, `scripts/check.sh`, the clipboard's cells of `docs/compositors.md` and Yuna's pin in `flake.nix`.
  - uwui's scripts moved: `host-cost.py`, `windows-host-times.ps1`, `subset-fonts.sh`, and `uwui-program.sh`, which then builds a program of uwui's in place of an
    example of the engine's; `screen-reader-check.sh`, with its Python half, in both.
  - uwui's `AGENTS.md`, by the nine points of [ADR-0396](../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md), and its parts of
    `ARCHITECTURE.md`, `debt.md`, `dependencies.md` and `CONTRIBUTING.md`.
  - uwui's roadmap without its account of Stage 6d ([its page](../rules/uwui/repository.md)).
  - What uwui's crates take from the root of this repository: their lines of `.gitattributes`, without which a checkout on Windows changes bytes that tests compare;
    from `flake.nix`, lavapipe, Vulkan's layers, the shell `.#web` and the `SLIME_*` variables that uwui's tests read; `clippy.toml`; `scripts/fetch-dxc.sh`.
- **Refused.** One repository for both, looked at again on 2026-12-28: uwui breaks its API for Pluto before the engine is ported
  ([ADR-0399](../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)), and of the 37 commits that touched both sides from 1 to
  27 December, some 32 were work of the decoupling or of the channel for agents, now done.
- **Risk.** The filtered history must hold no personal data: checked before it is pushed, since the repository is public.
- **Done when.** uwui's CI is green on its three systems; its crates' files are the engine's, byte for byte, but for what the move asks and a list says; its image tests, counters
  and budgets are unchanged.
- **Measured.** uwui's CI's times.
