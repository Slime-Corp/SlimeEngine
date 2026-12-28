//! What the player sees of the game, as a presentation that a host runs
//! (`slime_app::Presentation`, `docs/adr/0107-the-execution-model.md`): the view of the world, the
//! camera behind the hero, and the dev overlay. It reads the world, never writes it: the overlay's
//! edits are commands, which the host applies before the frame's image. It holds game time
//! until the zone is drawn, so that the hero does not walk where the player cannot see.

use std::time::{Duration, Instant};

#[cfg(feature = "development")]
use slime_app::uwui::tree::Ui;
use slime_app::{AppError, Context, Input, Presentation, Reflected, ShownView};
use slime_assets::{CookedAssets, ManifestWatch};
use slime_gfx::RenderTarget;
use slime_platform::Event;
#[cfg(feature = "development")]
use slime_platform::{ButtonState, KeyCode, KeyEvent};
use slime_render::glam::Vec2;
use slime_render::{Camera, RenderStats, ShaderSources, ShaderWatch, ViewSettings};
use slime_world::World;

use crate::camera;
use crate::controls;
use crate::look::Look;
#[cfg(feature = "development")]
use crate::overlay::{DevOverlay, GameSpeed};
use crate::rules::{self, Game};
use crate::simulation::log_run;
use crate::view::View;
use crate::zone;

/// The name of the hero's view, by which a tool captures it and changes its settings.
const VIEW: &str = "hero";

/// What the player sees of *Hunna Wood*: the view, made once the window is open and again with a
/// new GPU device, and the dev overlay.
pub struct Screen {
    /// The cooked data, which the view loads its GPU objects from once the window is open, and
    /// again with a new device.
    assets: CookedAssets,
    view: Option<View>,
    /// How the hero's view draws, which the overlay and a tool change, and which the view takes at
    /// each frame: one made again after a lost device keeps it.
    settings: ViewSettings,
    /// Where the last frame drew the hero's view, for a tool that captures it.
    shown: Option<ShownView>,
    /// The dev overlay: the statistics, and the view's settings, on F1, the world panel on F2; in
    /// a build with the `development` feature.
    #[cfg(feature = "development")]
    overlay: DevOverlay,
    /// What the last frame cost.
    stats: RenderStats,
    /// How many frames drew the zone.
    drawn: u64,
    /// The number of frames that draw the zone after which the game closes itself, if `--frames`
    /// gives one. A run that sets one fails if no frame drew the zone: the automated checks run the
    /// game for a number of frames in a compositor without a screen, to prove that it draws.
    frame_limit: Option<u64>,
    /// The frame that draws the zone after which the game loses its GPU device on purpose, if
    /// `--lose-device-at` gives one, to check that it goes on with a new one.
    lose_device_at: Option<u64>,
    /// Whether the overlay's button asked to lose the GPU device, which the frame being drawn does.
    lose_asked: bool,
    /// Whether the overlay's button asked to give the window's surface up, which the frame being
    /// drawn does.
    lose_surface_asked: bool,
    /// The frames drawn while the zone loads; `None` once they are logged.
    loading: Option<Loading>,
    /// With `--watch`, what tells when the cooked data changes, which the view loads again.
    watch: Option<ManifestWatch>,
    /// With `--watch`, what tells when the renderer's shader files change.
    shader_watch: Option<ShaderWatch>,
}

/// The frames drawn while the zone loads, and the longest interval between the starts of two
/// frames, until the first frame that draws the zone has been followed by another: what loading
/// costs the player, logged once it is over.
#[derive(Default)]
struct Loading {
    /// How many frames were drawn without the zone.
    frames: u64,
    /// When the last frame started.
    last: Option<Instant>,
    longest: Duration,
    /// When a frame first drew the zone, since the start ([`slime_app::since_start`]), the
    /// player's control, as a game to control is measured
    /// (`docs/adr/0189-first-measures-of-time.md`); or since `restored`.
    shown: Option<Duration>,
    /// When a new GPU device replaced a lost one, for a zone that loads again.
    restored: Option<Instant>,
}

impl Loading {
    /// Logs when the zone was first drawn, the frames drawn while it loaded, and the longest
    /// interval between two of them.
    fn log(&self) {
        let after = self.shown.unwrap_or_default().as_secs_f64() * 1e3;
        let since = if self.restored.is_some() {
            "the new GPU device"
        } else {
            "the start"
        };
        tracing::info!(
            frames = self.frames,
            longest_interval = ?self.longest,
            "the zone is drawn, {after:.1} ms after {since}"
        );
    }

