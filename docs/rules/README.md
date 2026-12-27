# The rules in force

One page for each topic: every rule in force on it, in plain words, with the decision that made it. Read the page to know what a
change must respect; follow its link to the [ADR](../adr/README.md) to know why, what was rejected, and the exact words
([ADR-0410](../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md)).

- **The ADR is the decision; the page tells where it stands today.** Where they differ, the ADR that decided last is right: correct the page.
- [`uwui/`](uwui) holds the pages of the user-interface library, which leave with it at
  [M6d.11](../stage-6d.md#m6d11--the-move); [`engine/`](engine), the engine's.
- What an item of the API promises, its figures and its errors are in the rustdoc, not here
  ([one home per fact](../adr/0053-one-home-per-fact.md)).

## Changing a rule

The change that brings an ADR changes the pages of its topics too: the new rule in the place of the old one, never beside it.
Every ADR in force has a rule on a page, or a line in [Decisions without a rule](#decisions-without-a-rule).
`scripts/adr-index.py` checks it, and writes the index below and the pages named in the ADRs' own index.

## Writing a page

```markdown
# When the engine draws

Which question this page answers, in a sentence or two, and the crates concerned.

## In force

- **A window at rest** draws nothing until something asks. ([ADR-0185](../../adr/0185-….md))

## Decided, not built

- **The display's rate** replaces the cap of 60 images a second at M6c.Q2f. ([ADR-0271](../../adr/0271-….md))

## See also

- [The engine's windows](windows.md)
```

- **A rule is what a change must respect.** It says what holds, then why in a few words when a newcomer would undo it. One to three
  sentences; a page stays under about 1,000 words. Groups of rules take `###` headings.
- *In force* is what the code does. What is decided and not built says what brings it and, where it matters, what holds until then.
- **Each rule names its ADR**, the one that decided it last; two when both are needed. A precision decided in a milestone names its
  sheet instead.
- A rule has one page; a page that needs another's links to it.
- No history: neither what the rule was before, nor milestones done.
- Words that the project coined are in the [glossary](../glossary.md).

## Index

<!-- index: written by scripts/adr-index.py --write -->

### The engine

- [A save's file, and what an update keeps](engine/save-files.md)
- [What a save holds](engine/saves.md)
- [When the engine draws](engine/frames.md)

### uwui

- [Layers: menus, lists, dialogs, floating panels](uwui/layers.md)

<!-- end of the index -->

## Decisions without a rule

ADRs in force that hold no rule for a change to respect: their work is done, or later decisions replaced all they said.

| ADR | Why |
|---|---|
