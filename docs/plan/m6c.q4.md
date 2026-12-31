# M6c.Q4 — Fuzzing and crash reports

Beside any other milestone: it draws no new panel.

- **Done.** [The readers of files are fuzzed](../rules/engine/fuzzing.md). What follows is what is left.
- **Goal.** A crash leaves a report that the user can attach to an issue, and loses no work.
- **Crates.** The programs' start; `slime-editor`'s journal.
- **Delivers.** As [ADR-0176](../adr/0176-fuzzing-and-crash-reports.md) decides, and
  [ADR-0215](../adr/0215-the-engine-measured-against-the-market.md) widens: the crash
  report, pointed to at the next start. The hours of use counted; crashes that are not panics caught
  too, which asks the owner to choose how
  ([ADR-0220](../adr/0220-the-roadmap-reshaped-by-the-market.md)); the journal synced to the disk, and
  read past a torn write at its end. Reports stay on the machine, and testers send theirs by hand;
  their sending by the user's choice comes at 0.14.
- **Done when.** Each fuzz target ran in CI's scheduled run, from `main`; a program made to panic, and one made to crash
  otherwise, writes its report, and points to it at its next start; a test in CI kills the editor
  at random while it edits and finds no work lost; a journal cut in the middle of an entry opens
  with every whole step; CI is green.
- **How to test.** `cargo test --workspace`.
- **Measured.** The hours of use without a crash, against the quality bar's
  budget.
- **Debt settled.** An editor's journal that grows across recoveries, and read whole as a level
  opens ([`debt.md`](../debt.md)).
