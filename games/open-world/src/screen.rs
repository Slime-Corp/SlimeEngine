//! What the player sees of the game: the camera behind the person, the sky and the exposure of the time
//! of day, and the line that tells what they can do. It reads the world and never writes it.

use open_world_rules::{Look, Time, actions::LOOK, ground_height, obstacles_near, person, station};
use slime_app::{AppError, Context};
use slime_assets::AssetId;
use slime_gfx::RenderTarget;
use slime_math::{DVec2, DVec3};
use slime_presentation::{Picture, Show, Stage};
use slime_world::{Entity, Meshes, World};

use crate::line::{self, Line};
use crate::{camera, light};

/// The name of the view, by which a tool captures it and changes its settings.
const VIEW: &str = "person";

/// What the game adds to the engine's presentation of its world.
pub struct Screen {
    line: Line,
    /// What the line says of the world as the image shows it.
    said: String,
}

impl Screen {
    /// What the player sees, before the first image.
    pub fn new() -> Self {
        Self {
            line: Line::new(),
            said: String::new(),
        }
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl Show for Screen {
    /// The person's meshes, which the first image shows.
    fn first(&self, world: &World) -> Vec<AssetId> {
        let below = |entity: Entity, root: Entity| {
            std::iter::successors(Some(entity), |&entity| world.parent(entity)).any(|at| at == root)
        };
        let Some((person, _)) = person(world) else {
            return Vec::new();
        };
        let meshes = world.query::<&Meshes>();
        meshes
            .filter(|&(entity, _)| below(entity, person))
            .flat_map(|(_, meshes)| meshes.ids.iter().copied())
            .collect()
    }

    /// Makes both skies ready, so that the night's end waits for none.
    fn opened(
        &mut self,
        _: &mut Context,
        world: &World,
        stage: &mut Stage,
        _: bool,
    ) -> Result<(), AppError> {
        for time in [Time::Night, Time::Day] {
            stage.prepare_sky(&light::sky_light(world, time), light::sky(time).0)?;
        }
        Ok(())
    }

    fn picture(
        &mut self,
        ctx: &mut Context,
        world: &World,
        _: &mut Stage,
    ) -> Result<Picture, AppError> {
        self.said = line::says(world);
        let feet = person(world)
            .and_then(|(person, _)| world.interpolated_transform(person, ctx.time().game().alpha()))
            .map_or(DVec3::ZERO, |at| at.translation);
        // Where the player looks now, which the next step will read.
        let look = Look {
            yaw: ctx.input().value(LOOK),
        };
        let around = obstacles_near(world, DVec2::new(feet.x, feet.z), camera::AROUND);
        let ground = |at| ground_height(world, at).unwrap_or(f64::NEG_INFINITY);
        let mut picture = Picture::seen_from(camera::follow(look, feet, &around, &ground));
        picture.views[0].name = VIEW;
        let time = station(world).map_or(Time::Night, |(_, station)| station.time);
        let (sky, exposure) = light::sky(time);
        picture.sky = Some(sky);
        picture.exposure = exposure;
        picture.bloom = light::BLOOM;
        Ok(picture)
    }

    fn draw_over(
        &mut self,
        ctx: &mut Context,
        stage: &mut Stage,
        target: &RenderTarget,
    ) -> Result<(), AppError> {
        let scale = ctx.window().map_or(1.0, |window| window.scale_factor()) as f32;
        if let Some(drawing) = stage.drawing() {
            self.line.draw(&self.said, drawing.gpu(), target, scale)?;
        }
        Ok(())
    }

    fn lost(&mut self) {
        self.line.lost();
    }
}
