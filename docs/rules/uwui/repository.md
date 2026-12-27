# uwui's repository: its rules, its checks, its numbers

Which rules a change of uwui's code follows, how it is checked on macOS, and what the rules, the documents and the decisions of
[uwui's own repository](public.md) are to be once its code moves there from the engine's, at
[M6d.11](../../stage-6d.md#m6d11--the-move).

## In force

### Its rules

- **uwui's code follows the engine's rules of code,** those of the engine's [`AGENTS.md`](../../../AGENTS.md#code-rules), what
  is written in uwui's repository before the move included.
  ([ADR-0396](../../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md))

### Its checks on macOS

- **CI tests uwui on GitHub's hosted Macs:** every crate of uwui's, its desktop host with its channel for agents, and
  `slime-input` and `slime-color`, which uwui uses. [The engine's other crates](../engine/platforms.md#macos) are not built there.
  ([ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md))
- **The tests run on macOS 26,** since most people run it or its successor; in the weekly run, on macOS 15 instead, the oldest
  that uwui supports, which tells when the code calls what an older system lacks.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **`scripts/check.sh lint` compiles and lints the same crates for macOS on Linux,** so that what breaks macOS shows before a
  push. `cargo deny` checks the crates that they use there too.
  ([ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md))

## Decided, not built

All of it comes with M6d.11.

### The rules for agents

- **uwui's `AGENTS.md` stands alone,** in at most 1,200 words, without sending to the engine's rules. It is written in the change
  that brings the code, and holds nine points.
  ([ADR-0396](../../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
  1. the project, its state and its licence;
  2. what to read before working, and the scope of a session;
  3. the commands, their detail in `CONTRIBUTING.md`;
  4. the definition of done, the budgets and [the page of platforms](platforms.md) in it;
  5. the rules of architecture: no crate of the engine's; which crates may name a platform; a core that runs without a window,
     a GPU, a clock or a thread of its own; no line for one maker of GPUs; nothing at rest;
  6. the rules of code, the engine's shortened, until
     [M6d.10b](../../stage-6d.md#m6d10b--uwuis-first-stage-planned), just after the move, decides uwui's own;
  7. one home for each fact, and the rules of documents and commits;
  8. what other repositories count on: `main` never rewritten, one commit named by the engine; accesskit and rmcp, whose types
     cross between the two, taken by both, uwui first;
  9. when to stop and ask, and the report.
- **Some rules are written in both repositories:** a change that both need is made twice.
  ([ADR-0396](../../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md))

### The documents

- **The other documents follow their code:** the parts that speak of uwui's crates in `ARCHITECTURE.md`, `debt.md`,
  `glossary.md`, `dependencies.md` and `CONTRIBUTING.md` leave with them. A term or a dependency that both use is written in both.
  ([ADR-0396](../../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md))
- **uwui's roadmap** loses its account of Stage 6d, and gains [the scenarios of architecture](../../ROADMAP.md#architecture-and-stability) that
  judge uwui's code.
  ([ADR-0396](../../adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md))

### The decisions

- **An ADR that moves keeps its number,** for good. The first that uwui writes after the move is 5001, and the engine goes on from
  its own next number: a number never means two decisions. uwui's index says in one sentence why its numbers jump.
  ([ADR-0391](../../adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md))
- **An ADR lives in one repository.** A topic moves whole, the ADRs that it supersedes with it, so that uwui's history is read
  there alone. An old ADR whose successors fall on both sides goes to uwui. Elsewhere, an absolute link names it.
  ([ADR-0391](../../adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md))
- **A decision that binds both** is written in the repository whose check enforces it; the other links to it.
  ([ADR-0391](../../adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md))

## See also

- [uwui's repository, licence, launch and names](public.md): what moves, and the crates' names
- [Where a fact is written; how decisions are kept](../engine/documentation.md): the ADRs' one numbering until the move
- [The quality bar](../engine/quality-bar.md): in which repository a budget and its benchmark live
- [The headless compositors](../engine/compositors.md): the series that each repository keeps
- [How the engine follows uwui](../engine/following.md), and [uwui's platforms](platforms.md)
