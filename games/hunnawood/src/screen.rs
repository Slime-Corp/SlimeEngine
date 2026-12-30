//! What the player sees of the game, as the engine presents its world
//! (`slime_presentation::WorldPresentation`): the camera behind the hero, the sky and the exposure
//! of the time of day, what glows and flickers, and the dev overlay. It reads the world, never writes
//! it: the overlay's edits are commands, which the host applies before the frame's image.

use slime_app::{AppError, Context, Input};
use slime_assets::{AssetId, CookedAssets};
#[cfg(feature = "development")]
use slime_gfx::RenderTarget;
use slime_math::Vec2;
#[cfg(feature = "development")]
use slime_platform::{ButtonState, Event, KeyCode, KeyEvent};
use slime_presentation::{Picture, Seen, Show, Stage};
use slime_render::Camera;
use slime_world::{Entity, Meshes, World};
use slime_world_render::Frame;

use crate::camera;
use crate::controls;
use crate::light::{
    BLOOM, DAY_EXPOSURE, Glow, NIGHT_EXPOSURE, NIGHT_SKY, OVERCAST, flicker_the_fire, lights_at,
};
use crate::look::Look;
#[cfg(feature = "development")]
use crate::overlay::{DevOverlay, GameSpeed};
use crate::rules::{self, Game};
use crate::simulation::log_run;
use crate::zone::{self, descends};

/// The name of the hero's view, by which a tool captures it and changes its settings.
const VIEW: &str = "hero";

/// What *Hunna Wood* adds to the engine's presentation of its world.
#[derive(Default)]
pub struct Screen {
    /// The materials that glow, found in the cooked data.
    glow: Glow,
    /// The dev overlay: the statistics, and the view's settings, on F1, the world panel on F2; in
    /// a build with the `development` feature.
    #[cfg(feature = "development")]
    overlay: DevOverlay,
    /// Whether the overlay's button asked to lose the GPU device, which the frame being drawn does.
    #[cfg(feature = "development")]
    lose_asked: bool,
    /// Whether the overlay's button asked to give the window's surface up, which the frame being
    /// drawn does.
    #[cfg(feature = "development")]
    lose_surface_asked: bool,
}

impl Show for Screen {
    /// The hero's meshes: the first frame draws the hero, whose first shadows change the frame's
    /// shape, which they would do in the middle of the zone's load otherwise
    /// (`docs/adr/0074-uploading-textures-without-holding-up-frames.md`).
    fn first(&self, world: &World) -> Vec<AssetId> {
        rules::hero_in(world).map_or_else(Vec::new, |hero| meshes_below(world, hero))
    }

    fn assets_read(&mut self, assets: &CookedAssets) {
        self.glow = Glow::find(assets);
    }

    /// Computes the skies of both times of day, so that resting by the campfire computes none.
    fn opened(
        &mut self,
        _: &mut Context,
        world: &World,
        stage: &mut Stage,
        restored: bool,
    ) -> Result<(), AppError> {
        rules::hero_in(world).ok_or("the world has no hero")?;
        for night in [false, true] {
            stage.prepare_sky(&lights_at(world, night), sky(night))?;
        }
        if restored {
            let what =
                "a new GPU device replaces the lost one: the zone loads again, and the run goes on";
            match Game::find(world, false) {
                Ok(game) => log_run(&game, world, what),
                Err(_) => tracing::info!("{what}"),
            }
        }
        Ok(())
    }

    /// F3 pauses game time and lets it run again, F4 runs one step of it. The overlay's interface
    /// took F1 and F2, which show and hide its panels, the keys typed into its fields and the clicks
    /// on its panels: they reach neither this nor the game's rules.
    #[cfg(feature = "development")]
    fn on_event(&mut self, ctx: &mut Context, _: &mut Stage, event: &Event) -> bool {
        if let Event::Key(KeyEvent {
            physical,
            state: ButtonState::Pressed,
            repeat: false,
            ..
        }) = event
            && !self.overlay.typing()
        {
            match physical {
                KeyCode::F3 => {
                    if ctx.paused() {
                        ctx.resume();
                    } else {
                        ctx.pause();
                    }
                }
                KeyCode::F4 => ctx.step(),
                _ => {}
            }
        }
        false
    }

