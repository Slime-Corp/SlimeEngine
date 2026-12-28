# How the engine follows uwui, and when it is ported

Concerns: `Cargo.toml`, `crates/slime-app`, `crates/slime-platform`, `crates/slime-editor`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Which uwui the engine is built with once uwui, the user-interface library, has a repository of its own; how a change of both sides is
made; and when the engine moves onto a newer uwui. For whoever changes the engine's dependencies, its CI, the editor, `slime-app` or
`slime-platform`. How the engine drives uwui, as a host of its own, is on [another page](engine-host.md).

- **The engine's data layer holds nothing of uwui's:** `slime-reflect`, `slime-serialize`, `slime-assets` and `slime-world` build
  without it, so that a server reads a level without fetching uwui. `scripts/check.sh` checks it. What follows uwui is the engine's
  windowed side, and the cooker, by `uwui-kdl`, uwui's reader of documents.
  ([ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))

## Not built yet

### From the move on

All of it comes at [M6d.11b](../../plan/m6d.11b.md), when uwui's code leaves this repository. Until then its crates are
members of this workspace.

- **Every ADR stays here, as history** (owner). uwui leaves with its pages of rules, which name an ADR by an absolute link. Split between the two
  repositories, the ADRs would need two numberings and links both ways, for texts that no longer change.
- **The engine names one exact commit of uwui,** by cargo's `rev`, written once, in the workspace's manifest. By a branch, a new game
  would be built with a uwui that the engine never tried. `scripts/check.sh` checks that every crate of uwui's takes this commit, and
  that it is on uwui's `main`, whose history is never rewritten, so that the commit can always be fetched.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md))
- **This holds until uwui is on crates.io,** at its [public launch](../uwui/public.md), after its 1.0. Once uwui has releases, the commit
  named is a release's; once they are on crates.io, the engine takes them from there.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **A game does not name uwui.** It takes `uwui` and `uwui-render` through `slime-app`, which gives them again. Were it to name uwui
  itself, it could hold two copies, whose types do not meet.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md),
  [ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md))
- **A change of both sides takes two commits, uwui's first.** A script points the workspace at a local copy of uwui and runs the checks
  without `--locked`. Once uwui's commit is pushed, the engine moves its `rev`, and `scripts/check.sh` runs locked again.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md))
- **accesskit and rmcp move on both sides together:** the types of these two libraries, for screen readers and for agents' tools, cross
  between the engine and uwui. A breaking release of either is taken by a milestone of both projects, uwui first, the engine at its
  next `rev`. Both `AGENTS.md` say so. ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No job of uwui's CI builds the engine.** Once a week, a job of the engine's builds it with uwui's `main`, and records how many commits
  the engine is behind. It blocks nothing: it will fail once uwui's Stage 1 breaks its API.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### From the move to the port

- **The engine keeps the uwui of its move,** and takes only the fixes that it needs. Where such a fix is written is left to
  [M6d.10b](../../plan/m6d.10b.md), since uwui's `main` will have gone on without the engine.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **It keeps its versions of accesskit and rmcp too.** A newer one that it needs would bring the port forward, or be a decision of its own.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### The port

- **One port, after Pluto.** Pluto, the owner's client for driving agents, first runs on uwui on the desktop, on Android phones and on the
  web, which ends [uwui's Stage 5b](../uwui/stages.md). The engine then [leaves wgpu](gpu-layer.md), and is ported just after.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **It takes the editor, the games and the examples** to uwui as it is then, with the versions of accesskit and rmcp that uwui uses, and
  ends when the editor runs whole on it. [What waits for it](stages.md) is listed with the engine's stages.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The editor moves panel by panel.** Each panel not yet rewritten is built again as a whole when one signal changes, a count of its
  changes (uwui's `Children::live`).
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **From uwui's Stage 2 on, which follows the port,** a milestone of the engine does the same at the end of each of uwui's stages: it moves
  to that stage's last commit. Between two, the engine moves its commit only for a fix that it needs.
  ([ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **A port that outgrows a milestone** is told to the owner before it goes on.
  ([ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md))

### One windowing layer for both

Today the engine opens its window [with winit](windows.md), and uwui's desktop host with a layer of its own, `uwui-windowing`.

- **uwui's layer is to serve both,** the editor and the games as uwui's applications. The engine moves onto it at a port, before uwui's 1.0:
  it tries the layer before its API is frozen. After the 1.0, the layer has a version of its own, apart from uwui's.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **One platform after the other, Linux first.** Each moves once the layer passes, there, the engine's tests of a window's life and its
  budget of pacing. winit leaves the engine with the last.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **On macOS, the engine stays on winit** until after uwui's 1.0: what is left of uwui's layer there, the keyboard first, waits for it.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **The clipboard, the input methods and the screen readers come with the layer,** and `slime-platform`'s own go. Until then, the items of
  [`debt.md`](../../debt.md) that winit causes wait.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **Code of `slime-platform` that moves into uwui** passes under MIT OR Apache-2.0 at that port, [with the owner's go](licence.md).
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))

## See also

- [M6d.11a](../../plan/m6d.11a.md) and [M6d.11b](../../plan/m6d.11b.md): the move, and what it needs first
- [The engine's colours, and their bridge to uwui's](colour.md): what the move changes there
- [The quality bar](quality-bar.md): the budgets measured again as the engine takes a new commit of uwui
- [What the engine asks of uwui](../../uwui-needs.md)
