//! What draws the world, kept from one frame to the next: the renderer, the asset cache and the
//! views while there is a GPU device, and what outlives one, the views' settings and what the world
//! asked to load.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use slime_app::{AppError, PickAnswer, ShownView};
use slime_assets::{AssetId, CookedAssets};
use slime_gfx::{Gpu, RenderTarget, TextureFormat};
#[cfg(feature = "development")]
use slime_render::Shaders;
use slime_render::{
    AssetCache, AssetHandle, AssetRequests, AssetState, Pick, Priority, RenderError, RenderStats,
    Renderer, Scene, SceneError, Sky, View, ViewDraw, ViewSettings, Viewport,
};
use slime_world::{Entity, Meshes, World};
use slime_world_render::{Frame, FrameBuilder};

use crate::show::{Picture, Seen};

/// How long the presentation sleeps between two looks at the meshes that the first frame waits for.
const LOOK_AGAIN: Duration = Duration::from_millis(1);

/// What draws the world, which [`Show`](crate::Show)'s methods receive: the views' settings and what
/// they cost, what is loaded, and, while there is a GPU device, what a game makes objects of its
/// own with.
pub struct Stage {
    /// The cooked data that the cache loads from, the last read.
    assets: CookedAssets,
    /// What a load that fails before the world is shown tells the user to do.
    how_to_cook: String,
    /// The objects of the GPU device, while there is one.
    drawing: Option<Drawing>,
    /// What the cache of a lost device had been asked, for the next one to load again.
    requests: Option<AssetRequests>,
    builder: FrameBuilder,
    /// The meshes that the first frame draws, held for the run.
    first: Vec<AssetHandle>,
    /// After a lost device, the meshes that the world hides, until they are loaded.
    hidden: Hidden,
    views: Vec<Known>,
    /// The frame built last and the views it is drawn through, until it is drawn.
    scene: Option<(Scene, Vec<Seen>)>,
    /// The world of that frame ([`World::number`]).
    world: u64,
    picks: Vec<Waiting>,
    /// Whether a frame drew the world whole with this device, and with any.
    whole: bool,
    ever_whole: bool,
    /// The first mesh that failed to load before the world was ever shown.
    failed: Option<Arc<SceneError>>,
}

/// The objects of the GPU device that draw the world, with which a game makes its own
/// ([`Stage::drawing`]).
pub struct Drawing {
    gpu: Gpu,
    renderer: Renderer,
    cache: AssetCache,
}

/// A view that a picture named, by its name: its settings and its rectangle in the window's image,
/// if the last frame drew it, and its GPU objects while the pictures name it.
struct Known {
    name: &'static str,
    settings: ViewSettings,
    view: Option<View>,
    shown: Option<Viewport>,
}

/// A picking that has not come back.
struct Waiting {
    pick: Pick,
    /// The name of the view that it was asked of.
    view: &'static str,
    /// The world of the frame that draws it ([`World::number`]), once one did: what it found names
    /// nothing in another world, as the one that a changed scene brings.
    world: Option<u64>,
    asker: Asker,
}

/// Who asked for a picking.
enum Asker {
    Game,
    Tool(PickAnswer),
}

/// The meshes that the world hides, loaded again after a lost device: the lost cache kept those that
/// had been drawn, to show them again at once.
enum Hidden {
    /// Nothing is asked: the device is the first, or they are loaded.
    Nothing,
    /// They are asked for once the world is shown.
    Wanted,
    Loading(Vec<AssetHandle>),
}

#[cfg(test)]
thread_local! {
    /// Whether the next stage that opens loses its device half-way, as a driver may.
    pub(crate) static LOSE_IN_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl fmt::Debug for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stage")
            .field(
                "views",
                &self
                    .views
                    .iter()
                    .map(|known| known.name)
                    .collect::<Vec<_>>(),
            )
            .field("whole", &self.whole)
            .finish_non_exhaustive()
    }
}

impl Drawing {
    /// The GPU device. A game that keeps a clone drops it in [`Show::lost`](crate::Show::lost).
    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// The renderer of the world, which makes the meshes and the materials of what a game draws
    /// besides it.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// The meshes and the materials of the world, as they are loaded.
    pub fn cache(&self) -> &AssetCache {
        &self.cache
    }
}

/// What a game asks and reads.
impl Stage {
    /// The GPU device and what draws the world with it: `None` between a lost device and the next.
    pub fn drawing(&self) -> Option<&Drawing> {
        self.drawing.as_ref()
    }

