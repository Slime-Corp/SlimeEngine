# Where a fact is written; how decisions and documents are kept

Which document holds which fact, how a decision is recorded and changed, and what checks the documents. It concerns every
change of this repository, uwui's crates included until they leave it at
[M6d.11](../../stage-6d.md#m6d11--the-move).

## In force

### One home for each fact

- **A fact is written once, in its home.** A document that needs a fact held elsewhere says it in one sentence, without its
  figures, and links to its home: nothing tells whoever changes a fact where its copies are.
  [`AGENTS.md`](../../../AGENTS.md#one-home-per-fact) lists every document, what it holds and when it changes.
  ([ADR-0053](../../adr/0053-one-home-per-fact.md))
- **The API's contracts are in its rustdoc:** what an item does, its invariants, errors, panics and limits, and the figures
  that go with them: sizes, costs, defaults. The code examples there compile and run as tests.
  ([ADR-0053](../../adr/0053-one-home-per-fact.md), [ADR-0007](../../adr/0007-documentation-tooling-and-ci.md))
- **A crate's `README.md`** gives its role, what it depends on, what it must not do, and one or two sentences for each entry
  point, which link to the rustdoc for the rest. ([ADR-0053](../../adr/0053-one-home-per-fact.md))
- **`docs/ARCHITECTURE.md`** tells what crosses crates, without the figures that the rustdoc holds. It opens with one page:
  the crates by layer and the main flows, each told whole below.
  ([ADR-0053](../../adr/0053-one-home-per-fact.md),
  [ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **The project's documentation is Markdown in the repository.** No book is generated from it until there is a guide for
  the engine's users to publish. ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md))

### What to read before a change

- **Before a change on a topic,** read its page of rules, and an ADR only for a reason.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **Before changing a crate,** an agent reads the crate's README, then what
  [the first page of `ARCHITECTURE.md`](../../ARCHITECTURE.md#in-one-page) names: that page, the dependency rules, the
  invariants and ownership, the limits and recovery, and the flow that the change touches. The rest of that file is
  reference, read when a task needs it.
  ([ADR-0299](../../adr/0299-what-an-agent-reads-before-a-crate-the-crates-status-in-its-readme-alone.md))

### Decisions

- **Every architecture decision has an *ADR*,** an Architecture Decision Record, in [`docs/adr/`](../../adr/README.md). A
  change of [`docs/ROADMAP.md`](../../ROADMAP.md) is one: a stage reshaped, merged, reordered or dropped.
  ([ADR-0001](../../adr/0001-record-architecture-decisions.md))
- **The project's owner decides.** Whoever needs the decision proposes the options.
  ([ADR-0001](../../adr/0001-record-architecture-decisions.md))
- **An ADR records one decision and its reasons:** its context, what was decided, the alternatives rejected, and the
  consequences, the cost of reversing it included. ADRs are numbered in the order in which they are accepted.
  ([ADR-0001](../../adr/0001-record-architecture-decisions.md))
- **An accepted ADR is not rewritten.** Do not decide again what one covers: write a new one that changes it. Both statuses
  name the other: the new one `supersedes` the old one, whole, or `supersedes in part … (what)`. `Amends`, in older ADRs, is
  no longer written. The new ADR need not state the topic's whole rule: its page does.
  ([ADR-0001](../../adr/0001-record-architecture-decisions.md),
  [ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **A precision decided while a milestone runs** goes on the topic's page, or in a new ADR when a newcomer would question
  it; never into an older ADR's status. ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **One numbering** serves the engine's decisions and uwui's until M6d.11, in this repository.
  ([ADR-0391](../../adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md))

### The pages of rules

- **The rules in force are on pages,** one for each topic, in [`docs/rules/`](../README.md), whose README gives their form
  and their limits. A rule takes one to three sentences, says whether it is built, and links to the ADR that decided it.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **A page changes in the same change as the ADR** that changes its rule.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **The ADR is the decision,** the page says where it stands. Where they differ, the last ADR is right and the page is
  corrected. ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **A page stands under the side that it falls to,** `docs/rules/uwui/` or `docs/rules/engine/`: uwui's leave with its code.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))

### The changelog

- **A change that users see adds a fragment,** a file of its own in [`changelog.d/`](../../../changelog.d/README.md), named by
  its section, and never edits `CHANGELOG.md`: two changes made at once do not meet there. At a release,
  `scripts/changelog.py --merge` moves the fragments into its `[Unreleased]`. `scripts/check.sh` checks their names and form.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))

### What is checked

- **The indexes of the ADRs and of the pages** are written by `scripts/adr-index.py --write`. Without `--write`, as
  `scripts/check.sh` runs it, it fails when an index is not current; when an ADR in force has neither a page nor a line that
  says why; when a page cites an ADR superseded whole; when a status names an ADR that does not exist; or when a
  supersession from ADR-0280 on is not named on both sides.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))
- **Links between Markdown files,** those to headings included, are checked by `lychee`, offline. Links to the web are not:
  they fail for reasons unrelated to the change being checked. A broken one is fixed when someone finds it.
  ([ADR-0007](../../adr/0007-documentation-tooling-and-ci.md))
- **The scripts that check documents,** `scripts/adr-index.py` and `scripts/changelog.py`, use Python's standard library
  alone. CI's `Docs` workflow, [the light check of documentation](ci.md), runs them too.
  ([ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))

## Decided, not built

- **A crate's status in its README alone,** at M6d.11: the *Status* column leaves the table of crates of `ARCHITECTURE.md`,
  which then changes only when a crate's role or dependencies do. Until then the column stays, so that a file which several
  sessions share is not rewritten meanwhile.
  ([ADR-0299](../../adr/0299-what-an-agent-reads-before-a-crate-the-crates-status-in-its-readme-alone.md))
- **uwui's ADRs leave,** at M6d.11, [with their numbers](../uwui/repository.md#the-decisions). Here, the code and the
  documents go on naming them, by absolute links; `scripts/adr-index.py` takes such a link for what it is; and the README of
  the ADRs says where the missing numbers are.
  ([ADR-0391](../../adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md),
  [ADR-0410](../../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md))

## See also

- [Checks and CI](ci.md)
- [Audits, releases and the radar](audits.md)
- [uwui's repository](../uwui/repository.md)
