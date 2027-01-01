# M6c.Q4c — Crash reports and the hours of use

What is left of M6c.Q4 (owner, 2026-12-31), after the fuzzing of the readers and [the editor's journal](../rules/engine/editor-journal.md). It draws no new panel.

- **Goal.** A crash leaves a report that the user can attach to an issue.
- **Crates.** The programs' start; `slime-app`'s diagnostics.
- **Delivers.** As [ADR-0176](../adr/0176-fuzzing-and-crash-reports.md) decides, and
  [ADR-0215](../adr/0215-the-engine-measured-against-the-market.md) widens: the crash
  report, pointed to at the next start; the hours of use counted. Reports stay on the machine, and testers send theirs by hand;
  their sending by the user's choice comes at 0.14.
- **Decided (owner, 2027-01-01).** The crashes that are not panics are caught
  [in the program itself](../rules/engine/crash-reports.md#the-report).
- **Done when.** A program made to panic, and one made to crash otherwise, writes its report, and points to it at its next start; each fuzz target ran in CI's
  scheduled run, from `main`; CI is green.
- **How to test.** `cargo test --workspace`.
- **Measured.** The hours of use without a crash, against the quality bar's
  budget.
