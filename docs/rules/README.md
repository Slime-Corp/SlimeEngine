# The rules in force

One page for each topic: what a change must respect, why, and what was refused. It is the only layer of rules: no other record is written, and Git keeps what a page said before.

- [`engine/`](engine) holds the engine's; [`uwui/`](uwui), those of the library of interfaces, which leave with it at [M6d.11b](../plan/m6d.11b.md).
- `scripts/rules.py <path>` names the pages that concern a file. `scripts/rules.py` alone, which `scripts/check.sh` runs, checks each page's form and length, and that the files and
  the names that its rules cite still exist.
- What an item of the API promises, its figures and its errors are in the rustdoc, not here.

## Changing a rule

- **The page changes in the commit that changes the rule:** the new one in the place of the old one, never beside it. The commit's message says what changed, and why.
- **`(owner)` after a rule:** the owner decided it, and alone changes it. On a page that does not mark them, a rule about architecture, a format, a look, a platform or a dependency is the
  owner's.
- **A decision of the owner's** is put with its options and a recommendation; once taken, it goes on its topic's page, in the commit that applies it, or at once under *Not built yet*.
- **Two rules that contradict each other:** the later is right when that is plain; else ask the owner. Those known are in [`debt.md`](../debt.md#decisions-left-open).
- **A rule that a type, a test or a lint holds leaves the page.** No number of pages is aimed at.

## Pages not checked yet

These pages were written from the [ADRs](../adr/README.md), the records of past decisions, and nobody checked them since. **For a topic of this list, the ADRs that the page cites rule, not the page;**
a milestone that touches one checks its page first, ADRs in hand, then takes away the page's note and its name here.

- Written, not reread by another agent: [engine/characters](engine/characters.md), [engine/dependencies](engine/dependencies.md),
  [engine/editor-agents](engine/editor-agents.md), [engine/editor-core](engine/editor-core.md),
  [engine/editor-journal](engine/editor-journal.md), [engine/editor-look](engine/editor-look.md),
  [engine/editor-play](engine/editor-play.md), [engine/licence](engine/licence.md), [engine/light-ahead](engine/light-ahead.md),
  [engine/lints](engine/lints.md), [engine/market](engine/market.md), [engine/measures](engine/measures.md),
  [engine/physics](engine/physics.md), [engine/quality-bar](engine/quality-bar.md), [engine/stages](engine/stages.md),
  [engine/tiers](engine/tiers.md), [engine/time](engine/time.md), [engine/windows](engine/windows.md),
  [engine/workspace](engine/workspace.md), [engine/worlds-content](engine/worlds-content.md), [uwui/dock](uwui/dock.md),
  [uwui/public](uwui/public.md), [uwui/time](uwui/time.md).
- Drafts, which their author did not finish: [engine/aims](engine/aims.md), [engine/editor-level](engine/editor-level.md),
  [engine/editor-program](engine/editor-program.md), [engine/engine-channel](engine/engine-channel.md),
  [engine/engine-families](engine/engine-families.md), [engine/engine-tools](engine/engine-tools.md),
  [engine/following](engine/following.md), [engine/promises](engine/promises.md),
  [uwui/accessibility](uwui/accessibility.md), [uwui/agent-interface](uwui/agent-interface.md),
  [uwui/agent-protocol](uwui/agent-protocol.md), [uwui/agent-rights](uwui/agent-rights.md), [uwui/budgets](uwui/budgets.md),
  [uwui/canvas](uwui/canvas.md), [uwui/clipboard](uwui/clipboard.md), [uwui/desktop](uwui/desktop.md), [uwui/documents](uwui/documents.md),
  [uwui/fields](uwui/fields.md), [uwui/frame-bar](uwui/frame-bar.md), [uwui/frames](uwui/frames.md), [uwui/host-api](uwui/host-api.md),
  [uwui/input-methods](uwui/input-methods.md), [uwui/input](uwui/input.md), [uwui/linux](uwui/linux.md), [uwui/macos](uwui/macos.md),
  [uwui/mcp](uwui/mcp.md), [uwui/measures](uwui/measures.md), [uwui/motion](uwui/motion.md), [uwui/offer](uwui/offer.md),
  [uwui/parts](uwui/parts.md), [uwui/platforms](uwui/platforms.md), [uwui/preferences](uwui/preferences.md), [uwui/reload](uwui/reload.md),
  [uwui/resume](uwui/resume.md), [uwui/scope](uwui/scope.md), [uwui/screens](uwui/screens.md), [uwui/stages](uwui/stages.md),
  [uwui/start](uwui/start.md), [uwui/state](uwui/state.md), [uwui/styles](uwui/styles.md), [uwui/targets](uwui/targets.md),
  [uwui/text](uwui/text.md), [uwui/themes](uwui/themes.md), [uwui/tree](uwui/tree.md), [uwui/windows-bar](uwui/windows-bar.md),
  [uwui/windows-input](uwui/windows-input.md), [uwui/windows](uwui/windows.md), [uwui/yuna](uwui/yuna.md), [uwui/yuna-failures](uwui/yuna-failures.md).
- In uwui's repository alone: [actions](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/actions.md), [agent-acts](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-acts.md), [widgets](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/widgets.md).

## Writing a page

```markdown
# When the engine draws

Concerns: `crates/app/src/windowed.rs`, `crates/gpu`

Which question this page answers, in a sentence or two.

- **A hidden window holds its frames.** Only what asks from outside gets one, every 100 ms at most: a visible window must stay in step with its display. Refused: a slower timer, which still
  wakes the processor. Checked by `tests/hidden.rs`.

## Not built yet

- **The display's rate** replaces the cap of 60 images a second, with M6c.Q2f. Until then the cap holds.
```

- **A rule is what a change must respect,** and what a newcomer would undo: what holds, with its conditions; why; what was refused, when someone would try it again; what checks it. One to four
  sentences. Groups of rules take `##` headings.
- *Not built yet* says what brings the rule, and what holds until then. An idea is not a rule.
- A page answers one question, in about 1,000 words. Past 1,200, which the check refuses, cut it by question. A rule has one page; a page that needs another's links to it.
- Not on a page: how the code does it, a contract or a figure that the rustdoc states, history, milestones done.
- The links to ADRs, on the pages written before 2026-12-28, tell where a rule comes from. They go as each page is checked, once the page itself says why.
