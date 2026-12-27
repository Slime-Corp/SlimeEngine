# 0391. An ADR that moves to uwui keeps its number; uwui's own start at 5001

- Status: Accepted; superseded in part by [0410](0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md)
  (the ADRs that D1 writes, and what the code's comments cite)
- Date: 2026-12-26

## Context

At M6d.11, the interface's ADRs join uwui's repository with its code
([ADR-0197](0197-uwuis-repository-public-from-now.md)). How they are numbered there was left to
M6d.10a1 ([ADR-0390](0390-m6d10a-cut-in-two-what-e1-cannot-change-decided-beside-it-the-crates-names-after.md)).

- uwui's crates and `slime-input` cite 139 ADRs; the engine's crates cite 75 of the same.
- The history that `git filter-repo` carries names ADRs by number in its messages.
- The engine writes more than two ADRs a day: 98 from 2026-11-17 to 2026-12-26.
- Before the move, D1 writes one ADR for each topic spread across amendments
  ([ADR-0281](0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md)).
  About seven in ten of the ADR paths that the comments of uwui's code name are of ADRs changed since, at
  least in part.

## Decision

The owner's decision of 2026-12-26.

- **Until M6d.11, one numbering,** this repository's, the ADRs that D1 writes for uwui included.
- **An ADR that moves keeps its number,** for good.
- **uwui's first ADR written after the move is 5001;** the engine goes on from its own next number. A
  number never means two decisions in the two repositories.
- **An ADR lives in one repository.** A topic moves whole, the ADRs that it supersedes with it, so that
  uwui's history is read there alone. An old ADR whose successors fall on both sides, as
  [ADR-0181](0181-uwuis-scope.md), goes to uwui. Elsewhere, an absolute link names it.
- **A decision that binds both** is written in the repository whose check enforces it; the other links
  to it.

M6d.11 carries it out: `scripts/adr-index.py`, in both repositories, takes an absolute link to an ADR of
the other for what it is, where a chain crosses; uwui's index says in one sentence why its numbers jump.
D1 points at the new ADRs from the comments of the code too, not from the documents alone.

## Alternatives considered

- **Numbers kept, both repositories going on from the same next one:** no jump, but ADR-0450 then means
  two decisions, and each mention needs its repository's name, in conversations too.
- **uwui's ADRs numbered again from 0001,** as the owner's other projects are: a clean start, but every
  citation written again, and old commits naming the wrong decision unless their messages change too.
- **uwui's own from 1001 or 2001:** a smaller jump, which the engine's numbers would reach in eight
  months or in two years at today's pace; 5001, in five.

## Consequences

- uwui's numbers have a gap that surprises once.
- The engine's index loses the numbers that left: its README says where they are.

## Validation and reconsideration

Counted: the citations, by a search of the crates; the pace, from the ADRs' dates. Read:
`scripts/adr-index.py`, which refuses today a status that names an ADR absent from its folder. Another
decision is justified if the engine nears 5001.
