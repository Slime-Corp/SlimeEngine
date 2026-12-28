# M6c.8 — Panels dragged to dock

After the editor's port onto uwui, since it draws panels. After [Checkpoint B](checkpoint-b.md).

- **Goal.** The user drags panels and tabs to arrange the editor. If the stage runs long, the
  milestone moves to Stage 11, with a change of the roadmap, the regions of M6c.5d
  and the layouts of M6c.5e serving meanwhile.
- **Crates.** `uwui`, in uwui's repository; `slime-editor`.
- **Delivers.** Zones to drop a panel or a tab on, shown as it is dragged; tabs reordered and moved
  by drags, and a button of their own that closes them; floating panels docked again by a drag; a
  least size for each panel. M6c.5e delivered the rest that this milestone once listed
  ([ADR-0174](../adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).
- **Done when.** `uwui`'s tests of the drops' rules; an agent drops a panel on a zone as a drag
  would; CI is green.
- **How to test.** `cargo test -p slime-editor`, and in uwui's repository `cargo test -p uwui`.
- **By hand.** Panels docked by drag on the owner's Linux desktop, and on Windows on a hosted machine.
- **Debt settled.** Tabs without a button that closes them, nor dragged; two panels without a least
  size; a floating panel that docks by "Move to" alone.