    /// Does what the user asked in the dev overlay: the speed of game time set, the commands sent,
    /// the device lost once the frame is drawn.
    #[cfg(feature = "development")]
    fn update(&mut self, ctx: &mut Context, _: &World, stage: &mut Stage) {
        let asked = self.overlay.act(stage.settings_mut(VIEW));
        self.lose_asked |= asked.lose_device;
        self.lose_surface_asked |= asked.lose_surface;
        if let Some(speed) = asked.speed {
            ctx.set_speed(speed);
        }
        for command in asked.commands {
            if let Err(full) = ctx.send(command) {
                self.overlay.refused(&full);
            }
        }
    }

    fn picture(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
    ) -> Result<Picture, AppError> {
        let night = rules::night(world);
        if let Some(drawing) = stage.drawing() {
            self.glow.at(drawing, night, drawn_seconds(ctx))?;
        }
        let camera = camera_in(world, ctx.input(), ctx.time().game().alpha());
        let mut picture = Picture::seen_from(camera);
        picture.views[0].name = VIEW;
        picture.sky = Some(sky(night));
        picture.exposure = if night { NIGHT_EXPOSURE } else { DAY_EXPOSURE };
        picture.bloom = BLOOM;
        Ok(picture)
    }

    /// The fire's light flickers in the frame, and the dev overlay is built over the view, from the
    /// last frame's statistics and the world.
    fn built(
        &mut self,
        ctx: &mut Context,
        world: &World,
        #[cfg_attr(
            not(feature = "development"),
            expect(unused_variables, reason = "the dev overlay's")
        )]
        stage: &mut Stage,
        frame: &mut Frame,
        _: &mut [Seen],
    ) -> Result<(), AppError> {
        flicker_the_fire(world, &mut frame.lights, drawn_seconds(ctx));
        #[cfg(feature = "development")]
        self.build_overlay(ctx, world, stage);
        Ok(())
    }

    /// Draws the dev overlay, then loses the device or the surface where its buttons asked.
    #[cfg(feature = "development")]
    fn draw_over(
        &mut self,
        ctx: &mut Context,
        stage: &mut Stage,
        target: &RenderTarget,
    ) -> Result<(), AppError> {
        let Some(drawing) = stage.drawing() else {
            return Ok(());
        };
        self.overlay.render(drawing.gpu(), target)?;
        if std::mem::take(&mut self.lose_asked) {
            // Once the frame is drawn, as a driver reset would come.
            tracing::warn!("the GPU device is lost on purpose");
            drawing.gpu().lose();
        }
        if std::mem::take(&mut self.lose_surface_asked) {
            // At the frame's end: the run holds its frames, then makes the surface again.
            tracing::warn!("the window's surface is given up on purpose");
            ctx.lose_surface();
        }
        Ok(())
    }

    #[cfg(feature = "development")]
    fn ui(&mut self) -> Option<&mut slime_app::uwui::tree::Ui> {
        Some(self.overlay.ui_mut())
    }

    #[cfg(feature = "development")]
    fn lost(&mut self) {
        self.overlay.release();
    }
}

#[cfg(feature = "development")]
impl Screen {
    /// Counts the frame, and builds the dev overlay.
    fn build_overlay(&mut self, ctx: &Context, world: &World, stage: &Stage) {
        self.overlay.frame(ctx.time().real().delta().as_secs_f32());
        for refused in ctx.refused() {
            self.overlay.refused(&refused.error);
        }
        let Some(drawing) = stage.drawing() else {
            return;
        };
        let speed = GameSpeed {
            paused: ctx.paused(),
            speed: ctx.speed(),
        };
        self.overlay.build(
            &stage.stats(VIEW),
            drawing.gpu().adapter_name(),
            speed,
            (&stage.settings(VIEW), stage.render_size(VIEW)),
            world,
        );
    }
}

/// The sky at night, or by day.
fn sky(night: bool) -> slime_render::Sky {
    if night { NIGHT_SKY } else { OVERCAST }
}

