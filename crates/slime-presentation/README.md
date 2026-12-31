# slime-presentation

The engine's presentation of a world: what every game does to show its world, done once
(`docs/rules/engine/presentation.md`).

## Role

- `WorldPresentation` is a `slime_app::Presentation`, which a program gives to `slime_app::run`. It opens the views, loads
  what the world draws, holds game time until the world is drawn whole, goes on after a lost GPU device, draws again the
  cooked data that change on disk, and the shaders with its feature `development`, rests while the game is paused unless what it shows still moves, and answers tools: views, settings,
  reports, picking.
- `Show` is what a game adds: `picture` says where the world is seen from, and is all that a game must write. It may add its
  sky, its interface, what it changes in a frame, what it draws besides the world.
- `Stage` is what `Show`'s methods receive: the views' settings and statistics, what is loaded, and the renderer with which a
  game makes objects of its own.

It stands on `slime-app`, the window and the run, and on `slime-world-render`, which builds a frame from a world: neither
knows the other. A program whose presentation differs in more than this, as the editor's, implements
`slime_app::Presentation` itself.

## Entry points

```rust,no_run
use slime_app::{AppConfig, AppError, Context};
use slime_assets::CookedAssets;
use slime_presentation::{WorldOptions, Picture, Show, Stage, WorldPresentation};
use slime_render::Camera;
use slime_world::World;

struct Overlook;

impl Show for Overlook {
    fn picture(&mut self, _: &mut Context, _: &World, _: &mut Stage) -> Result<Picture, AppError> {
        Ok(Picture::seen_from(Camera::default()))
    }
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let assets = CookedAssets::open("target/cooked/examples")?;
let mut presentation = WorldPresentation::new(assets, WorldOptions::default(), Overlook);
let config = AppConfig {
    window: Some(slime_platform::WindowConfig::default()),
    ..AppConfig::default()
};
// The rules, which would spawn the world, in the place of `()`.
slime_app::run(&mut (), &mut presentation, &config)?;
# Ok(())
# }
```

The example `overlook` shows a level so; `world`, two views, an interface and drawings.
