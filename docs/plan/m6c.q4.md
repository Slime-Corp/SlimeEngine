# M6c.Q4 — Fuzzing and crash reports

Beside any other milestone: it draws no new panel.

- **Goal.** The readers of files are fuzzed every week; a crash leaves a report that the user can
  attach to an issue, and loses no work.
- **Crates.** A `fuzz/` package outside the workspace; the programs' start; `slime-editor`'s
  journal.
- **Delivers.** As [ADR-0176](../adr/0176-fuzzing-and-crash-reports.md) decides, and
  [ADR-0215](../adr/0215-the-engine-measured-against-the-market.md) widens: a target for each reader
  of untrusted files, `nix develop .#fuzz`, a few minutes each in CI's weekly run, crashing inputs
  kept and replayed by `cargo test`; the crash report, pointed to at the next start; each bug found
  fixed with its test. The hours of use counted; crashes that are not panics caught too; each step
  carrying its author, a person or an agent, and its time
  ([ADR-0220](../adr/0220-the-roadmap-reshaped-by-the-market.md)); the journal synced to the disk, and
  read past a torn write at its end. Reports stay on the machine, and testers send theirs by hand;
  their sending by the user's choice comes at 0.14.
- **Done when.** Each target ran in CI's weekly run; a program made to panic, and one made to crash
  otherwise, writes its report, and points to it at its next start; a test in CI kills the editor
  at random while it edits and finds no work lost; a journal cut in the middle of an entry opens
  with every whole step; CI is green.
- **How to test.** `nix develop .#fuzz -c cargo fuzz run <target>`; `cargo test --workspace`.
- **Measured.** The weekly run's jobs; the hours of use without a crash, against the quality bar's
  budget.
- **Debt settled.** An editor's journal that grows across recoveries, and read whole as a level
  opens ([`debt.md`](../debt.md)).
