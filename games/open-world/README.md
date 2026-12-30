# open-world

The engine's test game of a realistic open world, through the engine's public API only: Ledger Street, in New Slime, an
American town, the day after a storm. [Its rules](../../docs/rules/engine/test-game-open-world.md) say what it is for,
and [those of its art](../../docs/rules/engine/test-game-open-world-art.md) how it is made.

## The game

At night, the street has no power. The player finds the fuse at the garage, Pruitt's Tire & Auto, goes through the shop
of the filling station, Gelato, to the panel in its back room and puts it in: the lamps, the signs and the hoist work
again. Resting on the bench brings the morning, then the night. The doors of the food mart, the diner, the club, the
laundry, the motel and the others open by hand. One line of text says what E does, that the person carries the fuse, and
whether the run is saved.

| Key | What it does |
|---|---|
| W, A, S, D, by their place on the keyboard | walk |
| Left and right arrows | turn |
| E | use what is within reach, open or close a door |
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

[`assets/place.scene`](assets/place.scene) says where everything stands, by day and by night; each building with what is in
it, each door and the machines that change are scenes of their own, which it places. A piece is a glTF file of
`assets/pieces`; its paints are tiling pictures of `assets/matter`, which the pieces share.

The scripts of `place/` make all three, with Blender:

```sh
export FONTS=<a copy of https://github.com/google/fonts>/ofl     # the letters of the signs
games/open-world/place/make.sh matters [<matter>...]           # the pictures: colour, normal, roughness
games/open-world/place/make.sh pieces [<piece>, or <start>*]...  # the pieces, and what each scene says of them
games/open-world/place/make.sh scenes                            # the scene files, once every piece has been built
games/open-world/place/make.sh whole <file.blend>                # the whole place in one Blender file, to work on a part of it in its place
```

| File of `place/` | What it holds |
|---|---|
| `core.py` | the shapes, the letters, the paints and the export that the others build with; `wear.py`, `apart.py`: how a piece ages, how faces that would flicker are drawn apart |
| `matter.py`, `matters.json` | the pictures of the matters, and which paint wears which |
| `relief.py` | how the ground rises and falls: the ravine that is walked, its paths and its creek, the hills of the town, the interstate's cut |
| `woods.py`, `wood_plan.py` | the wood of the ravine: its pieces, and where each stands |
| `road.py`, `rail.py`, `lane.py`, `street.py`, `yard.py` | the ground, the crossing, the lane, what stands outside, the filling station's yard |
| `buildings.py`, `club.py`, `motel.py`, `fronts.py`, `props.py` | the buildings, their insides, their fronts, what furnishes them |
| `cars.py`, `trees.py`, `usa.py`, `city.py` | vehicles, plants, what such a street holds, the town beyond |
| `catalogue.py`, `build.py` | every piece by its name, and the program that builds them |
| `scene_files.py`, `write_scenes.py` | how a scene file is written, and where everything stands |
| `whole.py` | the whole place in one Blender file, by day, from the scene files |

A change made in the editor is taken back to `write_scenes.py`, which would else write over it.

Pieces and pictures are under CC0-1.0, and are not in git: `assets/sources.tsv` lists them, and
`scripts/fetch-assets.sh` fetches them. A piece built again is not the same file, byte for byte: its new version waits for
a release of the mirror, which the owner agrees to.

## Its parts

- [`open-world-rules`](../open-world-rules/README.md): what happens, without a window.
- This crate: the program, its keys, its camera, its skies, its line of text (`Screen`).
- [`open-world-editor`](../open-world-editor/README.md): its editor.

## Must not

- Hold a rule of the game: what happens is in `open-world-rules`, which no window can change but by its inputs.
- Hold a path of the machine that built it.
