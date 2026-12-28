# M6c.6a3 — What the editor does not know

After [M6c.6a2b](m6c.6a2b.md).

- **Goal.** Opening and saving a level never loses what the program does not know.
- **Crates.** `slime-world`, `slime-serialize`, `slime-editor`.
- **Delivers.**
  - A level holding a component or a field that the program does not know opens, its text written back byte for byte.
  - A reference or a parent into what is missing kept as text, and written back, rather than emptied.
  - A check before writing that the placements of a changed prefab still spawn. Prefabs changed on disk followed; a prefab opened in context.
  - The layout of the files may change until this part ends.
- **To write down.** How what is not known is kept, apart from the editor and from its text: [M7.6](m7.6.md)'s saves, compact and no longer text, keep it whole and
  write it back by the same means.
- **Done when.** A level with an unknown component opened, changed and written back with that component's text unchanged; CI is green.
- **How to test.** `cargo test -p slime-world -p slime-serialize -p slime-editor`.
- **Debt settled.** The editor not following the prefabs that change on disk; what a world loses of references into what is missing.
