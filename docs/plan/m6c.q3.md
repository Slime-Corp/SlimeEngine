# M6c.Q3 — The hierarchy's search over frames

Beside any other milestone: it draws no new panel.

- **Goal.** A search of a hierarchy of 100 000 entities keeps the editor's interface within its
  budget.
- **Crates.** `slime-editor`.
- **Delivers.** The search spread over frames, its rows shown as they are found, a new search
  ending the one that runs; `editor.hierarchy.100k` measures each frame of a search.
- **Done when.** No frame of a search at 100 000 entities passes the interface's budget on the
  Ryzen 7 5800X; a search spread finds what a search at once finds; CI is green.
- **How to test.** `cargo test -p slime-editor`;
  `cargo run --release -p slime-benches -- editor.hierarchy.100k`.
- **Measured.** The editor's interface during a search.
- **Debt settled.** The search run over the whole world at once ("The hierarchy").
