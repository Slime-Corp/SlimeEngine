# How the engine follows uwui, and when it is ported

Concerns: `Cargo.toml`, `scripts/with-uwui.sh`, `.github/workflows/uwui-main.yml`, `crates/slime-app`, `crates/slime-platform`, `crates/slime-editor`

Which uwui the engine is built with, now that uwui, the user-interface library, has [a repository of its own](https://github.com/Slime-Corp/uwui);
how a change of both sides is made; and when the engine moves onto a newer uwui. For whoever changes the engine's dependencies, its
CI, the editor, `slime-app` or `slime-platform`. How the engine drives uwui, as a host of its own, is on [another page](engine-host.md).

## Which uwui

- **The engine names one exact commit of uwui,** by cargo's `rev`, the same on each line of the workspace's manifest. By a branch, a new
  game would be built with a uwui that the engine never tried: cargo ignores the `Cargo.lock` of what a game depends on. `scripts/check.sh`
  checks that every crate of uwui's in `Cargo.lock` comes from this commit, and that the commit is on a branch whose history is never
  rewritten, uwui's `main` or `slime-engine`, so that it can always be fetched.
- **The engine keeps the uwui of its move,** and takes only the fixes that it needs, until [the port](#the-port). It keeps its versions
  of accesskit and rmcp too: a newer one that it needs would bring the port forward, or be a decision of its own.
- **Such a fix is written on a branch of uwui's, `slime-engine`** (owner), which starts from the commit of the move: uwui's `main` goes on
  without the engine. The branch is made with the first fix, protected as `main` is, receives nothing but those fixes, and goes
  away at the port. What the fix corrects is corrected on `main` too, if the fault is there.
- **A game does not name uwui.** It takes `uwui` and `uwui-render` through `slime-app`, which gives them again. Were it to name uwui
  itself, by another form of the same commit even, it would hold two copies, whose types do not meet.
- **The engine's data layer holds nothing of uwui's,** so that a server reads a level without fetching uwui. `scripts/check.sh` checks it.
  What follows uwui is the engine's windowed side, and the cooker, by `uwui-kdl`, uwui's reader of documents.
- **At each new commit of uwui, the engine measures its own budgets again.**

## A change of both sides

- **It takes two commits, uwui's first.** `scripts/with-uwui.sh <a copy of uwui> <command>` runs a command, `scripts/check.sh` among
  them, with the engine built on that copy. Once uwui's commit is pushed, the engine moves its `rev`.
- **accesskit and rmcp move on both sides together:** the types of these two libraries, for screen readers and for agents' tools, cross
  between the engine and uwui. A breaking release of either is taken by a milestone of both projects, uwui first, the engine at its
  next `rev`. Both `AGENTS.md` say so.
- **No job of uwui's CI builds the engine:** it would tie uwui to the engine, or stay red until a port. Once a week, the engine's workflow
  `uwui-main.yml` builds it with uwui's `main`, and records how many commits the engine is behind. It blocks nothing, and fails once
  uwui's Stage 1 breaks its API: being behind is expected until the port.

## Not built yet

- **The data layer may name some of uwui's crates,** those that stand alone, as the log ([why](independence.md#the-boundary)). Until the first, the rule above holds whole. The engine
  may take one before the port, from a second commit, since such a crate depends on nothing of uwui's: the exception to the one commit above. `scripts/check.sh`, which refuses it today,
  changes with the first.
- **uwui on crates.io,** at its [public launch](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/public.md), after its 1.0. Once uwui
  has releases, the commit named is a release's; once they are on crates.io, the engine takes them from there.

### The port

- **One port, after Pluto.** Pluto, the owner's client for driving agents, first runs on uwui on the desktop, on Android phones and on the
  web, which ends [uwui's Stage 5b](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/stages.md). The engine then
  [leaves wgpu](gpu-layer.md), and is ported just after. One port for each of the stages before would port the editor onto an API that
  Pluto is still to change.
- **It takes the editor, the games and the examples** to uwui as it is then, with the versions of accesskit and rmcp that uwui uses, and
  ends when the editor runs whole on it. [What waits for it](stages.md) is listed with the engine's stages.
- **AccessKit will be `uwui-accesskit`'s alone,** the owner decided on 2026-12-30; uwui has not merged it yet. That crate will no longer hand on AccessKit's types, and will speak
  itself to the systems' services of screen readers: the engine tells it of each window, opened, given the keyboard, drawn, closed. The port, which moves to uwui's `main`, brings this; a
  fix taken before it on `slime-engine` does not. The rule above on accesskit then goes, and holds for rmcp alone; so does `accesskit_winit`. If the port still opens the engine's
  windows with winit, Windows asks for more: `WM_GETOBJECT`, the question that a screen reader sends to a window, does not reach a program through winit, so the engine would catch it
  in winit's window itself, as `accesskit_winit` does today. That is `unsafe` code, which [waits for the owner](lints.md#unsafe) where a crate has none.
- **The editor moves panel by panel.** Each panel not yet rewritten is built again as a whole when one signal changes, a count of its
  changes (uwui's `Children::live`).
- **From uwui's Stage 2 on, which follows the port,** a milestone of the engine does the same at the end of each of uwui's stages: it moves
  to that stage's last commit. Between two, the engine moves its commit only for a fix that it needs.
- **A port that outgrows a milestone** is told to the owner before it goes on.

### One windowing layer for both

Today the engine opens its window [with winit](windows.md), and uwui's desktop host with a layer of its own, `uwui-windowing`.

- **uwui's layer is to serve both,** the editor and the games as uwui's applications. The engine moves onto it at a port, before uwui's 1.0:
  it tries the layer before its API is frozen. After the 1.0, the layer has a version of its own, apart from uwui's.
- **`slime-platform` keeps the engine's API,** a thin adapter on the layer. The held cursor and the mouse's raw motion, which the editor
  needs, go into the layer; what games alone need, such as display modes, stays in `slime-platform`.
- **One platform after the other, Linux first.** Each moves once the layer passes, there, the engine's tests of a window's life and its
  budget of pacing. winit leaves the engine with the last.
- **On macOS, the engine stays on winit** until after uwui's 1.0: what is left of uwui's layer there, the keyboard first, waits for it.
- **The clipboard, the input methods and the screen readers come with the layer,** and `slime-platform`'s own go. Until then, the items of
  [`debt.md`](../../debt.md) that winit causes wait.
- **Code of `slime-platform` that moves into uwui** passes under MIT OR Apache-2.0 at that port, [with the owner's go](licence.md).

## See also

- [The engine's colours, and their bridge to uwui's](colour.md)
- [The quality bar](quality-bar.md): the engine's budgets, and uwui's
- [What the engine asks of uwui](../../uwui-needs.md)