    /// Notes that a frame drew the zone, the first time it does.
    fn shown(&mut self) {
        let restored = self.restored;
        self.shown
            .get_or_insert_with(|| restored.map_or_else(slime_app::since_start, |at| at.elapsed()));
    }
}

impl Screen {
    /// What the player sees of the world, drawn from `assets`: for `frame_limit` frames of the
    /// zone, if it gives a number, the GPU device lost after the frame `lose_device_at` of the
    /// zone, if it gives one, and the cooked data and the shaders loaded again as they change if
    /// `watch`.
    pub fn new(
        assets: CookedAssets,
        frame_limit: Option<u64>,
        lose_device_at: Option<u64>,
        watch: bool,
    ) -> Self {
        Self {
            watch: watch.then(|| ManifestWatch::new(&assets, Instant::now())),
            shader_watch: watch.then(|| ShaderWatch::new(ShaderSources::DIRECTORY, Instant::now())),
            assets,
            view: None,
            settings: ViewSettings::default(),
            shown: None,
            #[cfg(feature = "development")]
            overlay: DevOverlay::new(),
            stats: RenderStats::default(),
            drawn: 0,
            frame_limit,
            lose_device_at,
            lose_asked: false,
            lose_surface_asked: false,
            loading: Some(Loading::default()),
        }
    }

    /// Makes the view of `world` with the GPU device of `ctx` ([`View::new`]), and holds game time
    /// until it draws the zone ([`Context::hold`]), apart from the pause that the player and the
    /// tools set.
    fn open(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        let (Some(gpu), Some(format)) = (ctx.gpu(), ctx.surface_format()) else {
            return Err("Hunna Wood needs a window".into());
        };
        let hero = rules::hero_in(world).ok_or("the world has no hero")?;
        self.view = Some(View::new(
            gpu,
            format,
            &self.assets,
            world,
            hero,
            rules::night(world),
        )?);
        ctx.hold(true);
        Ok(())
    }

    /// The shaders loaded again, with `--watch`, once their files changed.
    fn watch_shaders(&mut self, ctx: &Context) {
        let (Some(shader_watch), Some(gpu), Some(view)) =
            (&mut self.shader_watch, ctx.gpu(), &mut self.view)
        else {
            return;
        };
        match shader_watch.poll(Instant::now()) {
            Ok(Some(sources)) => {
                let started = Instant::now();
                match view.set_shaders(gpu, &sources) {
                    Ok(()) => tracing::info!(
                        time = ?started.elapsed(),
                        "the shaders changed: the frames are drawn with them"
                    ),
                    Err(error) => tracing::warn!(
                        "the shaders cannot be used: {}; the frames are drawn as before",
                        slime_app::error_chain(&error)
                    ),
                }
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(
                "the shaders cannot be read from {}: {error}; the game draws with those it has",
                ShaderSources::DIRECTORY
            ),
        }
    }

    /// The cooked data loaded again by the view, with `--watch`, once it changed: once the zone is
    /// shown, so that the zone loads whole first, and once nothing loads, so that no load is
    /// stopped half-way, its work lost. The game's rules carry the run into the scenes that
    /// changed.
    fn watch_assets(&mut self, ctx: &Context) {
        let (Some(watch), Some(gpu), Some(view)) = (&mut self.watch, ctx.gpu(), &mut self.view)
        else {
            return;
        };
        if !view.zone_shown() || !view.settled() {
            return;
        }
        // The rules warn when the cooked data cannot be read.
        if let Ok(Some(assets)) = watch.poll(Instant::now()) {
            view.reload(gpu, assets.clone());
            self.assets = assets;
        }
    }
}

impl Screen {
    /// Does what the user asked in the dev overlay: the speed of game time set, the commands sent,
    /// the device lost once the frame is drawn.
    #[cfg(feature = "development")]
    fn act_in_overlay(&mut self, ctx: &mut Context) {
        let asked = self.overlay.act(&mut self.settings);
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

    /// Builds the dev overlay over the view, from the last frame's statistics and the world.
    #[cfg(feature = "development")]
    fn build_overlay(&mut self, ctx: &Context, world: &World) {
        let (Some(gpu), Some(view)) = (ctx.gpu(), &self.view) else {
            return;
        };
        let speed = GameSpeed {
            paused: ctx.paused(),
            speed: ctx.speed(),
        };
        self.overlay.build(
            &self.stats,
            gpu.adapter_name(),
            speed,
            (&self.settings, view.render_size()),
            world,
        );
    }
}

impl Presentation for Screen {
    fn start(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        self.open(ctx, world)?;
        if self.frame_limit == Some(0) {
            ctx.request_exit();
        }
        Ok(())
    }

