//! Shows a world in a few lines: the examples' yard, seen from above by a camera that stands still.
//! The game says what its world holds, a simulation that spawns the yard, and where it is seen from
//! (`slime_presentation::Show`); the engine does the rest (`docs/rules/engine/presentation.md`): the
//! window's view, the meshes loaded in the background, a lost GPU device, what tools ask. `world`
//! shows the same yard with more: two views, an interface, drawings, the cooked data followed.
//!
//! It reads the cooked data of the directory that its first argument names, or of
//! `target/cooked/examples`, and closes after as many frames as its second one says:
//!
//! ```sh
//! cargo run -p slime-cook -- cook examples/assets target/cooked/examples
//! cargo run --example overlook
//! cargo run --example overlook -- target/cooked/examples 120
//! ```

#[path = "common/assets_directory.rs"]
mod assets_directory;
#[path = "common/yard.rs"]
mod yard;

use slime_app::{AppConfig, AppError, Context, Simulation, SimulationContext};
use slime_assets::CookedAssets;
use slime_math::DVec3;
use slime_platform::WindowConfig;
use slime_presentation::{Picture, Show, Stage, WorldOptions, WorldPresentation};
use slime_render::Camera;
use slime_world::{SceneLibrary, World};

/// The rules: a world that holds the yard, where nothing happens.
struct Yard(SceneLibrary);

impl Simulation for Yard {
    fn start(&mut self, _: &mut SimulationContext<'_>, world: &mut World) -> Result<(), AppError> {
        let yard = self.0.resolve(world.registry(), yard::YARD)?;
        world.spawn_scene("yard", &yard)?;
        Ok(())
    }
}

/// What is seen of it.
struct Overlook;

impl Show for Overlook {
    fn picture(&mut self, _: &mut Context, _: &World, _: &mut Stage) -> Result<Picture, AppError> {
        let mut picture = Picture::seen_from(Camera {
            eye: DVec3::new(6.0, 5.0, 9.0),
            target: DVec3::ZERO,
            ..Camera::default()
        });
        // In full sunlight, 100 000 lux, a white surface shows white.
        picture.exposure = std::f32::consts::PI / 100_000.0;
        Ok(picture)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let directory = arguments
        .next()
        .map_or_else(assets_directory::find, Into::into);
    let assets = CookedAssets::open(&directory)?;
    let options = WorldOptions {
        frame_limit: arguments.next().map(|count| count.parse()).transpose()?,
        how_to_cook: "the comment of examples/overlook.rs says how to cook it".to_owned(),
        ..WorldOptions::default()
    };
    let config = AppConfig {
        window: Some(WindowConfig::default()),
        ..AppConfig::default()
    };
    let mut rules = Yard(SceneLibrary::of(assets.clone()));
    let mut shown = WorldPresentation::new(assets, options, Overlook);
    slime_app::run(&mut rules, &mut shown, &config)?;
    Ok(())
}