/// The seconds of game time after the start that this frame shows, between two fixed steps as what
/// moves is: what glows and flickers follows them, and so stops while the game is paused.
fn drawn_seconds(ctx: &Context) -> f64 {
    let game = ctx.time().game();
    game.elapsed().as_secs_f64() + game.alpha() * game.step().as_secs_f64()
}

/// The meshes that the entities of `world` at or below `root` place.
fn meshes_below(world: &World, root: Entity) -> Vec<AssetId> {
    world
        .query::<&Meshes>()
        .filter(|&(entity, _)| descends(world, entity, root))
        .flat_map(|(_, meshes)| meshes.ids.iter().copied())
        .collect()
}

/// The camera behind the hero of `world`, drawn `alpha` of a step after its last one, looking where
/// the player's hands have the look now, which the next step will read.
fn camera_in(world: &World, input: &Input, alpha: f64) -> Camera {
    let at = rules::hero_in(world)
        .and_then(|hero| world.interpolated_transform(hero, alpha))
        .map_or(Vec2::ZERO, |at| {
            Vec2::new(at.translation.x as f32, at.translation.z as f32)
        });
    let look = Look {
        yaw: input.value(controls::LOOK),
    };
    camera::follow(look, at, &zone::colliders(world))
}

#[cfg(test)]
mod tests {
    use slime_app::{Host, HostConfig};

    use super::*;
    use crate::controls::LOOK;
    use crate::look::TURN_SPEED;
    use crate::simulation::tests::hosted;

    /// The view turns with the player at each image, before the step that will read where they
    /// look.
    #[test]
    fn the_camera_turns_before_the_step_that_reads_the_look() {
        let (mut host, mut rules) = hosted();
        let hero = rules::hero_in(host.world()).expect("a hero");
        let looks = |host: &Host| host.world().get::<Look>(hero).copied();
        let before = looks(&host);
        let start = camera_in(host.world(), host.control().input(), 0.0);
        host.input_mut().turn(LOOK, TURN_SPEED);
        host.frame(&mut rules, HostConfig::default().fixed_step / 2);
        assert_eq!(looks(&host), before, "no step ran");
        let turned = camera_in(host.world(), host.control().input(), 0.0);
        assert_ne!(turned.eye, start.eye);
    }

    /// The hero, asked for at priority now after the rest of the world at priority soon, arrives
    /// first: a request's class comes before its order, and the hero, which the first frame draws,
    /// does not wait for the zone (`docs/adr/0113-asset-requests-residency-and-priorities.md`).
    #[test]
    #[ignore = "needs the cooked zone (scripts/check.sh runs it)"]
    fn the_hero_arrives_before_the_zone_asked_for_before_it() {
        use std::collections::HashSet;
        use std::time::{Duration, Instant};

        use slime_gfx::{Gpu, TextureFormat};
        use slime_render::{AssetCache, Priority, Renderer};

        use crate::zone::cooked::{game, zone};

        let (assets, _) = zone();
        let (world, game) = game();
        let hero: Vec<AssetId> = meshes_below(&world, game.hero_entity());
        let held: HashSet<AssetId> = hero.iter().copied().collect();
        let mut rest = Vec::new();
        for (_, meshes) in world.query::<&Meshes>() {
            rest.extend(meshes.ids.iter().filter(|id| !held.contains(id)));
        }
        let gpu = Gpu::new().expect("a GPU adapter must be available");
        let renderer = Renderer::new(&gpu, TextureFormat::Rgba8UnormSrgb).expect("the renderer");
        let mut cache = AssetCache::new(&renderer, assets);
        let zone = cache.request(&gpu, rest, Priority::Soon);
        let hero = cache.request(&gpu, hero, Priority::Now);
        let started = Instant::now();
        while !hero.is_done() {
            assert!(!zone.is_done(), "the zone arrived before the hero");
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "the hero still loads"
            );
            std::thread::sleep(Duration::from_millis(1));
            let failed = cache.poll(&gpu);
            assert!(failed.is_empty(), "{failed:?}");
        }
        assert!(!zone.is_done(), "the zone arrived with the hero");
        eprintln!(
            "the hero arrived in {:?}, the zone's {} meshes loading",
            started.elapsed(),
            cache.loading()
        );
    }
}
