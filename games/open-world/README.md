# open-world

The engine's test game of a realistic open world, through the engine's public API only: a mountain station in an old
quarry, beside a pass road. [Its rules](../../docs/rules/engine/test-game-open-world.md) say what it is for and how it
is made. The place is in plain blocks at true dimensions, until it is finished piece by piece.

## The game

At night, the station has no power. The player finds the fuse, puts it in the panel, and the lamps and the hoist work
again. Resting on the bench brings the morning, then the night. A road closed at both ends and the quarry's walls bound
the place. One line of text says what E does, that the person carries the fuse, and whether the run is saved.

| Key | What it does |
|---|---|
| W, A, S, D, by their place on the keyboard | walk |
| Left and right arrows | turn |
| E | use what is within reach |
| R | start a new run |
| F5, F9 | save, load |
| Escape | quit |

In a development build, F1 to F4 and F6 are [the engine's panels](../../crates/slime-devui/README.md).

## Playing

From the repository's root, the place cooked first:

```sh
scripts/fetch-assets.sh --game open-world
cargo run --release -p slime-cook -- cook games/open-world/assets target/cooked/open-world
cargo run -p open-world                      # resumes the run saved, or starts one
cargo run -p open-world -- --save <file>     # saves to, and resumes from, another file
cargo run -p open-world -- --new             # starts a new run rather than resume the save
cargo run -p open-world -- --day             # new runs start by day
cargo run -p open-world -- --watch           # takes the cooked data and the shaders again as they change
cargo run -p open-world -- --assets <dir>    # reads the cooked data of another directory
cargo run -p open-world -- --frames 120      # closes itself after 120 frames that draw the place
cargo run -p open-world -- --lose-device-at 1    # loses its GPU device after a frame of the place
```

The cooked data is `open-world-assets` beside the program if it is there, or the build directory's
`cooked/open-world`: the program holds no path of the machine that built it. A run is saved as the game stops, to
`open-world/save.toml` of the user's data directory; a run that cannot be saved says so on the screen, and the program
ends in an error. `cargo build -p open-world --no-default-features` leaves the development channel and the panels out.

## The place

[`assets/place.scene`](assets/place.scene) says where each piece stands, by day and by night; the lamps, the pumps, the
gantry, the panel and the person are scenes of their own, which it places. Each piece is a glTF file of
`assets/pieces`, so that a finished one takes the place of its block without a change of the scene.
`place/build_pieces.py` makes the blocks:

```sh
blender --background --factory-startup --python games/open-world/place/build_pieces.py
```

The pieces are under CC0-1.0, and are not in git: `assets/sources.tsv` lists them, and `scripts/fetch-assets.sh` fetches
them.

## Its parts

- [`open-world-rules`](../open-world-rules/README.md): what happens, without a window.
- This crate: the program, its keys, its camera, its skies, its line of text (`Screen`).
- [`open-world-editor`](../open-world-editor/README.md): its editor.

## Must not

- Hold a rule of the game: what happens is in `open-world-rules`, which no window can change but by its inputs.
- Hold a path of the machine that built it.