    fn on_event(&mut self, ctx: &mut Context, event: &Event) -> bool {
        // The overlay's interface took F1 and F2, which show and hide its panels, the keys typed
        // into its fields and the clicks on its panels: they reach neither this nor the game's
        // rules.
        #[cfg(feature = "development")]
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
        let _ = (ctx, event);
        false
    }

    #[cfg(feature = "development")]
    fn update(&mut self, ctx: &mut Context, _world: &World) {
        self.act_in_overlay(ctx);
    }

    fn extract(&mut self, ctx: &mut Context, world: &World) {
        let now = Instant::now();
        if let Some(loading) = &mut self.loading {
            if let Some(last) = loading.last {
                loading.longest = loading.longest.max(now - last);
            }
            loading.last = Some(now);
            // The interval that ends here holds the first frame that drew the zone.
            if loading.shown.is_some() {
                loading.log();
                self.loading = None;
            }
        }
        self.watch_shaders(ctx);
        self.watch_assets(ctx);
        #[cfg(feature = "development")]
        {
            self.overlay.frame(ctx.time().real().delta().as_secs_f32());
            for refused in ctx.refused() {
                self.overlay.refused(&refused.error);
            }
        }
        // A handle of the device, which the frame drops: the context changes as the frame goes.
        let (Some(gpu), Some(view)) = (ctx.gpu().cloned(), &mut self.view) else {
            return;
        };
        // What moves is drawn between its last two fixed steps, the share of a step this frame
        // comes after the last one; what glows flickers on game time, so that it stops while the
        // game is paused.
        let game = *ctx.time().game();
        let alpha = game.alpha();
        let seconds = game.elapsed().as_secs_f64() + alpha * game.step().as_secs_f64();
        let camera = camera_in(world, ctx.input(), alpha);
        let night = rules::night(world);
        let extracted = view.extract(&gpu, world, night, alpha, seconds, camera);
        #[cfg(feature = "development")]
        if extracted.is_ok() {
            self.build_overlay(ctx, world);
        }
        // The zone cannot be loaded: the game stops with the error, which `run` logs with its
        // causes. The device lost, the frame is skipped: the run opens a new one before the next
        // frame, and `exit_with_error` leaves the loss to it.
        if let Err(error) = extracted {
            ctx.exit_with_error(error);
        }
    }

    fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
        // A handle of the device, which the frame drops: the context changes as the frame goes.
        let (Some(gpu), Some(view)) = (ctx.gpu().cloned(), &mut self.view) else {
            return;
        };
        view.set_settings(self.settings);
        match view.render(&gpu, target) {
            Ok(Some(stats)) => {
                self.stats = stats;
                self.shown = Some(ShownView {
                    name: VIEW.to_owned(),
                    x: 0,
                    y: 0,
                    width: target.width(),
                    height: target.height(),
                });
            }
            Ok(None) => return,
            // The GPU's memory cannot hold the targets of the window's new size: the game stops
            // with the error. The device lost, `exit_with_error` leaves the loss to the run.
            Err(error) => {
                ctx.exit_with_error(error);
                return;
            }
        }
        // Over the view. The device lost, `exit_with_error` leaves the loss to the run.
        #[cfg(feature = "development")]
        if let Err(error) = self.overlay.render(&gpu, target) {
            ctx.exit_with_error(error);
            return;
        }
        let mut lose_now = std::mem::take(&mut self.lose_asked);
        if view.zone_shown() {
            self.drawn += 1;
            // The zone is drawn: the hero may walk where the player sees.
            ctx.hold(false);
            if let Some(loading) = &mut self.loading {
                loading.shown();
            }
            lose_now |= self.lose_device_at == Some(self.drawn);
        } else if let Some(loading) = &mut self.loading {
            loading.frames += 1;
        }
        if lose_now {
            // Once the frame is drawn, as a driver reset would come: the engine opens a new device
            // before the next frame, and calls `gpu_restored`.
            tracing::warn!("the GPU device is lost on purpose");
            gpu.lose();
        }
        if std::mem::take(&mut self.lose_surface_asked) {
            // At the frame's end: the run holds its frames, then makes the surface again.
            tracing::warn!("the window's surface is given up on purpose");
            ctx.lose_surface();
        }
        if view.zone_shown() && self.frame_limit.is_some_and(|limit| self.drawn >= limit) {
            ctx.request_exit();
        }
        // Paused, once a frame drew the zone, its loading logged and nothing loading, the game
        // draws only when something asks for a frame: an input, a tool's request, the look that
        // the rules turn at real time, or its view's new size, once it has held still
        // (`docs/adr/0185-rest-checked-in-ci.md`). A run that counts its frames, or that watches
        // its files, keeps them all.
        ctx.set_on_demand(
            ctx.paused()
                && view.zone_shown()
                && view.settled()
                && self.loading.is_none()
                && self.frame_limit.is_none()
                && self.watch.is_none(),
        );
        if let Some(due) = view.resize_due() {
            ctx.request_frame_at(due);
        }
    }

