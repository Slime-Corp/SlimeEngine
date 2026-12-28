# M6c.5f — The inspector

After the editor's port onto uwui, since it draws panels. After [M6c.L](m6c.l.md).

- **Goal.** The user changes the components of what is selected in an inspector, and keeps a value
  of the running game.
- **Crates.** `slime-devui`, `slime-editor`.
- **Delivers.** `slime-devui`'s builder of an entity's components made public, and the inspector
  on it: components added and removed; several entities selected, a mixed value shown as "—", a
  check box's third state; overrides marked by a dot and a bold label, Revert and Apply for each
  field, in its label's menu ([ADR-0374](../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)); driven fields read-only; the interim world panel retired. "Keep this value", placed here by
  the owner on 2026-10-29: a value read in the game that Play runs made a step of the level; its
  design decides what a step keeps, a field's value, a component's or an entity's.
- **Done when.** An agent reverts an override and keeps a value of the running game; image tests of
  the inspector; CI is green.
- **How to test.** `cargo test -p slime-devui -p slime-editor`.
- **By hand.** The inspector, read by Orca on Linux and by Narrator on a Windows PC.
- **Debt settled.** A check box without a third state; an entity that a run created, wrote into its
  level and destroyed coming back
  ([ADR-0124](../adr/0124-driven-components-keys-and-created-entities-in-levels.md)), which a value
  that the editor keeps settles.
