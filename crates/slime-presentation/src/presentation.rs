//! The presentation of a world that the engine gives ([`WorldPresentation`]).

use std::time::Instant;

use slime_app::uwui::tree::Ui;
use slime_app::{AppError, Context, PickAnswer, Presentation, Reflected, ShownView};
use slime_assets::{CookedAssets, ManifestWatch};
use slime_gfx::RenderTarget;
use slime_platform::Event;
use slime_render::{ShaderSources, ShaderWatch, ViewSettings};
use slime_world::World;

use crate::loading::Loading;
use crate::show::Show;
use crate::stage::Stage;

/// What a program chooses of its presentation, its command line's most often.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldOptions {
    /// Whether the world is drawn again as its cooked data and the renderer's shader files change
    /// (`docs/rules/engine/hot-reload.md`). The game's rules follow the scenes that change
    /// themselves.
    pub watch: bool,
    /// The number of frames after which the run stops, counted once the world is drawn whole
    /// ([`Stage::whole`]), those while it loads again after a lost device left out, for the checks that run a program for a while; the run fails if none
    /// did.
    /// [`AppConfig::frame_limit`](slime_app::AppConfig::frame_limit) counts every frame.
    pub frame_limit: Option<u64>,
    /// The frame, counted as those of `frame_limit`, after which the GPU device is lost on purpose, to
    /// check that the program goes on with a new one.
    pub lose_device_at: Option<u64>,
    /// How to make the cooked data, told to the user when the world cannot be loaded.
    pub how_to_cook: String,
}

/// The engine's presentation of a world (`docs/rules/engine/presentation.md`), which a game runs with
/// its rules ([`slime_app::run`]) and completes with what it shows, a [`Show`]. It opens the views
/// that the game's pictures name and loads what the world draws; holds game time until the world is
/// drawn whole; goes on after a lost GPU device; draws again what changes on disk, when asked; draws
/// nothing while the game is paused and nothing asks for a frame, unless what the game shows moves
/// then ([`Show::moves_while_paused`]); and answers tools: the views, their settings, the reports
/// `assets` and `views`, and what is drawn at a pixel.
///
/// The hold on game time ([`Context::hold`]) is the presentation's: it sets it as the world starts to
/// load and lets it go once the world is drawn whole, one that the game set included.
pub struct WorldPresentation<S> {
    show: S,
    stage: Stage,
    options: WorldOptions,
    /// How many frames drew the world whole.
    drawn: u64,
    /// The frames drawn while the world loads; `None` once they are logged.
    loading: Option<Loading>,
    /// With [`WorldOptions::watch`], what tells when the cooked data and the shader files change.
    watch: Option<(ManifestWatch, ShaderWatch)>,
}

impl<S: Show> WorldPresentation<S> {
    /// Presents, as `show` completes it, the world of the run, its meshes loaded from `assets`.
    pub fn new(assets: CookedAssets, options: WorldOptions, show: S) -> Self {
        let now = Instant::now();
        Self {
            watch: options.watch.then(|| {
                (
                    ManifestWatch::new(&assets, now),
                    ShaderWatch::new(ShaderSources::DIRECTORY, now),
                )
            }),
            stage: Stage::new(assets, options.how_to_cook.clone()),
            show,
            options,
            drawn: 0,
            loading: Some(Loading::default()),
        }
    }

    /// Opens the stage with the GPU device of `ctx`, and holds game time until the world is drawn
    /// whole ([`Context::hold`]), apart from the pause that the player and the tools set.
    fn open(&mut self, ctx: &mut Context, world: &World, restored: bool) -> Result<(), AppError> {
        let (Some(gpu), Some(format)) = (ctx.gpu().cloned(), ctx.surface_format()) else {
            return Err("a world is shown in a window".into());
        };
        self.show.assets_read(self.stage.assets());
        self.stage
            .open(&gpu, format, world, self.show.first(world))?;
        self.show.opened(ctx, world, &mut self.stage, restored)?;
        self.stage.wait_for_first()?;
        ctx.hold(true);
        Ok(())
    }

