- **A scene file of layout 1 refused for the version of a type is refused once converted too:** `slime-cook upgrade` dropped, without a word, the versions of types that no component of the
  file needs; the record of its first entity now holds them, or the root's if it has none.
