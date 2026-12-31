- The editor's journal is of version 4 (`Editor::JOURNAL_VERSION`): each entry ends with a line `# end`, which says that
  it is whole. A journal of an earlier version is read, then written again; an earlier editor refuses one of version 4.
  `Editor::recover` takes the journal's bytes and keeps none; `Editor::resume` goes on with the journal
  that it recovers ([the editor's journal](../docs/rules/engine/editor-journal.md)).
