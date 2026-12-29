# The documentation: where each fact lives, how it is written and checked

Concerns: `docs`, `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `changelog.d`, `scripts/rules.py`, `scripts/changelog.py`

What a change must do to the documents, and where a fact goes. For whoever writes here, a person or an agent.

## One home for each fact

- **A fact is written once, in its home.** A document that needs a fact held elsewhere says it in one sentence, without its figures, and links to its home: nothing tells whoever changes a fact
  where its copies are.
- **The code first.** What a type, a test, a lint or CI can hold is held there, not in a sentence. A document says only what the code cannot: a rule and its reason, where the project goes, what
  is being done now.

| Home | What it holds | It changes when |
|---|---|---|
| rustdoc | each public item's contract: behaviour, invariants, errors, panics, limits, figures; examples that run as tests | the API does |
| `crates/*/README.md` | the crate's role, dependencies, what it must not do, its entry points | its role does |
| `docs/rules/` | [the rules in force](../README.md), with their reasons | a rule does, in the same commit |
| `docs/ARCHITECTURE.md` | one page: the parts, which may depend on which, the main flows | one of these does |
| `docs/PLAN.md` | one page: what is in progress, what follows, in order | a milestone begins or ends |
| `docs/plan/<milestone>.md` | a milestone to come: goal, out of scope, *done when*, what was tried and failed | it is planned; deleted once done |
| `docs/ROADMAP.md` | direction, the stages to come and what ends each, the open decisions | the owner decides so |
| `docs/quality-bar.md` | the budgets, and the latest measure of each | a budget or a measure does |
| `docs/debt.md` | what is missing or wrong, why it stays, what will settle it | an item is found or settled |
| `docs/checks-by-hand.md` | what the owner alone can check | a milestone adds one; one is made |
| `docs/measurements.md` | how each figure was measured, by milestone and machine | something is measured |
| `docs/minutes-of-play.md`, `docs/uwui-needs.md`, `docs/compositors.md` | what each kind of game asks of the engine; what the engine asks of uwui; what each compositor gives | that does |
| `docs/audits/`, `docs/radar/` | a stage's audit; a reading of what is new outside: history, by date | never |
| `docs/mockups/` | what the editor is to look like | the owner decides so |
| `SECURITY.md` | how a vulnerability is reported | that does |
| `docs/dependencies.md` | each dependency and tool: users, reason, alternative, licence | one is added, removed or repurposed |
| `changelog.d/` | what users see change, gathered into `CHANGELOG.md` at a release | at each such change |
| `CONTRIBUTING.md` | the environment, the commands, how a change is made and reviewed | these do |
| `docs/adr/` | history: [past decisions](../../adr/README.md), up to 2026-12-28 | never |

- **What a finished milestone says and nothing else does** goes to a page of rules, to the rustdoc or to the debt before its file is deleted. Git keeps the file.
- **Every ADR stays here, as history** (owner), those on uwui too, whose pages of rules name one by an absolute link. Split between the two repositories, the ADRs would need two
  numberings and links both ways, for texts that no longer change.
- **No generated book** until there is a guide for the engine's users to publish.

## Writing

- **For a competent Rust developer new to the project:** plain words, one fact a sentence, each term that the project coins explained where it is used. There is no glossary.
- **As the code is now.** No past session, no conversation, no context that the reader cannot see. A partial feature is never presented as complete.
- **What agents read each session stays short:** `AGENTS.md` under 120 lines, `docs/PLAN.md` under 1,500 words.

## The changelog

- **A change that users see adds a fragment,** a file of its own in [`changelog.d/`](../../../changelog.d/README.md), named by its section, and never edits `CHANGELOG.md`: two changes made at
  once do not meet there. At a release, `scripts/changelog.py --merge` moves the fragments into its `[Unreleased]`.

## What is checked

- **`scripts/check.sh docs`** checks the links between Markdown files, those to headings included, by `lychee`, offline; the form of the pages of rules and the lengths above, by
  `scripts/rules.py`; the changelog's fragments, by `scripts/changelog.py`. CI's `Docs` workflow, [the light check of documentation](ci.md), runs it alone when only documents changed.
- **Links to the web are not checked:** they fail for reasons unrelated to the change. A broken one is fixed when someone finds it.
- **The scripts that check documents** use Python's standard library alone, so that this workflow needs no other install.

## See also

- [Checks and CI](ci.md)
- [Audits, releases and the radar](audits.md)
- [uwui's repository](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/repository.md)
