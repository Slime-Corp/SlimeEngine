# 0390. M6d.10a cut in two: what E1 cannot change decided beside it, the crates' names after

- Status: Accepted; supersedes in part
  [0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) (E1's
  place before M6d.10) and
  [0300](0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md)
  (M6d.10a's place, the order of the stage's end)
- Date: 2026-12-26

## Context

[ADR-0300](0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md)
has M6d.10a, what uwui's move needs, run alone after
[E1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#e1--the-elements-contract). E1 has two sessions left, E1b and E1c, one after the
other ([ADR-0388](0388-e1-cut-in-three-centred-on-what-is-wrong-today-speed-measured-only.md)).

- M6d.10a builds nothing: it puts decisions to the owner and records them. E1b writes a prototype on a
  branch of its own, thrown away. They share no code, and M6d.10a loads the machine too little to
  disturb a timed measure.
- Most of M6d.10a's decisions do not depend on what E1 finds. The crates do: the prototype may ask for
  one more, for the signals or for the contract, or for none.
- A name published on crates.io is not given back.
- E1c puts the contract's decisions to the owner, one at a time. M6d.10a's put beside them would ask
  the owner for both at once; E1b asks little.

## Decision

The owner's decision of 2026-12-26.

**M6d.10a is cut in two.**

- **M6d.10a1, beside E1b,** decides what E1 cannot change: how uwui's ADRs are numbered, uwui's own
  colour, its type and first meaning, the matrix of platforms that its CI follows, which repository
  holds the interface's budgets, the engine's series of compositors, and the least of uwui's
  `AGENTS.md` and roadmap.
- **M6d.10a2, after E1c,** decides the crates that leave and their names, the facade's, the reader of the
  system's preferences' and that of the crate that holds the colour among them. Each is then kept on
  crates.io, at the owner's go
  ([ADR-0290](0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md)).

**The order of the stage's end becomes:** E1b with M6d.10a1 beside it, E1c, then M6d.10a2, D1, M6d.11,
M6d.10b and M6d.12, alone. M6d.10a1 holds up no other track; what the plans tie to M6d.10a's beginning
or readiness is tied to M6d.10a2's.

**A decision of M6d.10a1 that E1 contradicts goes back to the owner** at M6d.10a2.

## Alternatives considered

- **One after the other, as planned:** nothing to cut and no decision to take again, but the move comes
  later by most of M6d.10a.
- **M6d.10a whole beside E1b:** the move sooner still, but names chosen, and published for good, for
  crates that the prototype may change.
- **M6d.10a1 beside E1c:** the same time gained, but two sessions asking the owner for decisions at once.

## Consequences

- After E1c, only the crates and their names stand between E1 and D1.
- One session at a time still edits the shared documents: the two write to each other first.
- Where a document says that M6d.10a names a crate, M6d.10a2 does.

## Validation and reconsideration

Read: M6d.10a's deliverables, E1b's and E1c's steps in [`element-contract.md`](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md),
Stage 7's order. Assumed: that E1 changes neither uwui's platforms nor its colour. Proposing another
decision is justified if E1b shows that the contract asks something of either.
