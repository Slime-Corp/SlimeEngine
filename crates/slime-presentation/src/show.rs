//! What a game adds to the engine's presentation of its world: its camera, and whatever else it
//! shows of its own.

use slime_app::uwui::tree::Ui;
use slime_app::{AppError, Context};
use slime_assets::{AssetId, CookedAssets};
use slime_gfx::RenderTarget;
use slime_platform::Event;
use slime_render::{Camera, Drawings, Sky, Viewport};
use slime_world::{Entity, World};
use slime_world_render::Frame;

use crate::stage::Stage;

/// What a game shows of its world through [`WorldPresentation`](crate::WorldPresentation), which
/// calls it: [`picture`](Self::picture), where the world is seen from, is all that a game must
/// write. Every other method has a default that does nothing.
///
/// As [`Presentation`](slime_app::Presentation), it reads the world and never writes it; what it asks
/// to change, it sends as commands ([`Context::send`]), from [`update`](Self::update) for the
/// frame's own image to show it. An error that a method returns stops the run
/// ([`Context::exit_with_error`]), but for the loss of the GPU device, which the presentation goes
/// on after; a method that passes an error on keeps its cause, by which the loss is known.
pub trait Show {
    /// How `world` is seen in this frame, called once per frame before its image is built, what
    /// finished loading taken: the cameras, the sky, the exposure and the bloom. What a game changes
    /// at each frame in the materials of the world, it changes here
    /// ([`Drawing::cache`](crate::Drawing::cache)).
    ///
    /// # Errors
    ///
    /// When the game cannot go on.
    fn picture(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
    ) -> Result<Picture, AppError>;

    /// The meshes that the first frame must draw, as those of the player's character: the run waits
    /// for them before it draws, while the rest of the world loads in the background. They stay
    /// loaded for the run, whatever the world draws. Asked as the run starts, and again with a new GPU
    /// device.
    fn first(&self, world: &World) -> Vec<AssetId> {
        let _ = world;
        Vec::new()
    }

    /// Called when the GPU device is open, as the run starts and again with the one that replaces a
    /// lost one, `restored` then, once the world's meshes are asked for: where a game makes GPU
    /// objects of its own ([`Stage::drawing`]) and skies ahead ([`Stage::prepare_sky`]).
    ///
    /// # Errors
    ///
    /// When the game cannot make them.
    fn opened(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
        restored: bool,
    ) -> Result<(), AppError> {
        let _ = (ctx, world, stage, restored);
        Ok(())
    }

    /// Called with the cooked data that the world is drawn from, before [`opened`](Self::opened) and
    /// each time that it changed and loads again: where a game finds in it what it changes, as a
    /// material by its name.
    fn assets_read(&mut self, assets: &CookedAssets) {
        let _ = assets;
    }

    /// Called for each event of the window that the interface did not take, as
    /// [`Presentation::on_event`](slime_app::Presentation::on_event) says: returns whether the game's
    /// rules are not to see it.
    fn on_event(&mut self, ctx: &mut Context, stage: &mut Stage, event: &Event) -> bool {
        let _ = (ctx, stage, event);
        false
    }

    /// Called once per frame, after its steps, as
    /// [`Presentation::update`](slime_app::Presentation::update) says: where a game acts on what the
    /// player did in its interface.
    fn update(&mut self, ctx: &mut Context, world: &World, stage: &mut Stage) {
        let _ = (ctx, world, stage);
    }

    /// Called once `frame` is built of `world`, before it is drawn: where a game changes what the
    /// image shows and the world does not hold, as a fire's light that flickers, gives `views`, those
    /// of its picture, what they draw besides the world ([`Seen::drawings`]), and builds its
    /// interface.
    ///
    /// # Errors
    ///
    /// When the game cannot go on.
    fn built(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
        frame: &mut Frame,
        views: &mut [Seen],
    ) -> Result<(), AppError> {
        let _ = (ctx, world, stage, frame, views);
        Ok(())
    }

    /// Called once the views are drawn into `target`, the window's image: where a game draws its
    /// interface over them.
    ///
    /// # Errors
    ///
    /// When the game cannot go on.
    fn draw_over(
        &mut self,
        ctx: &mut Context,
        stage: &mut Stage,
        target: &RenderTarget,
    ) -> Result<(), AppError> {
        let _ = (ctx, stage, target);
        Ok(())
    }

    /// Called with the answer of a picking that the game asked for ([`Stage::pick_at`], which says when
    /// none comes), a frame or more later: the entity drawn there, if one is.
    fn picked(&mut self, entity: Option<Entity>) {
        let _ = entity;
    }

    /// The game's interface, as [`Presentation::ui`](slime_app::Presentation::ui) says.
    fn ui(&mut self) -> Option<&mut Ui> {
        None
    }

    /// Whether what the game shows moves while its time is paused, as a camera that turns on its own
    /// does. By default it does not: the paused game then draws only when something asks for a frame.
    fn moves_while_paused(&self) -> bool {
        false
    }

    /// Called when the GPU device is lost: the game drops every GPU object that it made, those of its
    /// interface included, and every clone of the `Gpu`, as
    /// [`Presentation::gpu_lost`](slime_app::Presentation::gpu_lost) says.
    /// [`opened`](Self::opened) makes them again.
    fn lost(&mut self) {}

    /// Called once, after the last frame.
    fn stop(&mut self, ctx: &mut Context, stage: &Stage) {
        let _ = (ctx, stage);
    }
}

/// How a world is seen in one frame ([`Show::picture`]). [`Picture::seen_from`] makes one, whose
/// fields a game then changes.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Picture {
    /// The views that the window shows, the first drawn first: it covers the window
    /// ([`Seen::place`]), or what it leaves holds no known color. The lights kept, when the world has
    /// more than the renderer draws, are those nearest its camera.
    pub views: Vec<Seen>,
    /// The sky, without its sun, which the world gives; `None` for a black one.
    pub sky: Option<Sky>,
    /// What the scene's light is multiplied by ([`Scene::exposure`](slime_render::Scene::exposure)).
    pub exposure: f32,
    /// The strength of the bloom ([`Scene::bloom`](slime_render::Scene::bloom)).
    pub bloom: f32,
}

impl Picture {
    /// The world seen from `camera` in one view, `main`, which fills the window, under a black sky,
    /// at an exposure of 1 and without bloom.
    #[must_use]
    pub fn seen_from(camera: Camera) -> Self {
        Self {
            views: vec![Seen::new("main", camera)],
            sky: None,
            exposure: 1.0,
            bloom: 0.0,
        }
    }
}

/// One view of the world in a frame's [`Picture`]. [`Seen::new`] makes one, whose fields a game then
/// changes.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Seen {
    /// What a tool names it by, and what its settings and its GPU objects are kept under from one
    /// frame to the next: each view of a picture has its own.
    pub name: &'static str,
    /// Where it sees the world from.
    pub camera: Camera,
    /// The rectangle of the window's image, whose width and height it is given, that it draws into,
    /// inside it; `None` where it draws nothing, as in a window too small for it. The whole image by
    /// default.
    pub place: fn(u32, u32) -> Option<Viewport>,
    /// What it draws besides the world.
    pub drawings: Drawings,
}

impl Seen {
    /// The view `name` of the world from `camera`, which fills the window.
    #[must_use]
    pub fn new(name: &'static str, camera: Camera) -> Self {
        Self {
            name,
            camera,
            place: |width, height| {
                Some(Viewport {
                    x: 0,
                    y: 0,
                    width,
                    height,
                })
            },
            drawings: Drawings::default(),
        }
    }
}
