# M6c.6a2b — Some of a level's files

- **When.** Beside any other milestone, once its changes to `slime-editor` are agreed with the sessions that work there.
- **Goal.** Two people work on one level, each in their own files.
- **Crates.** `slime-editor`, `slime-world`, `slime-devui`.
- **Delivers.** On what M6c.6a2a built ([ADR-0383](../adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)): the whole level is shown, and the
  files not opened are locked: nothing in them changes, and they are never written. The file that new entities go to. A part opened with its level. The conversion of
  an earlier layout proposed at opening. Some files written alone, refused when it would cut a move, the missing file named.
- **Done when.** A step that reaches a locked file is refused, the file named, and no save writes one; an entity made goes to the file chosen; CI is green.
- **How to test.** `cargo test -p slime-world -p slime-editor`; the MCP server's session tests.
- **By hand.** The owner moves an entity from one part of the zone to another.