    /// Takes the shaders that changed, and the cooked data that did: the data once the world is
    /// shown and nothing loads, so that no load is stopped half-way, its work lost.
    fn follow_files(&mut self) {
        let Some((data, shaders)) = &mut self.watch else {
            return;
        };
        let now = Instant::now();
        match shaders.poll(now) {
            Ok(Some(sources)) => match self.stage.set_shaders(&sources) {
                Ok(()) => tracing::info!(
                    time = ?now.elapsed(),
                    "the shaders changed: the frames are drawn with them"
                ),
                Err(error) => tracing::warn!(
                    "the shaders cannot be used: {}; the frames are drawn as before",
                    slime_app::error_chain(&error)
                ),
            },
            Ok(None) => {}
            Err(error) => tracing::warn!(
                "the shaders cannot be read from {}: {error}; the frames are drawn with those they \
                 have",
                ShaderSources::DIRECTORY
            ),
        }
        if !self.stage.whole() || !self.stage.settled() {
            return;
        }
        match data.poll(now) {
            Ok(Some(assets)) => {
                tracing::info!("the cooked data changed: what the world draws loads again");
                self.show.assets_read(&assets);
                self.stage.reload(assets);
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(
                "the cooked data cannot be read: {error}; the world is drawn with what it loaded"
            ),
        }
    }

    /// Makes what [`Presentation::render`] draws.
    fn build(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        if self.stage.drawing().is_none() {
            return Ok(());
        }
        // The loads that finished first, so that what the game changes in the materials that they
        // bring shows from their first frame.
        self.stage.poll();
        for entity in self.stage.take_picks(world) {
            self.show.picked(entity);
        }
        let alpha = ctx.time().game().alpha();
        let mut picture = self.show.picture(ctx, world, &mut self.stage)?;
        let Some(mut frame) = self.stage.build(world, picture.sky, alpha)? else {
            return Ok(());
        };
        self.show
            .built(ctx, world, &mut self.stage, &mut frame, &mut picture.views)?;
        self.stage.keep(frame, picture)?;
        Ok(())
    }

    /// What follows a frame that was drawn: it is counted, game time let go once it drew the world
    /// whole, the device lost or the run stopped where the options say, and the next frames asked.
    fn after_frame(&mut self, ctx: &mut Context) {
        let whole = self.stage.whole();
        if let Some(loading) = &mut self.loading {
            if whole && !loading.is_shown() {
                ctx.hold(false);
            }
            loading.drew(whole);
        }
        if whole {
            self.drawn += 1;
            if self.options.lose_device_at == Some(self.drawn)
                && let Some(open) = self.stage.drawing()
            {
                // Once the frame is drawn, as a driver's reset would come: the run opens a new device
                // before the next one.
                tracing::warn!("the GPU device is lost on purpose");
                open.gpu().lose();
            }
            if self
                .options
                .frame_limit
                .is_some_and(|limit| self.drawn >= limit)
            {
                ctx.request_exit();
            }
        }
        // Paused, the world shown and nothing loading, the game draws only when something asks for a
        // frame: an input, a tool's request, a view's new size once it has held still
        // (`docs/adr/0185-rest-checked-in-ci.md`). A run that counts its frames, or that watches its
        // files, keeps them all.
        ctx.set_on_demand(
            ctx.paused()
                && !self.show.moves_while_paused()
                && whole
                && self.stage.settled()
                && self.loading.is_none()
                && self.options.frame_limit.is_none()
                && self.watch.is_none(),
        );
        if self.stage.picking() {
            ctx.request_frame();
        }
        if let Some(due) = self.stage.resize_due() {
            ctx.request_frame_at(due);
        }
    }

    /// Logs what loading cost, if a frame drew the world whole since.
    fn log_loading(&mut self) {
        if let Some(loading) = self.loading.take()
            && loading.is_shown()
        {
            loading.log();
        }
    }
}

impl<S: Show> Presentation for WorldPresentation<S> {
    fn start(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        self.open(ctx, world, false)?;
        if self.options.frame_limit == Some(0) {
            ctx.request_exit();
        }
        Ok(())
    }

    fn on_event(&mut self, ctx: &mut Context, event: &Event) -> bool {
        self.show.on_event(ctx, &mut self.stage, event)
    }

