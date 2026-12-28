# 0410. The rules in force on pages, the reasons in the ADRs

- Status: Accepted; supersedes
  [0281](0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md); supersedes in part
  [0391](0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md) (the ADRs that D1 writes, and what the code's
  comments cite)
- Date: 2026-12-27

**Changed by the owner on 2026-12-28: the last ADR.** The pages are the only layer of rules, and no ADR is written after this one. A decision goes on its topic's page, with its reason and what
was refused, in the commit that applies it; the older ADRs stay as [history](README.md). What this text says of new ADRs, of `scripts/adr-index.py`, removed, and of the ADRs moving with uwui
no longer holds: [the pages' README](../rules/README.md) says how a rule is written and changed.

## Context

ADR-0281 asked for one ADR to read for a topic: a changed decision written whole, and a milestone, D1, that rewrites every topic
spread across amendments before [M6d.11](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d11--the-move) splits the ADRs between two repositories.

Measured as D1 began, on 2026-12-27:

- 398 ADRs in force, 487,000 words. 193 were amended; 134 superseded in part, 65 of them amended too.
- **ADRs written whole did not stay so.** Of the 128 written since ADR-0281, 48 were already changed by a later one, half of these within
  two days. ADR-0282, the first that consolidated a topic, was out of date the next day.
- Rules also hide in statuses, in consequences and in milestones' sheets, where no reader of a *Decision* looks.
- About sixty pairs of rules in force contradicted each other, neither status saying which wins.
- Rewriting the ADRs of 117 topics meant some 200,000 words (estimated) and about 5,800 citations to repoint, 4,200 of them one by one, since
  most old ADRs have several successors.

## Decision

The owner's decision of 2026-12-27.

**The rules in force are on pages, one for each topic, kept up to date:** [`docs/rules/`](../rules/README.md). A rule takes one to three
sentences, says whether it is built, and links to the ADR that decided it. A page is changed in the same change as the ADR that changes its
rule. Its form and its limits are in that folder's README.

**An ADR records one decision and its reasons, and is not rewritten.** One that changes an older one says so in its status, both sides
named: `supersedes`, whole, or `supersedes in part … (what)`. It need not state the topic's whole rule: the page does. `Amends` is no longer
written; the older ADRs keep theirs. A precision decided while a milestone runs goes on the page, or in a new ADR when a newcomer would
question it, never into an older ADR's status.

**The ADR is the decision, the page says where it stands.** Where they differ, the last ADR is right and the page is corrected.

**D1 writes the pages of every topic,** from the ADRs' statuses, decisions and consequences and from the milestones' sheets, before the move.
Each page is checked by another reader against its ADRs. Two rules that contradict each other: the later is taken when it is plainly
meant, the owner asked otherwise.

**Pages stand under the side that they fall to,** `docs/rules/uwui/` or `docs/rules/engine/`; M6d.11 moves uwui's. The citations of the code
and the documents keep naming the ADRs; M6d.11 makes absolute those that cross.

**`scripts/adr-index.py`** writes the pages' index and, in the ADRs' index, the pages that hold each ADR's rules. `scripts/check.sh` runs it: it
fails when an index is not current, when an ADR in force has no page and no line that says why, when a page cites an ADR superseded whole,
when a status names an ADR that does not exist, or when a supersession from ADR-0280 on is not named on both sides.

**Kept from ADR-0281.** A change that users see adds a fragment to `changelog.d/`, named by its section, and never edits `CHANGELOG.md`;
`scripts/changelog.py --merge` moves the fragments into `[Unreleased]` at a release, and `scripts/check.sh` checks their names and form.
`ARCHITECTURE.md` opens with one page, the crates by layer and the main flows. Both scripts are Python on its standard library alone, run by
CI's `Docs` workflow too.

## Alternatives considered

- **One ADR rewritten whole for each topic,** as ADR-0281 had it: one text that decides and tells, but what the figures above show: false within
  days or rewritten at each change, and every citation to move.
- **The ADRs amended alone rewritten,** those superseded in part left: fewer, but the rules still spread.
- **The engine's topics after the move:** the move sooner, but some ninety ADRs hold rules of both sides, and each repository starts better
  with its rules told.
- **Nothing but the index:** each session goes on reading a chain to find what holds.

## Consequences

- An agent or a developer reads one short page for a topic, and an ADR only for a reason.
- A second text to keep: a page may be wrong or late. The script sees that a decision has a place, not that its sentence is right; the review of
  each change does.
- The ADRs' chains stay as they are, for who reads their history.
- Python's packaging does likewise: its
  [specifications](https://packaging.python.org/en/latest/specifications/) are kept up to date, its PEPs tell how they changed.

## Validation and reconsideration

Counted: the figures above, by scripts, from the statuses. Attacked by a reviewer, who proposed this form against the first plan. Tried: three pages
before the others. Another decision is justified if pages are found late or wrong at a stage's audit, or if they grow into copies of the ADRs.