    /// Makes `sky` ready around the sun of `world`, which may hold lights alone, so that the frame
    /// that first draws it does not wait for it ([`FrameBuilder::prepare_sky`]); two skies are kept.
    ///
    /// # Errors
    ///
    /// When the GPU cannot make it.
    pub fn prepare_sky(&mut self, world: &World, sky: Sky) -> Result<(), RenderError> {
        match &self.drawing {
            Some(drawing) => self.builder.prepare_sky(&drawing.gpu, world, sky),
            None => Ok(()),
        }
    }

    /// Whether the world was drawn whole, every mesh that it names loaded or failed, since the run
    /// started or a new GPU device opened: it stays so when the world names a mesh later, which shows
    /// once loaded.
    pub fn whole(&self) -> bool {
        self.whole
    }

    /// Whether nothing loads, nor loads again.
    pub fn settled(&self) -> bool {
        matches!(self.hidden, Hidden::Nothing)
            && self
                .drawing
                .as_ref()
                .is_some_and(|open| open.cache.loading() == 0 && !open.cache.reloading())
    }

    /// The settings of the view `name`, those by default until something changes them: a view keeps
    /// them while no picture names it, and through a lost GPU device.
    pub fn settings(&self, name: &str) -> ViewSettings {
        self.known(name)
            .map_or_else(ViewSettings::default, |known| known.settings)
    }

    /// The settings of the view `name`, to change: the next frame draws with them.
    pub fn settings_mut(&mut self, name: &'static str) -> &mut ViewSettings {
        let index = self.know(name);
        &mut self.views[index].settings
    }

    /// What the last frame of the view `name` cost; the default before its first.
    pub fn stats(&self, name: &str) -> RenderStats {
        self.view(name).map(View::stats).unwrap_or_default()
    }

    /// The size that the view `name` is drawn at, in pixels ([`View::render_size`]).
    pub fn render_size(&self, name: &str) -> Option<(u32, u32)> {
        self.view(name)?.render_size()
    }

    /// Asks which entity is drawn at pixel `(x, y)` of the window's image, in the last view drawn
    /// there: [`Show::picked`](crate::Show::picked) receives the answer. Outside every view, nothing
    /// is asked, and nothing answered; nor is anything when the view is no longer drawn before the
    /// answer comes, the GPU device is lost or another world takes the place of the one drawn.
    pub fn pick_at(&mut self, x: u32, y: u32) {
        let hit = self.scene_views().rev().find(|(_, at)| {
            (at.x..at.x + at.width).contains(&x) && (at.y..at.y + at.height).contains(&y)
        });
        if let Some((name, at)) = hit {
            // The view was drawn: it is there.
            let _ = self.pick(name, (x - at.x, y - at.y), Asker::Game);
        }
    }
}

/// What the presentation does with it.
impl Stage {
    pub(crate) fn new(assets: CookedAssets, how_to_cook: String) -> Self {
        Self {
            assets,
            how_to_cook,
            drawing: None,
            requests: None,
            builder: FrameBuilder::new(None),
            first: Vec::new(),
            hidden: Hidden::Nothing,
            views: Vec::new(),
            scene: None,
            world: 0,
            picks: Vec::new(),
            whole: false,
            ever_whole: false,
            failed: None,
        }
    }

    pub(crate) fn assets(&self) -> &CookedAssets {
        &self.assets
    }

    /// Makes the renderer and the cache with `gpu`, for targets of `format`, and asks for the meshes
    /// of `world`: `first` before the others, then what it draws, or, after a lost device, what the
    /// last cache held.
    pub(crate) fn open(
        &mut self,
        gpu: &Gpu,
        format: TextureFormat,
        world: &World,
        first: Vec<AssetId>,
    ) -> Result<(), AppError> {
        let renderer = Renderer::new(gpu, format)?;
        #[cfg(test)]
        if LOSE_IN_OPEN.take() {
            gpu.lose();
        }
        let requests = self.requests.take();
        self.whole = false;
        if requests.is_some() {
            self.hidden = Hidden::Wanted;
            self.builder.set_priority(Priority::Soon);
        }
        let cache =
            AssetCache::with_requests(&renderer, self.assets.clone(), requests.unwrap_or_default());
        // Kept before anything else can fail: this device lost too, its requests go to the next.
        let open = self.drawing.insert(Drawing {
            gpu: gpu.clone(),
            renderer,
            cache,
        });
        self.first = open.cache.request(gpu, first, Priority::Now).into_handles();
        // The frame is not drawn: it asks for what the world draws.
        let asked = self.builder.build(world, &mut open.cache, gpu, 1.0)?;
        self.note_failures(asked.errors);
        Ok(())
    }

