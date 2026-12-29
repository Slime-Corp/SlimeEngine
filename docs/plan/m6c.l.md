# M6c.L — The editor's look

- **Goal.** The editor looks and is arranged as its [mock-ups](../mockups/editor/README.md) show, for what
  0.7 holds ([ADR-0374](../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).
- **When.** With the editor's port onto uwui, so that no panel is drawn twice; before M6c.5f.
- **Crates.** `slime-look`, the engine's crate of the editor's look; `slime-editor`; `uwui`, for what
  it holds by then, and its dock.
- **Delivers.** The three themes and the two densities, their values taken from the mock-ups' `look/values.css`
  and each part's own lengths from `look/look.css` into theme files, the only place that holds them from then
  on; tokens of its own for what lies over the view; the rules of the parts, for the parts that
  the editor has; the window's bar, with Play, its menus and the status line; tiles closed and opened whole,
  by a cross, a key, a button of the bar, or a border dragged shut, a map of the tiles; the view's axes in
  its corner; what is empty, waits or fails; the tile that has the keys told from the others. In the dock,
  sides that keep a length, a default with an arrangement for each width, and the layout file's next version,
  which holds what Stage 7's named layouts need. The bar that the window and the editor share
  ([ADR-0376](../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md)), if uwui has it by then; two bars otherwise.
- **Leaves.** Sizes that move, until uwui has them: a tile opens at once. Fields without an edge, a debt
  accepted ([`debt.md`](../debt.md)).
- **Done when.** Each theme's contrasts are checked in CI, the pairs of the mock-ups' `tools/contrast.py`,
  which gains those that it lacks: the edges of fields and of what is chosen, the focus, a menu's item that has
  the keyboard, a bar's fill on its track, links, what is disabled;
  image tests of the window in the three themes and the two densities; an agent closes and opens a tile; the
  editor at rest draws nothing, and its interface keeps its budget; CI is green.
- **How to test.** `cargo test -p slime-editor`; its session in `scripts/check.sh`.
- **By hand.** The owner, in front of the editor and the mock-ups, at 3840 × 2160.
- **Measured.** The interface's CPU and GPU time, before and after.
