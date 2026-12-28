# M6c.6b — Links between a level's files

It draws panels: after the editor's port onto uwui, and after [M6c.6a3](m6c.6a3.md) and [M6c.5f](m6c.5f.md), whose inspector holds its picker.

- **Goal.** An entity refers to entities of other files.
- **Crates.** `slime-world`, `slime-reflect`, `slime-cook`, `slime-devui`, `slime-editor`.
- **Delivers.** `EntityRef` ([ADR-0112](../adr/0112-levels-saves-and-worlds-for-open-worlds.md)), and its picker in the inspector: an eyedropper in the viewport, a drag from
  the hierarchy, and a search over the parts loaded or not; a prefab made of a selection; Apply to prefab.
  A level [saved under another name](../rules/engine/editor-program.md#not-built-yet), by the system's dialog, with an asset ID and identities of its own.
- **Done when.** An agent links an entity across two parts of the yard. Play's time to control is measured again in a debug build on a level of 100 000 entities in
  parts, to say whether the editor's writing or the game's spawning needs work (the owner, 2026-10-29). CI is green.
- **How to test.** `cargo test -p slime-world -p slime-editor`; the MCP server's session tests.
- **By hand.** The owner links two parts of the zone.
