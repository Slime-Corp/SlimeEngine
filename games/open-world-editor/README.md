# open-world-editor

The editor of [`open-world`](../open-world/README.md): the engine's editor (`slime-editor`), which knows the game's
component types and opens its place, lit as by day. What is arranged there is taken back to the scripts of
[`place/`](../open-world/README.md#the-place), which write the scene files.

```sh
cp games/open-world/assets/place.scene games/open-world/assets/place.scene.meta /tmp/place/
XDG_STATE_HOME=/tmp/place/state cargo run -p open-world-editor -- \
    --level /tmp/place/place.scene --journal /tmp/place/place.journal
```

Without `--level`, it opens the repository's own file, which saving changes. The options are the engine's editor's
(`slime_editor::run`). It cooks the place when its cooked data is missing. Play builds the game's program and runs it on
a new run, saved to Play's own save.

## Must not

- Be a dependency of the game: a shipped game holds nothing of its editor.
