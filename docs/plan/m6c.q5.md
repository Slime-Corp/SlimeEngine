# M6c.Q5 — The audit of Stage 6c

After [M6c.8](m6c.8.md).

- **Goal.** The whole engine examined in every dimension before 0.7.
- **Delivers.** As ADR-0177 decides: the scope, its dimensions and its commit written; a reviewing
  agent for each dimension; each finding verified, ranked, and put to the owner; every budget
  measured again; `cargo-mutants` in the development shell, `dependencies.md` and
  `CONTRIBUTING.md`; the record, `docs/audits/<date>-stage-6c.md`; the fixes done, or planned in
  [`debt.md`](../debt.md).
- **Done when.** The record is written; the fixes that the owner chose are done; CI is green.
- **How to test.** `cargo mutants` over the crates that the audit names; `scripts/check.sh`.
- **Measured.** Every budget of the quality bar.
