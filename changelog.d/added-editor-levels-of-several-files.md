- The editor opens a level of several files, whole, and changes it: *File > Make a file of the level…*
  adds a file, *Move to a file of the level…* moves what is selected there, and an entity dropped
  beside another in the hierarchy goes to its file. Each is a step, undone as any other. A save writes
  the files that changed and no other, all of them or none: a save that a crash cuts is ended as the
  level opens again, or given up with `--discard` where another program changed one of its files
  since. A part opened alone is refused, its level named (ADR-0383).
- A level's files are in its directory, or in one inside it. The editor neither opens a part that a
  level names elsewhere, by `..`, a whole path or a link, nor ends a save whose record, which comes
  with the level's folder, reaches out of it. A part moved into the directory is found there, by the
  journal of its unsaved steps too. A level that is itself a link out of its
  directory is refused, with the path to open.
- Agents: `editor_history` lists a level's files, the operations `file.new_part` and
  `hierarchy.move_to_file` make one and move the selection there, a command's `file` says which holds
  an entity, and `write_level` names the files written (ADR-0383).
- `Editor::write` gives a `Saved`; `Editor::texts` replaces `Editor::text`; `EditError::SeveralFiles`
  is gone. The editor's journal is at version 3, and those of versions 1 and 2 are read (ADR-0383).
- `slime-cook` refuses a level beside which an editor left the record of a save cut half-way,
  `<level>.writing` (ADR-0383).