    fn update(&mut self, ctx: &mut Context, world: &World) {
        self.show.update(ctx, world, &mut self.stage);
    }

    fn extract(&mut self, ctx: &mut Context, world: &World) {
        if self
            .loading
            .as_mut()
            .is_some_and(|loading| loading.frame_starts(Instant::now()))
        {
            self.log_loading();
        }
        self.follow_files();
        // The device lost, the frame is skipped: the run opens a new one before the next, and
        // `exit_with_error` leaves the loss to it.
        if let Err(error) = self.build(ctx, world) {
            ctx.exit_with_error(error);
        }
    }

    fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
        match self.stage.render(target) {
            Ok(true) => {}
            Ok(false) => return,
            // As when the GPU's memory cannot hold the targets of the window's new size.
            Err(error) => {
                ctx.exit_with_error(error);
                return;
            }
        }
        if let Err(error) = self.show.draw_over(ctx, &mut self.stage, target) {
            ctx.exit_with_error(error);
            return;
        }
        self.after_frame(ctx);
    }

    fn views(&self) -> Vec<ShownView> {
        self.stage.shown()
    }

    fn ui(&mut self) -> Option<&mut Ui> {
        self.show.ui()
    }

    fn view_settings(&self, name: &str) -> Option<Reflected> {
        self.stage
            .known_settings(name)
            .map(|settings| Reflected::new(&settings))
    }

    fn set_view_settings(&mut self, name: &str, settings: &Reflected) -> Result<(), String> {
        let settings: ViewSettings = settings.get().map_err(|error| error.to_string())?;
        self.stage.set_known_settings(name, settings)
    }

    fn reports(&self) -> Vec<(String, Reflected)> {
        let mut reports = Vec::new();
        if let Some(open) = self.stage.drawing() {
            let assets = Reflected::new(&open.cache().report());
            reports.push(("assets".to_owned(), assets));
        }
        let views = Reflected::new(&self.stage.all_stats());
        reports.push(("views".to_owned(), views));
        reports
    }

    fn pick(&mut self, view: &str, at: (u32, u32), answer: PickAnswer) -> Result<(), String> {
        self.stage.pick_for(view, at, answer)
    }

    fn restores_lost_device(&self) -> bool {
        true
    }

    fn gpu_lost(&mut self, ctx: &mut Context) {
        // The frames go on until the world is drawn again.
        ctx.set_on_demand(false);
        self.log_loading();
        self.stage.release();
        self.show.lost();
    }

    fn gpu_restored(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        self.loading = Some(Loading::again());
        // The new renderer has the embedded shaders, and a reload in progress went with the lost
        // device: what the files hold is given again.
        if let Some((data, shaders)) = &mut self.watch {
            data.start_from(self.stage.assets());
            shaders.start_again();
        }
        self.open(ctx, world, true)
    }

    fn stop(&mut self, ctx: &mut Context) {
        // A run that stops right after its first whole frame, as the automated checks' do, logs the
        // load here, without the interval that holds that frame.
        self.log_loading();
        self.show.stop(ctx, &self.stage);
        tracing::info!(drawn = self.drawn, "the frames that drew the world whole");
        for (view, stats) in self.stage.all_stats() {
            tracing::info!(
                view,
                draw_calls = stats.draw_calls,
                instances = stats.instances,
                shadow_draw_calls = stats.shadow_draw_calls,
                spot_shadow_draw_calls = stats.spot_shadow_draw_calls,
                triangles = stats.triangles,
                cpu_time = ?stats.cpu_time,
                shadow_gpu_time = ?stats.shadow_gpu_time,
                spot_shadow_gpu_time = ?stats.spot_shadow_gpu_time,
                scene_gpu_time = ?stats.scene_gpu_time,
                sky_gpu_time = ?stats.sky_gpu_time,
                resolve_gpu_time = ?stats.resolve_gpu_time,
                bloom_gpu_time = ?stats.bloom_gpu_time,
                tone_mapping_gpu_time = ?stats.tone_mapping_gpu_time,
                "the view's last frame"
            );
        }
        if self.options.frame_limit.is_some_and(|limit| limit > 0) && self.drawn == 0 {
            ctx.exit_with_error("no frame drew the world whole");
        }
    }
}
