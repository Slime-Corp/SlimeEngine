# 0396. uwui's rules for agents its own and short, written as its code arrives

- Status: Accepted
- Date: 2026-12-26

## Context

uwui's `AGENTS.md` holds 400 words, and says that its code and its rules are elsewhere. After M6d.11, a
session there needs rules, commands and a definition of done.
[ADR-0300](0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md) leaves
the least of them, and of the roadmap, to be decided before the move.

- What they would say is not known yet: the crates' names come at M6d.10a2, the ADRs to cite at D1, the
  element's contract at E1c, the commands at M6d.11.
- Code may come before: the crate of the contract with Yuna, uwui's Y1
  ([ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)).
- M6d.10b, uwui's first session after the move, decides the rules of its code
  ([ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)).
- The engine's `ARCHITECTURE.md`, `debt.md`, `glossary.md`, `dependencies.md` and `CONTRIBUTING.md` hold
  some 107,000 words on both sides.

## Decision

The owner's decision of 2026-12-26.

**uwui's `AGENTS.md` stands alone,** in at most 1,200 words, without sending to the engine's rules. M6d.11
writes it in the change that brings the code. It holds:

1. the project, its state and its licence;
2. what to read before working, and the scope of a session;
3. the commands, their detail in `CONTRIBUTING.md`;
4. the definition of done, the budgets and the page of platforms in it;
5. the rules of architecture: no crate of the engine's; which crates may name wgpu, and a platform; a core
   that runs without a window, a GPU, a clock or a thread of its own; no line for one maker of GPUs;
   nothing at rest;
6. the rules of code, the engine's shortened, until M6d.10b decides uwui's own;
7. one home for each fact, and the rules of documents and commits;
8. what other repositories count on: `main` never rewritten, one commit named by the engine; wgpu, accesskit
   and rmcp taken by both, uwui first
   ([ADR-0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md));
9. when to stop and ask, and the report.

**Until then, one line there:** code written in uwui's repository follows the engine's rules of code.

**The roadmap.** Now: the link to the page of platforms, and the budgets of
[ADR-0394](0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md). At the move: the account
of Stage 6d leaves it, and the scenarios of architecture that judge uwui's code join it.

**The other documents follow their code.** At M6d.11, the parts of the five documents above that speak of
uwui's crates leave with them; a term or a dependency that both use is written in both.

## Alternatives considered

- **Sending to the engine's rules,** as today: one version, but uwui under the rules of a project that it
  must not know, and each session reading what concerns games alone.
- **The engine's file copied:** quick, but rules without object, saves, levels, games, paid at each session.
- **The whole text written now:** ready early, but wrong before it serves.

## Consequences

- Some rules are written in two repositories; a change that both need is made twice.
- M6d.11 grows by the cut of five documents: its size is judged as it begins, and cut if one session cannot
  hold it.

## Validation and reconsideration

Read: both `AGENTS.md`, uwui's plan and roadmap, M6d.11's sheet. Counted: the words of the five documents.
E1c may add a rule to the fifth point. Another decision is justified if 1,200 words cannot hold these points.
