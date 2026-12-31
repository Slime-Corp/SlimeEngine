# M6c.Q4b — The editor's journal loses no work

The first half of what was left of M6c.Q4 once [the readers of files were fuzzed](../rules/engine/fuzzing.md) (owner, 2026-12-31). [M6c.Q4c](m6c.q4c.md) follows it. It draws no new panel.

- **Goal.** No crash, of the editor or of the system, costs work that was done.
- **Crates.** `slime-editor`: its journal, and how a level opens.
- **Delivers.**
  1. A journal whose last entry was cut opens with every whole step; what is left out is told to the person, and never erased in silence.
  2. The journal is forced to the disk soon enough for a crash of the system to lose no work. What it costs to editing is measured before the moment is
     chosen, and [the budgets](../quality-bar.md) hold.
  3. It no longer grows without end from one recovery to the next, and opening a level no longer reads it whole several times.
  4. A test in CI kills the editor at moments drawn at random while it edits, and finds no work lost; its seed is fixed or shown.
- **Out of scope.** Crash reports and the hours of use: M6c.Q4c.
- **Done when.** Each of the four has a test that failed before; the reader of journals was fuzzed with the new version; CI is green.
- **How to test.** `cargo test -p slime-editor`; `nix develop .#fuzz -c scripts/fuzz.sh 60 journal`.
- **Measured.** A step's cost on the editor's thread, before and after, on an NVMe disk; opening a level whose journal is long.
- **Debt settled.** In [`debt.md`](../debt.md): the journal handed to the system but not forced to the disk, the one that grows across recoveries, the one whose last entry
  is torn, and the promise that no test holds on `sync_data`.
