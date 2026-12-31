- **The engine reads TOML by its own code,** scene files, metadata files and saves, in a fifth of the time that it took. What is wrong in a file is told in plain words, at the same line: a key given
  twice names the line that gave it first. Two mistakes that were let through are refused: a line break beside the `=` of a table in braces, and a dotted key that adds to an array of tables.
