- The editor loses at most its last milliseconds of work when the machine crashes: each step is forced to the disk as it is made, without
  slowing the editing, and a journal that the crash cut opens with every whole step, where the editor
  refused to open the level. What could not be read is kept in a file beside the journal, and the editor
  says so; so it does when the crash brought back the level's file as it was before its last save ([the editor's journal](../docs/rules/engine/editor-recovery.md)).
- The editor's journal no longer grows by what was saved each time that the editor recovers it, and a long one no
  longer slows the opening of the other copies of its level.