    /// Returns once the meshes that the first frame draws are loaded.
    ///
    /// # Errors
    ///
    /// The loss of the device; and, before the world was ever shown, a mesh that cannot be loaded.
    pub(crate) fn wait_for_first(&mut self) -> Result<(), AppError> {
        loop {
            self.poll();
            self.check_loads()?;
            let loading = |handle: &AssetHandle| matches!(handle.state(), AssetState::Loading);
            if !self.first.iter().any(loading) {
                self.builder.set_priority(Priority::Now);
                return Ok(());
            }
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    /// Takes the loads that finished, their failures logged.
    pub(crate) fn poll(&mut self) {
        let Some(Drawing { gpu, cache, .. }) = &mut self.drawing else {
            return;
        };
        let errors = cache.poll(gpu);
        for (id, error) in &errors {
            tracing::error!(%id, "a mesh of the world cannot be drawn: {error}");
        }
        self.note_failures(errors);
    }

    /// Keeps the first of `errors`, each of a mesh, until the world is first shown.
    fn note_failures(&mut self, errors: Vec<(AssetId, Arc<SceneError>)>) {
        if !self.ever_whole
            && self.failed.is_none()
            && let Some((_, error)) = errors.into_iter().next()
        {
            self.failed = Some(error);
        }
    }

    #[cfg(test)]
    pub(crate) fn has_failed(&self) -> bool {
        self.failed.is_some()
    }

    /// Whether what loads may still show the world.
    ///
    /// # Errors
    ///
    /// The loss of the device, which fails the loads without any data missing; else, before the
    /// world was ever shown, the first mesh that cannot be loaded, with how to cook it: a run that
    /// starts without its data stops, where one that lost a mesh later goes on without it.
    pub(crate) fn check_loads(&self) -> Result<(), AppError> {
        if let Some(open) = &self.drawing {
            open.gpu.check()?;
        }
        match &self.failed {
            Some(error) => Err(format!(
                "cannot load the cooked data that the world draws: {error}; {}",
                self.how_to_cook
            )
            .into()),
            None => Ok(()),
        }
    }

    /// Starts loading again what changed in `assets`, the cooked data read again: what is drawn
    /// stays until all of it is loaded ([`AssetCache::reload`]).
    pub(crate) fn reload(&mut self, assets: CookedAssets) {
        if let Some(open) = &mut self.drawing {
            open.cache.reload(&open.gpu, assets.clone());
        }
        self.assets = assets;
    }

    /// Draws with `shaders` from now on, or as before if they are refused
    /// ([`Renderer::set_shaders`]).
    #[cfg(feature = "development")]
    pub(crate) fn set_shaders(&mut self, shaders: &Shaders) -> Result<(), RenderError> {
        match &mut self.drawing {
            Some(open) => open.renderer.set_shaders(&open.gpu, shaders),
            None => Ok(()),
        }
    }

    /// Builds the frame of `world` under `sky`, what moves `alpha` of the way between its last two
    /// steps; `None` without a GPU device.
    ///
    /// # Errors
    ///
    /// As [`FrameBuilder::build`] and [`Stage::check_loads`].
    pub(crate) fn build(
        &mut self,
        world: &World,
        sky: Option<Sky>,
        alpha: f64,
    ) -> Result<Option<Frame>, AppError> {
        let Some(open) = &mut self.drawing else {
            return Ok(None);
        };
        self.builder.set_sky(sky);
        let mut frame = self
            .builder
            .build(world, &mut open.cache, &open.gpu, alpha)?;
        self.world = world.number();
        let errors = std::mem::take(&mut frame.errors);
        self.note_failures(errors);
        if !self.whole {
            self.check_loads()?;
            self.whole = frame.loading == 0;
            self.ever_whole |= self.whole;
        }
        self.load_hidden(world);
        Ok(Some(frame))
    }

    /// After a lost device, once the world is shown again, loads the meshes that it hides, the last
    /// in turn, then lets the cache keep them as it kept them before: shown again, they draw at once.
    fn load_hidden(&mut self, world: &World) {
        let Some(open) = &mut self.drawing else {
            return;
        };
        match &self.hidden {
            Hidden::Wanted if self.whole => {
                let hidden: Vec<AssetId> = world
                    .query::<&Meshes>()
                    .filter(|&(entity, _)| world.is_hidden(entity))
                    .flat_map(|(_, meshes)| meshes.ids.iter().copied())
                    .collect();
                let request = open.cache.request(&open.gpu, hidden, Priority::Later);
                self.hidden = Hidden::Loading(request.into_handles());
            }
            Hidden::Loading(handles)
                if !handles
                    .iter()
                    .any(|handle| matches!(handle.state(), AssetState::Loading)) =>
            {
                self.hidden = Hidden::Nothing;
            }
            _ => {}
        }
    }

    /// Keeps `frame`, seen as `picture` says, for [`Stage::render`] to draw, its views made and those
    /// that it no longer names let go.
    ///
    /// # Errors
    ///
    /// When the GPU cannot make a view.
    ///
    /// # Panics
    ///
    /// If two views of the picture have one name.
    pub(crate) fn keep(&mut self, frame: Frame, picture: Picture) -> Result<(), RenderError> {
        let Picture {
            views,
            exposure,
            bloom,
            ..
        } = picture;
        for (index, seen) in views.iter().enumerate() {
            assert!(
                views[..index].iter().all(|other| other.name != seen.name),
                "two views of a picture are named `{}`: each keeps its own from frame to frame",
                seen.name
            );
            self.know(seen.name);
        }
        for known in &mut self.views {
            if !views.iter().any(|seen| seen.name == known.name) {
                known.view = None;
                known.shown = None;
            } else if known.view.is_none()
                && let Some(open) = &self.drawing
            {
                known.view = Some(open.renderer.create_view(&open.gpu, known.name)?);
            }
        }
        let near = views.first().map(|main| main.camera.eye);
        let mut scene = frame.scene(near.unwrap_or_default());
        scene.exposure = exposure;
        scene.bloom = bloom;
        self.scene = Some((scene, views));
        Ok(())
    }

    /// Draws into `target` the frame kept last; returns whether there was one that was not drawn yet.
    ///
    /// # Errors
    ///
    /// As [`Renderer::render`].
    pub(crate) fn render(&mut self, target: &RenderTarget) -> Result<bool, RenderError> {
        for known in &mut self.views {
            known.shown = None;
        }
        let (Some(open), Some((scene, seen))) = (&mut self.drawing, self.scene.take()) else {
            return Ok(false);
        };
        let mut draws = Vec::with_capacity(seen.len());
        let mut known: Vec<&mut Known> = self.views.iter_mut().collect();
        for seen in &seen {
            let Some(viewport) = (seen.place)(target.width(), target.height()) else {
                continue;
            };
            let Some(index) = known.iter().position(|known| known.name == seen.name) else {
                continue;
            };
            let Known {
                view: Some(view),
                settings,
                shown,
                ..
            } = known.swap_remove(index)
            else {
                continue;
            };
            view.set_settings(*settings);
            *shown = Some(viewport);
            let mut draw = ViewDraw::new(view, seen.camera, target);
            draw.viewport = Some(viewport);
            draw.drawings = Some(&seen.drawings);
            draws.push(draw);
        }
        let rendered = open.renderer.render(&open.gpu, &scene, &mut draws);
        drop(draws);
        if let Err(error) = rendered {
            for known in &mut self.views {
                known.shown = None;
            }
            return Err(error);
        }
        // The views' order, in which one drawn over another is found first.
        self.views.sort_by_key(|known| {
            seen.iter()
                .position(|seen| seen.name == known.name)
                .unwrap_or(usize::MAX)
        });
        let views = &self.views;
        self.picks.retain_mut(|waiting| {
            waiting.world.get_or_insert(self.world);
            // One asked of a view that is no longer drawn would never be answered.
            views
                .iter()
                .any(|known| known.name == waiting.view && known.shown.is_some())
        });
        Ok(true)
    }

    /// The views that the last frame drew, each with its rectangle, the last drawn last.
    fn scene_views(&self) -> impl DoubleEndedIterator<Item = (&'static str, Viewport)> {
        self.views
            .iter()
            .filter_map(|known| Some((known.name, known.shown?)))
    }

    /// Those views, as tools read them.
    pub(crate) fn shown(&self) -> Vec<ShownView> {
        self.scene_views()
            .map(|(name, at)| ShownView {
                name: name.to_owned(),
                x: at.x,
                y: at.y,
                width: at.width,
                height: at.height,
            })
            .collect()
    }

    /// Asks which entity the view `name`, one of those that the last frame drew, draws at pixel
    /// `(x, y)` of its rectangle, for `answer`.
    ///
    /// # Errors
    ///
    /// When the last frame drew no such view.
    pub(crate) fn pick_for(
        &mut self,
        name: &str,
        at: (u32, u32),
        answer: PickAnswer,
    ) -> Result<(), String> {
        self.pick(name, at, Asker::Tool(answer))
    }

    fn pick(&mut self, name: &str, (x, y): (u32, u32), asker: Asker) -> Result<(), String> {
        let known = self
            .views
            .iter_mut()
            .find(|known| known.name == name && known.shown.is_some());
        let Some((view, name)) = known.and_then(|known| Some((known.view.as_mut()?, known.name)))
        else {
            return Err(format!("no view `{name}` is drawn"));
        };
        let pick = view.pick(Viewport {
            x,
            y,
            width: 1,
            height: 1,
        });
        self.picks.push(Waiting {
            pick,
            view: name,
            world: None,
            asker,
        });
        Ok(())
    }

    /// Gives the answers of the pickings that came back: the tools', here; the game's, returned.
    pub(crate) fn take_picks(&mut self, world: &World) -> Vec<Option<Entity>> {
        let mut picked = Vec::new();
        let Some(open) = &self.drawing else {
            return picked;
        };
        let mut waiting = Vec::new();
        for each in std::mem::take(&mut self.picks) {
            match each.pick.take(&open.gpu) {
                None => waiting.push(each),
                Some(Err(error)) => tracing::warn!("a picking failed: {error}"),
                // Drawn from another world: the tool is told that no answer came.
                Some(Ok(_)) if each.world != Some(world.number()) => {}
                Some(Ok(found)) => {
                    let entity =
                        Entity::from_bits(found.at(0, 0)).filter(|&entity| world.contains(entity));
                    match each.asker {
                        Asker::Tool(answer) => answer.give(entity),
                        Asker::Game => picked.push(entity),
                    }
                }
            }
        }
        self.picks = waiting;
        picked
    }

    /// Whether a picking has not come back, which the next frames draw and read.
    pub(crate) fn picking(&self) -> bool {
        !self.picks.is_empty()
    }

    /// When a view whose size changed will be drawn at its new one ([`View::resize_due`]).
    pub(crate) fn resize_due(&self) -> Option<Instant> {
        self.views
            .iter()
            .filter_map(|known| known.view.as_ref()?.resize_due())
            .min()
    }

    /// The name of each view that is drawn, and what its last frame cost.
    pub(crate) fn all_stats(&self) -> Vec<(String, RenderStats)> {
        self.views
            .iter()
            .filter_map(|known| Some((known.name.to_owned(), known.view.as_ref()?.stats())))
            .collect()
    }

    /// The settings of the view `name`, if a picture or the game ever named it.
    pub(crate) fn known_settings(&self, name: &str) -> Option<ViewSettings> {
        self.known(name).map(|known| known.settings)
    }

    /// Gives the view `name` the settings that a tool changed.
    ///
    /// # Errors
    ///
    /// When neither a picture nor the game ever named it.
    pub(crate) fn set_known_settings(
        &mut self,
        name: &str,
        settings: ViewSettings,
    ) -> Result<(), String> {
        let known = self.views.iter_mut().find(|known| known.name == name);
        let known = known.ok_or_else(|| format!("the program draws no view `{name}`"))?;
        known.settings = settings;
        Ok(())
    }

    /// Drops every object of a lost device, keeping what the next one makes them again from: what
    /// the cache was asked, the views' settings. The pickings go, a tool's told that no answer came.
    pub(crate) fn release(&mut self) {
        self.picks.clear();
        self.scene = None;
        for known in &mut self.views {
            known.view = None;
            known.shown = None;
        }
        self.builder.release();
        self.hidden = Hidden::Nothing;
        // A load that the loss failed misses no data; one that fails for its own reason fails again.
        self.failed = None;
        if let Some(open) = self.drawing.take() {
            self.requests = Some(open.cache.into_requests());
        }
    }

    fn known(&self, name: &str) -> Option<&Known> {
        self.views.iter().find(|known| known.name == name)
    }

    fn view(&self, name: &str) -> Option<&View> {
        self.known(name)?.view.as_ref()
    }

    /// Where the view `name` is among those known, which it joins if it is new.
    fn know(&mut self, name: &'static str) -> usize {
        if let Some(index) = self.views.iter().position(|known| known.name == name) {
            return index;
        }
        self.views.push(Known {
            name,
            settings: ViewSettings::default(),
            view: None,
            shown: None,
        });
        self.views.len() - 1
    }
}