    #[cfg(feature = "development")]
    fn ui(&mut self) -> Option<&mut Ui> {
        Some(self.overlay.ui_mut())
    }

    fn views(&self) -> Vec<ShownView> {
        self.shown.iter().cloned().collect()
    }

    fn reports(&self) -> Vec<(String, Reflected)> {
        let mut reports = Vec::new();
        if let Some(view) = &self.view {
            reports.push(("assets".to_owned(), Reflected::new(&view.assets())));
        }
        let views = vec![(VIEW.to_owned(), self.stats)];
        reports.push(("views".to_owned(), Reflected::new(&views)));
        reports
    }

    fn view_settings(&self, name: &str) -> Option<Reflected> {
        (name == VIEW).then(|| Reflected::new(&self.settings))
    }

    fn set_view_settings(&mut self, name: &str, settings: &Reflected) -> Result<(), String> {
        if name != VIEW {
            return Err(format!("Hunna Wood has no view `{name}`"));
        }
        self.settings = settings.get().map_err(|error| error.to_string())?;
        Ok(())
    }

    fn gpu_lost(&mut self, ctx: &mut Context) {
        // Every object of the lost device goes, the view's loads in progress with it, so that the
        // new device opens on the same adapter (ADR-0075). The world, and the run in it, are kept.
        // The frames go on until the zone is drawn again.
        ctx.set_on_demand(false);
        self.view = None;
        self.shown = None;
        #[cfg(feature = "development")]
        self.overlay.release();
        if let Some(loading) = self.loading.take()
            && loading.shown.is_some()
        {
            loading.log();
        }
    }

    fn gpu_restored(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        self.open(ctx, world)?;
        self.loading = Some(Loading {
            restored: Some(Instant::now()),
            ..Loading::default()
        });
        // A reload in progress went with the lost device: the data it loaded is given again.
        if let Some(watch) = &mut self.watch {
            watch.start_from(&self.assets);
        }
        // The new view's renderer has the embedded shaders: the files that differ are given again.
        if let Some(shader_watch) = &mut self.shader_watch {
            shader_watch.start_again();
        }
        let what =
            "a new GPU device replaces the lost one: the zone loads again, and the run goes on";
        match Game::find(world, false) {
            Ok(game) => log_run(&game, world, what),
            Err(_) => tracing::info!("{what}"),
        }
        Ok(())
    }

    fn stop(&mut self, ctx: &mut Context) {
        // A run that stops right after the zone's first frame, as the automated checks' do, logs
        // the load here, without the interval that holds that frame.
        if let Some(loading) = self.loading.take()
            && loading.shown.is_some()
        {
            loading.log();
        }
        tracing::info!(
            drawn = self.drawn,
            draw_calls = self.stats.draw_calls,
            instances = self.stats.instances,
            shadow_draw_calls = self.stats.shadow_draw_calls,
            spot_shadow_draw_calls = self.stats.spot_shadow_draw_calls,
            triangles = self.stats.triangles,
            cpu_time = ?self.stats.cpu_time,
            shadow_gpu_time = ?self.stats.shadow_gpu_time,
            spot_shadow_gpu_time = ?self.stats.spot_shadow_gpu_time,
            scene_gpu_time = ?self.stats.scene_gpu_time,
            sky_gpu_time = ?self.stats.sky_gpu_time,
            resolve_gpu_time = ?self.stats.resolve_gpu_time,
            bloom_gpu_time = ?self.stats.bloom_gpu_time,
            tone_mapping_gpu_time = ?self.stats.tone_mapping_gpu_time,
            "the frames"
        );
        if self.frame_limit.is_some_and(|limit| limit > 0) && self.drawn == 0 {
            ctx.exit_with_error("no frame drew the zone");
        }
    }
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
}
