# How a world is shown

Concerns: `crates/slime-presentation`, `crates/slime-app/src/game.rs`

What the engine does for each game to show its world, what a game adds, and what holds whoever writes the presentation, the
part of a program that draws. `slime_app::Presentation` is that part's contract; `slime_presentation::WorldPresentation` is the
one that the engine gives.

## Who does what

- **The engine shows the world, the game says where it is seen from** (owner). A game writes a `Show`, of which only the
  cameras are asked, and adds what it wants: a sky, an interface, drawings, what glows. The engine opens the views, loads what
  the world draws, goes on after a lost GPU device, follows the files that change and answers the tools. Refused: parts that
  each game puts together, since every program that did wrote the same thing and forgot some of it; and cameras placed in the
  level as the only way, which may come later on top.
- **A game that needs another presentation writes it whole** (owner), against `slime_app::Presentation`, which the engine's own
  goes through as well. `slime-app` therefore knows neither the renderer nor `slime-presentation`.
- **What every game needs goes into the engine's presentation, never into one game's `Show`.** A second game that copies
  something from the first is the sign that it belongs there.
- **`Show` reads the world and never writes it,** as every presentation: what it changes, it sends as
  [commands](simulation.md). What an image shows and the world does not hold, as a flame that flickers, is changed in the frame
  or in a material.
- **The editor has a presentation of its own.** Its [views](editor-view.md) are images in panels, each drawn
  again only when what it shows changed, sometimes of a proposal in the level's place, without what the person hid: the engine's
  presentation, one window's image drawn at each frame, has none of it, and would carry it for the editor alone. They share what
  is below: the frame builder, the asset cache, the views.

## Loading

- **Game time is held until the world is drawn whole,** at the start and after a lost device: a character must not walk where
  the player cannot see. The hold is apart from the pause that the player and the tools set.
- **What the first frame must draw is waited for before it** (`Show::first`), the player's character most often: its first
  shadows change the frame's shape, which would be felt in the middle of the load. Everything else loads behind.
- **Before the world was ever shown, a mesh that cannot be loaded stops the run,** and the message says how to cook the data. Once
  it was shown, the run goes on without the mesh, and the log says so: a file broken while a level is edited must not end a play.

## After a lost device

- **The engine's presentation always goes on** with a new device ([the run's rules](gpu-loss.md)). The views' settings are kept,
  those of a view that is not drawn too.
- **What the world hides is loaded again last,** once the world is shown: hidden before the loss, it was in memory, and must show
  at once when it is shown again.
- **A game drops its own GPU objects** in `Show::lost`, every clone of the `Gpu` included, and makes them in `Show::opened`, which
  the start calls too: one path for both. `slime-gfx` logs an error when a clone is still held.

## What tools ask

- **Every view has a name,** by which a tool captures it, picks in it and changes its settings. Two views of one picture never
  share one: the presentation panics, since each keeps its images from frame to frame under its name.
- **An answer to a picking is of the world that drew it.** When another world took its place meanwhile, as a save loaded, the tool is
  told that no answer came: the entity's number would name something else.
- **A picking asked while the game is paused gets the frames that it needs,** and no more: the run rests again after it
  ([frames](frames.md)).

## See also

- [Views](views.md), [what a world draws](world-draws.md), [loading](loading.md)
- [What a change of file does](hot-reload.md)
- [The dev overlay](dev-overlay.md), which a game adds itself
