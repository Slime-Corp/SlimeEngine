- `slime-presentation`, the engine's presentation of a world: a game says where its camera is
  (`Show::picture`), and `WorldPresentation` opens the views, loads what the world draws, holds game
  time until it is drawn whole, goes on after a lost GPU device, takes the cooked data and the shaders
  that change, rests while the game is paused, and answers tools: views, settings, reports and picking.
  A game adds its sky, its interface and what it draws of its own. The example `overlook` shows a level
  so; `world` and *Hunna Wood* use it, so that agents pick in *Hunna Wood*, and `world` takes the
  shaders that change and holds game time until its yard is drawn.
- `FrameBuilder::set_sky` changes the sky, and `prepare_sky` makes one ahead: the builder keeps the last
  two. `set_priority` orders the meshes that it holds among what else loads.
