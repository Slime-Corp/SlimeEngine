//! The viewports: the level drawn by the editor's own asset cache and frame builder, which the
//! viewports share ([`Level`]), into an image of each that a surface of the window shows, drawn
//! again only when what it shows changed (`docs/adr/0158-the-viewport.md`), the ones not navigated
//! resting (`docs/adr/0160-two-viewports-and-blenders-way.md`). Their cameras move as
//! [`Navigation`](crate::navigation) says; the grid on the ground and the icons of the lights are
//! drawn into it, and what is selected outlined, an entity that draws nothing as its unit box, its
//! meshes' wireframe too when asked; the window asks it what is drawn where
//! (`docs/adr/0159-picking-and-the-selection.md`).

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use slime_app::InterfaceImage;
use slime_assets::{AssetId, CookedAssets};
use slime_color::LinearColor;
use slime_gfx::{AddressMode, Filter, Gpu, RenderTarget, SamplerDescriptor, TextureFormat};
use slime_look as look;
use slime_math::{DAffine3, DVec3, Vec2, Vec3};
use slime_reflect::Reflect;
use slime_render::{
    AlphaMode, AssetCache, Camera, DrawList, Drawings, Instance, Light, Line, Material, Mesh,
    MeshData, Outline, Pick, RenderError, RenderStats, Renderer, SampledTexture, Scene, UnlitData,
    View, ViewDraw, ViewSettings, facing,
};
use slime_world::{Entity, Meshes, Tick, Transform, World};
use slime_world_render::{FrameBuilder, Picker};
use uwui::display::ImageKey;
use uwui::text::{Fonts, GlyphPixels, GlyphRasterizer, TextBounds, TextStyle};

use crate::handles::{self, Gizmo, Part, Tool};
use crate::program::Lighting;

/// The key of the image of the viewport of the window's pane `pane`, from 0, in the window's
/// display list, which its surface shows.
pub(crate) fn image_key(pane: usize) -> ImageKey {
    ImageKey(1 + pane as u64)
}

/// The image of the one of `viewports` whose key in the display list is `key`, if one has it.
pub(crate) fn shown(viewports: &[Viewport], key: ImageKey) -> Option<InterfaceImage<'_>> {
    let pane = (0..viewports.len()).find(|&pane| image_key(pane) == key)?;
    viewports[pane].image().map(InterfaceImage::Target)
}

/// The name by which tools capture the viewport of the pane `pane`, from 0, change its settings and
/// read its report: `viewport`, then `viewport 2`.
pub(crate) fn name(pane: usize) -> String {
    match pane {
        0 => "viewport".to_owned(),
        pane => format!("viewport {}", pane + 1),
    }
}

/// The grid on the ground: its height, a hair above the ground so that the ground does not hide
/// it, how far it reaches from the point that the camera looks at, its spacing, color and width.
const GRID_HEIGHT: f64 = 0.005;
const GRID_REACH: f64 = 50.0;
const GRID_SPACING: f64 = 1.0;
const GRID_COLOR: LinearColor = LinearColor::rgba(0.5, 0.5, 0.5, 0.35);
const GRID_WIDTH: f32 = 1.0;

/// The side of a light's icon in the scene, in metres, and of its image, in texels.
const ICON_SIDE: f64 = 0.5;
const ICON_TEXELS: u32 = 64;

/// The size of the Lucide glyph drawn on an icon, in texels of its image.
const ICON_GLYPH: f32 = 40.0;

/// The outline of what is selected, in the colors of `slime-render`'s by default, its width in
/// logical pixels; the box of a selected entity that draws nothing, the outline's color, and its
/// width; the wireframe of what is selected, its color and width.
const OUTLINE_WIDTH: f32 = 2.0;
const BOX_WIDTH: f32 = 1.5;
const WIREFRAME_COLOR: LinearColor = LinearColor::rgba(1.0, 0.8, 0.55, 0.5);
const WIREFRAME_WIDTH: f32 = 1.0;

/// The box around what an agent proposes to change, in the pink of what agents do in the editor's
/// look, `#ff6ea6`, wider than that of what is selected, which it may surround
/// (`docs/adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md`).
const PROPOSED_COLOR: LinearColor = LinearColor::rgb(1.0, 0.156, 0.381);
const PROPOSED_WIDTH: f32 = 2.0;

/// How often a viewport draws at most while another is navigated, drawn at every frame: one
/// viewport at the full rate, the others at a tenth of a second's
/// (`docs/adr/0160-two-viewports-and-blenders-way.md`).
const RESTING: std::time::Duration = std::time::Duration::from_millis(100);

/// What the image shows: when it differs, the image is drawn again.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    /// The world drawn, the level's or the copy that a proposal was tried on, and its tick.
    world: u64,
    tick: Tick,
    camera: Camera,
    size: (u32, u32),
    settings: ViewSettings,
    marks: Marks,
}

/// What the viewport marks of the level: what is selected, outlined, and whether its wireframe is
/// drawn, in widths of `scale` pixels of the screen per logical pixel.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Marks {
    pub(crate) selection: Vec<Entity>,
    /// What the proposal that the person looks at changes, makes or deletes, each in a box of its
    /// own with what lies below it.
    pub(crate) proposed: Vec<Entity>,
    /// The count of the sets of the entities hidden that the window made, which the level holds
    /// ([`Level::hide`]).
    pub(crate) eyes: u64,
    pub(crate) wireframe: bool,
    pub(crate) scale: f32,
    /// The handles drawn over what is selected, where they stand, and the part dragged, if any
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`).
    pub(crate) handles: Option<(Tool, Gizmo, Option<Part>)>,
}

/// What the viewports share, on one GPU device: the level's meshes loaded from the cooked data, the
/// frame builder that draws the world from them, the icons of the lights, how the level is lit, the
/// picker that casts rays through it, and the edges that a wireframe read.
pub(crate) struct Level {
    cache: AssetCache,
    builder: FrameBuilder,
    icons: Icons,
    handles: HandleParts,
    lighting: Lighting,
    /// The cooked data, which the wireframe reads meshes from.
    assets: CookedAssets,
    picker: Picker,
    /// The edges of each mesh that the wireframe drew, by their ends in the mesh's space.
    edges: HashMap<AssetId, Vec<(Vec3, Vec3)>>,
    /// The entities that the user hid, which neither the frames nor the picker show, and the count
    /// of the window's set that they are (`docs/adr/0169-the-eye-and-the-lock.md`).
    hidden: HashSet<Entity>,
    hidden_made: u64,
}

impl Level {
    /// The level's meshes loaded from `assets` by `renderer`, lit as `lighting` says.
    ///
    /// # Errors
    ///
    /// When the GPU cannot make the icons.
    pub(crate) fn new(
        gpu: &Gpu,
        renderer: &Renderer,
        assets: CookedAssets,
        lighting: Lighting,
    ) -> Result<Self, RenderError> {
        Ok(Self {
            cache: AssetCache::new(renderer, assets.clone()),
            builder: FrameBuilder::new(lighting.sky),
            icons: Icons::new(gpu, renderer)?,
            handles: HandleParts::new(gpu, renderer)?,
            lighting,
            picker: Picker::new(assets.clone()),
            assets,
            edges: HashMap::new(),
            hidden: HashSet::new(),
            hidden_made: 0,
        })
    }

    /// Loads from `assets` from now on, the cooked data of a level opened since: what did not
    /// change is kept ([`AssetCache::reload`]).
    pub(crate) fn reload(&mut self, gpu: &Gpu, assets: CookedAssets) {
        self.cache.reload(gpu, assets.clone());
        self.picker = Picker::new(assets.clone());
        self.picker.set_hidden(self.hidden.clone());
        self.assets = assets;
        self.edges.clear();
    }

    /// Leaves `hidden`, the entities that the user hid, out of the frames, the casts and the marks
    /// from now on, if `made` counts another set of them than the one that it holds.
    pub(crate) fn hide(&mut self, hidden: &HashSet<Entity>, made: u64) {
        if made == self.hidden_made {
            return;
        }
        self.hidden_made = made;
        self.hidden = hidden.clone();
        self.builder.set_hidden(hidden.clone());
        self.picker.set_hidden(hidden.clone());
    }

    /// The entities that the ray from `camera` through the pixel `at` of an image of `size`
    /// pixels meets, each once, the nearest first, by the CPU ([`Picker::cast_through`]).
    pub(crate) fn cast_through(
        &mut self,
        world: &World,
        camera: &Camera,
        size: (u32, u32),
        at: [f32; 2],
    ) -> Vec<Entity> {
        let (width, height) = (size.0 as f32, size.1 as f32);
        let point = Vec2::new(at[0] / width, at[1] / height);
        let ray = camera.ray(width / height, point);
        self.picker
            .cast_through(world, 1.0, ray)
            .into_iter()
            .map(|hit| hit.entity)
            .collect()
    }

    /// Marks in `drawings` what `marks` select of `world`, which `scene` draws: the instances of
    /// each entity selected and of those below it outlined, its light's icon too; a box of a metre
    /// around each one whose own and whose children's draw nothing, as its transform places it,
    /// unless the user hid it; and the edges of their meshes, when the wireframe is asked for. What
    /// a proposal touches has a box around it, whether it draws or not, but where the user hid it.
    fn mark(&mut self, world: &World, scene: &Scene, drawings: &mut Drawings, marks: &Marks) {
        // The edges read for a wireframe, a terrain's many, are let go once it is off.
        if !marks.wireframe {
            self.edges.clear();
        }
        self.mark_proposed(world, scene, drawings, marks);
        if marks.selection.is_empty() {
            return;
        }
        let selected: HashSet<Entity> = marks.selection.iter().copied().collect();
        // Whether `entity` is selected or lies below what is.
        let marked = |entity: Entity| holders(world, entity, &selected).next().is_some();
        let outline = Outline::default();
        let mut picks = HashSet::new();
        let mut drawing = HashSet::new();
        let instances = scene.instances.iter().chain(&drawings.in_scene.instances);
        for instance in instances {
            let Some(entity) = Entity::from_bits(instance.pick) else {
                continue;
            };
            let mut above = holders(world, entity, &selected).peekable();
            if above.peek().is_some() {
                picks.insert(instance.pick);
                drawing.extend(above);
            }
        }
        drawings.outline = Outline {
            picks,
            width: OUTLINE_WIDTH * marks.scale,
            ..outline
        };
        for &entity in &marks.selection {
            if drawing.contains(&entity) || self.hidden.contains(&entity) {
                continue;
            }
            let Some(place) = placed(world, entity) else {
                continue;
            };
            let corners = corners(DVec3::ZERO, DVec3::splat(0.5));
            drawings.over_image.lines.extend(box_edges(
                corners.map(|corner| place.transform_point3(corner)),
                outline.seen,
                BOX_WIDTH * marks.scale,
            ));
        }
        if marks.wireframe {
            self.wireframe(world, &marked, marks.scale, &mut drawings.over_image.lines);
        }
    }

    /// Adds to `drawings` a box around each entity that `marks` say a proposal touches: around what
    /// `scene` draws of it and of what lies below it, or a metre around where `world` places it if
    /// that draws nothing.
    fn mark_proposed(&self, world: &World, scene: &Scene, drawings: &mut Drawings, marks: &Marks) {
        if marks.proposed.is_empty() {
            return;
        }
        let mut boxes: HashMap<Entity, Option<(DVec3, DVec3)>> = marks
            .proposed
            .iter()
            .map(|&entity| (entity, None))
            .collect();
        for instance in &scene.instances {
            let Some(entity) = Entity::from_bits(instance.pick) else {
                continue;
            };
            let drawn = instance_box(instance);
            for above in std::iter::successors(Some(entity), |&entity| world.parent(entity)) {
                if let Some(held) = boxes.get_mut(&above) {
                    *held = Some(
                        held.map_or(drawn, |(low, high)| (low.min(drawn.0), high.max(drawn.1))),
                    );
                }
            }
        }
        for entity in &marks.proposed {
            if self.hidden.contains(entity) {
                continue;
            }
            let around = match boxes[entity] {
                Some((low, high)) => corners((low + high) / 2.0, (high - low) / 2.0),
                None => match placed(world, *entity) {
                    Some(place) => corners(DVec3::ZERO, DVec3::splat(0.5))
                        .map(|corner| place.transform_point3(corner)),
                    None => continue,
                },
            };
            // An agent may place it past what numbers hold: nothing shows there, as the bar says.
            if around.iter().all(|corner| corner.is_finite()) {
                let width = PROPOSED_WIDTH * marks.scale;
                let edges = box_edges(around, PROPOSED_COLOR, width);
                drawings.over_image.lines.extend(edges);
            }
        }
    }

    /// Adds to `lines` the edges of the meshes of each entity of `world` that `marked` says, but
    /// those hidden, as its transform places them, in widths of `scale` pixels per logical pixel; a
    /// mesh that cannot be read is left out.
    fn wireframe(
        &mut self,
        world: &World,
        marked: &dyn Fn(Entity) -> bool,
        scale: f32,
        lines: &mut Vec<Line>,
    ) {
        for (entity, meshes) in world.query::<&Meshes>() {
            if world.is_hidden(entity) || self.hidden.contains(&entity) || !marked(entity) {
                continue;
            }
            let Some(place) = placed(world, entity) else {
                continue;
            };
            for &id in &meshes.ids {
                let assets = &self.assets;
                let edges = self.edges.entry(id).or_insert_with(|| edges(assets, id));
                lines.extend(edges.iter().map(|&(from, to)| Line {
                    from: place.transform_point3(from.as_dvec3()),
                    to: place.transform_point3(to.as_dvec3()),
                    color: WIREFRAME_COLOR,
                    width: WIREFRAME_WIDTH * scale,
                }));
            }
        }
    }

    /// The sphere around what `world` draws of `entities` and the entities below them, or of the
    /// whole level when `entities` is empty: its center and radius, the box of each mesh, and the
    /// place of an entity that draws none, a metre around it, what the user hid left out;
    /// [`Framing::Loading`] while meshes
    /// that the world names still load, which the window asks again at a later frame.
    ///
    /// # Errors
    ///
    /// As [`FrameBuilder::build`].
    pub(crate) fn bounds(
        &mut self,
        gpu: &Gpu,
        world: &World,
        entities: &[Entity],
    ) -> Result<Framing, RenderError> {
        let frame = self.builder.build(world, &mut self.cache, gpu, 1.0)?;
        if frame.loading > 0 {
            return Ok(Framing::Loading);
        }
        // One walk up from each instance, whatever the number of entities: a marquee selects
        // thousands.
        let wanted: HashSet<Entity> = entities.iter().copied().collect();
        let mut drawing = HashSet::new();
        let mut boxes: Vec<(DVec3, DVec3)> = Vec::new();
        for instance in &frame.instances {
            let Some(entity) = Entity::from_bits(instance.pick) else {
                continue;
            };
            let mut above = holders(world, entity, &wanted).peekable();
            if entities.is_empty() || above.peek().is_some() {
                boxes.push(instance_box(instance));
                drawing.extend(above);
            }
        }
        // The selected entities that draw nothing, a metre around where they stand, but those
        // hidden.
        for &entity in entities
            .iter()
            .filter(|entity| !self.hidden.contains(entity))
        {
            if !drawing.contains(&entity)
                && let Some(at) = world.interpolated_transform(entity, 1.0)
            {
                boxes.push((at.translation - DVec3::ONE, at.translation + DVec3::ONE));
            }
        }
        let joined = boxes
            .into_iter()
            .reduce(|(low, high), (other_low, other_high)| {
                (low.min(other_low), high.max(other_high))
            });
        Ok(joined.map_or(Framing::Nothing, |(low, high)| {
            Framing::Sphere((low + high) / 2.0, (high - low).length() / 2.0)
        }))
    }
}

/// The entities of `among` that `entity` is or lies below, the nearest first.
fn holders<'a>(
    world: &'a World,
    entity: Entity,
    among: &'a HashSet<Entity>,
) -> impl Iterator<Item = Entity> + 'a {
    std::iter::successors(Some(entity), |&entity| world.parent(entity))
        .filter(|each| among.contains(each))
}

/// A viewport's view and its image, which the level shared by every viewport is drawn into.
pub(crate) struct Viewport {
    view: View,
    format: TextureFormat,
    /// The image that the surface shows, at the surface's size in pixels.
    image: Option<RenderTarget>,
    /// What the image shows, once drawn.
    shown: Option<Shown>,
    /// Whether the last frame built waited for meshes still loading.
    loading: bool,
    /// What the next [`Viewport::draw`] draws.
    pending: Option<(Scene, Camera, Drawings)>,
    settings: ViewSettings,
    /// How many times it drew its image: a test of drawing on demand counts them.
    draws: u64,
    /// Its name, which names its image too.
    name: String,
    /// When it last made ready what it draws, which it does at most every [`RESTING`] while
    /// another viewport is navigated.
    drawn_at: Option<Instant>,
    /// How many pickings wait for a frame that draws them: the view draws one at each frame, the
    /// oldest first ([`View::pick`]), and the next ones draw the image whatever it shows until
    /// each has been.
    forced: usize,
}

impl Viewport {
    /// A viewport named `name` ([`name`]) that `renderer` draws, in its format.
    ///
    /// # Errors
    ///
    /// When the GPU cannot make the view.
    pub(crate) fn new(
        gpu: &Gpu,
        renderer: &Renderer,
        name: &str,
        format: TextureFormat,
    ) -> Result<Self, RenderError> {
        Ok(Self {
            view: renderer.create_view(gpu, name)?,
            name: name.to_owned(),
            drawn_at: None,
            forced: 0,
            format,
            image: None,
            shown: None,
            loading: false,
            pending: None,
            settings: ViewSettings::default(),
            draws: 0,
        })
    }

    /// The image that the surface shows, once made.
    pub(crate) fn image(&self) -> Option<&RenderTarget> {
        self.image.as_ref()
    }

    /// Draws it as `settings` say from the next frame.
    pub(crate) fn set_settings(&mut self, settings: ViewSettings) {
        self.settings = settings;
    }

    /// Whether it built an image of its level.
    pub(crate) fn shown(&self) -> bool {
        self.shown.is_some()
    }

    /// Whether its image, once drawn, shows `world` as it is, with every mesh.
    pub(crate) fn shows(&self, world: &World) -> bool {
        let shown = self.shown.as_ref();
        !self.loading
            && shown
                .is_some_and(|shown| (shown.world, shown.tick) == (world.number(), world.tick()))
    }

    /// Whether the last image that it built waited for meshes still loading.
    pub(crate) fn loading(&self) -> bool {
        self.loading
    }

    /// Draws its image again at the next frame, as after the level's cooked data was read again.
    pub(crate) fn redraw(&mut self) {
        self.shown = None;
    }

    /// Asks what is drawn in `area` of its image, in its pixels, which the next frame draws
    /// ([`View::pick`]): its answer comes a frame or two later.
    pub(crate) fn pick(&mut self, area: slime_render::Viewport) -> Pick {
        self.forced += 1;
        self.view.pick(area)
    }

    /// What it reports to tools: how many times it drew its image, and what the last took.
    pub(crate) fn report(&self) -> Report {
        Report {
            draws: self.draws,
            stats: self.view.stats(),
        }
    }

    /// Makes ready what the next [`Viewport::draw`] draws of `world`, through `level`, from
    /// `camera`, at `size` in pixels, at `now`, marking it as `marks` say, if what the image shows
    /// changed: the world, the camera, the size, the settings or the marks, a mesh that came since
    /// the last frame, or a new size that has held still ([`View::resize_due`]); or if a picking
    /// waits for a frame. While another viewport is navigated, as `resting` says, it does so at
    /// most every [`RESTING`], but for an image just made, which it draws at once. Gives when the
    /// window is to ask for a frame: at once while meshes still load, or as its rest ends.
    ///
    /// # Errors
    ///
    /// When the GPU cannot make the image, or the frame cannot be built
    /// ([`FrameBuilder::build`]).
    #[expect(
        clippy::too_many_arguments,
        reason = "what a frame of the window gives each viewport, gathered by the window"
    )]
    pub(crate) fn prepare(
        &mut self,
        level: &mut Level,
        gpu: &Gpu,
        world: &World,
        camera: Camera,
        size: (u32, u32),
        marks: &Marks,
        resting: bool,
        now: Instant,
    ) -> Result<Option<Instant>, RenderError> {
        if self
            .image
            .as_ref()
            .is_none_or(|image| (image.width(), image.height()) != size)
        {
            self.image = Some(gpu.create_render_target(&self.name, size.0, size.1, self.format)?);
            self.shown = None;
        }
        let shown = Shown {
            world: world.number(),
            tick: world.tick(),
            camera,
            size,
            settings: self.settings,
            marks: marks.clone(),
        };
        let settled = self.view.resize_due().is_some_and(|due| due <= now);
        if self.shown.as_ref() == Some(&shown) && !self.loading && !settled && self.forced == 0 {
            return Ok(None);
        }
        // A picking, and an image just made, are drawn at once, whatever the rest.
        if let Some(rested) = self
            .drawn_at
            .map(|drawn| drawn + RESTING)
            .filter(|&rested| resting && self.forced == 0 && self.shown.is_some() && now < rested)
        {
            return Ok(Some(rested));
        }
        self.drawn_at = Some(now);
        self.forced = self.forced.saturating_sub(1);
        let frame = level.builder.build(world, &mut level.cache, gpu, 1.0)?;
        self.loading = frame.loading > 0;
        let icons = frame
            .lights
            .iter()
            .filter_map(|&(entity, light)| {
                let (position, material) = match light {
                    Light::Point(light) => (light.position, &level.icons.point),
                    Light::Spot(light) => (light.position, &level.icons.spot),
                    // A directional light shows where its entity stands, the sky's sun nowhere.
                    Light::Directional(_) => (
                        world.interpolated_transform(entity, 1.0)?.translation,
                        &level.icons.directional,
                    ),
                };
                // Above the light, out of the lamp that holds it.
                let above = position + DVec3::Y * ICON_SIDE;
                let mut icon = Instance::new(
                    &level.icons.square,
                    material,
                    facing(above, camera.eye, ICON_SIDE),
                );
                icon.casts_shadows = false;
                // Picked as its light, which a click selects.
                icon.pick = entity.to_bits();
                Some(icon)
            })
            .collect();
        let mut drawings = Drawings {
            in_scene: DrawList {
                lines: Line::grid(
                    camera.target,
                    GRID_HEIGHT,
                    GRID_REACH,
                    GRID_SPACING,
                    GRID_COLOR,
                    GRID_WIDTH,
                ),
                instances: icons,
            },
            ..Drawings::default()
        };
        let mut scene = frame.scene(camera.eye);
        level.mark(world, &scene, &mut drawings, marks);
        if let Some((tool, gizmo, dragged)) = marks.handles {
            level.handles.draw(tool, &gizmo, dragged, &mut drawings);
        }
        scene.exposure = level.lighting.exposure;
        scene.bloom = level.lighting.bloom;
        self.pending = Some((scene, camera, drawings));
        self.shown = Some(shown);
        Ok(self.loading.then_some(now))
    }

    /// Draws what [`Viewport::prepare`] made ready into the image, if anything. Gives when a new
    /// size of the image that has not held still yet will have, at which the window asks for a
    /// frame ([`View::resize_due`]).
    ///
    /// # Errors
    ///
    /// When the renderer cannot draw it ([`Renderer::render`]).
    pub(crate) fn draw(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
    ) -> Result<Option<Instant>, RenderError> {
        let (Some((scene, camera, drawings)), Some(image)) = (self.pending.take(), &self.image)
        else {
            return Ok(self.view.resize_due());
        };
        self.view.set_settings(self.settings);
        let mut draw = ViewDraw::new(&mut self.view, camera, image);
        draw.drawings = Some(&drawings);
        renderer.render(gpu, &scene, &mut [draw])?;
        self.draws += 1;
        Ok(self.view.resize_due())
    }
}

/// Where `world` places `entity` and its meshes, as the frame builder draws them: its transform,
/// its stretch with it; `None` for an entity without a transform.
fn placed(world: &World, entity: Entity) -> Option<DAffine3> {
    let stretch = world.get::<Transform>(entity)?.stretch;
    Some(
        world
            .interpolated_transform(entity, 1.0)?
            .to_affine(stretch),
    )
}

/// The eight corners of the box around `center`, `half` its size: two whose places differ by one
/// bit are the ends of an edge.
fn corners(center: DVec3, half: DVec3) -> [DVec3; 8] {
    std::array::from_fn(|corner| {
        let sign = |bit: usize| if corner & bit == 0 { -1.0 } else { 1.0 };
        center + half * DVec3::new(sign(1), sign(2), sign(4))
    })
}

/// The twelve edges of the box of `corners` ([`corners`]), drawn in `color`, `width` pixels wide.
fn box_edges(corners: [DVec3; 8], color: LinearColor, width: f32) -> impl Iterator<Item = Line> {
    (0..8)
        .flat_map(|from| [1, 2, 4].map(|axis| (from, axis)))
        .filter(|(from, axis)| from & axis == 0)
        .map(move |(from, axis)| Line {
            from: corners[from],
            to: corners[from | axis],
            color,
            width,
        })
}

/// The lowest and highest corners of the box of the world that holds the mesh of `instance`, where
/// it places it.
fn instance_box(instance: &Instance) -> (DVec3, DVec3) {
    let (center, half) = instance.mesh.bounds();
    let corners = corners(center.as_dvec3(), half.as_dvec3());
    corners
        .into_iter()
        .map(|corner| instance.transform.transform_point3(corner))
        .fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(low, high), at| {
            (low.min(at), high.max(at))
        })
}

/// The edges of the mesh `id` of `assets`, each once, by their ends; none, with a warning, if it
/// cannot be read.
fn edges(assets: &CookedAssets, id: AssetId) -> Vec<(Vec3, Vec3)> {
    match assets.mesh(id) {
        Ok(mesh) => edges_of(&mesh.positions, &mesh.indices),
        Err(error) => {
            tracing::warn!(%id, "a mesh is left out of the wireframe: {error}");
            Vec::new()
        }
    }
}

/// The edges of the triangles that `indices` make of `positions`, each once, whichever triangles
/// share it and whichever way they run along it, by their ends; an index beyond the positions
/// gives none.
fn edges_of(positions: &[[f32; 3]], indices: &[u32]) -> Vec<(Vec3, Vec3)> {
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for &[a, b, c] in indices.as_chunks::<3>().0 {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            if !seen.insert((from.min(to), from.max(to))) {
                continue;
            }
            if let (Some(&from), Some(&to)) =
                (positions.get(from as usize), positions.get(to as usize))
            {
                edges.push((Vec3::from(from), Vec3::from(to)));
            }
        }
    }
    edges
}

/// What the viewport reports to tools, as the report `viewport`: how many times it drew its image
/// since it was made, as the editor started or since the GPU device was last lost, which an editor
/// left alone does not change, and what its last drawing took.
#[derive(Clone, Copy, Debug, Reflect)]
#[reflect(name = "ViewportReport")]
pub(crate) struct Report {
    /// How many times it drew its image.
    pub(crate) draws: u64,
    /// What its last drawing took.
    pub(crate) stats: RenderStats,
}

/// What [`Viewport::bounds`] found to frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Framing {
    /// Meshes that the world names still load: the bounds are not known yet.
    Loading,
    /// What it was asked for draws nothing and stands nowhere.
    Nothing,
    /// The sphere around it: its center and radius, in metres.
    Sphere(DVec3, f64),
}

/// The handles' meshes and colors, unlit, opaque and double-sided: red, green and blue for the
/// axes X, Y and Z, yellow for the part dragged, white for the scale's middle.
struct HandleParts {
    arrow: Mesh,
    stick: Mesh,
    ring: Mesh,
    square: Mesh,
    cube: Mesh,
    axes: [Material; 3],
    dragged: Material,
    middle: Material,
}

impl HandleParts {
    fn new(gpu: &Gpu, renderer: &Renderer) -> Result<Self, RenderError> {
        let meshes = handles::Meshes::new();
        let material = |name: &str, color: LinearColor| {
            renderer.create_unlit_material(
                gpu,
                name,
                &UnlitData {
                    color,
                    double_sided: true,
                    ..UnlitData::default()
                },
            )
        };
        Ok(Self {
            arrow: renderer.create_mesh(gpu, "handle's arrow", &meshes.arrow)?,
            stick: renderer.create_mesh(gpu, "handle's stick", &meshes.stick)?,
            ring: renderer.create_mesh(gpu, "handle's ring", &meshes.ring)?,
            square: renderer.create_mesh(gpu, "handle's square", &meshes.square)?,
            cube: renderer.create_mesh(gpu, "handle's middle", &MeshData::cube())?,
            axes: [
                material("handle X", LinearColor::rgb(0.9, 0.12, 0.15))?,
                material("handle Y", LinearColor::rgb(0.25, 0.75, 0.1))?,
                material("handle Z", LinearColor::rgb(0.12, 0.3, 0.95))?,
            ],
            dragged: material("handle dragged", LinearColor::rgb(1.0, 0.8, 0.1))?,
            middle: material("handle's middle", LinearColor::rgb(0.9, 0.9, 0.9))?,
        })
    }

    /// Adds to what is drawn over the image the handles of `tool` that stand as `gizmo` says, the
    /// part `dragged` in its own color.
    fn draw(&self, tool: Tool, gizmo: &Gizmo, dragged: Option<Part>, drawings: &mut Drawings) {
        let mut add = |mesh: &Mesh, part: Part, material: &Material| {
            let material = if dragged == Some(part) {
                &self.dragged
            } else {
                material
            };
            let mut instance = Instance::new(mesh, material, handles::placed(gizmo, part));
            instance.casts_shadows = false;
            drawings.over_image.instances.push(instance);
        };
        for axis in 0..3 {
            match tool {
                Tool::Move => {
                    add(&self.arrow, Part::Axis(axis), &self.axes[axis]);
                    add(&self.square, Part::Plane(axis), &self.axes[axis]);
                }
                Tool::Turn => add(&self.ring, Part::Ring(axis), &self.axes[axis]),
                Tool::Scale => add(&self.stick, Part::Axis(axis), &self.axes[axis]),
            }
        }
        if tool == Tool::Scale {
            add(&self.cube, Part::Center, &self.middle);
        }
    }
}

/// The icons of the lights: a square, and a material for each kind of light, the Lucide glyph of
/// its kind in white on a dark disc, unlit and blended.
struct Icons {
    square: Mesh,
    point: Material,
    spot: Material,
    directional: Material,
}

impl Icons {
    fn new(gpu: &Gpu, renderer: &Renderer) -> Result<Self, RenderError> {
        let mut fonts = Fonts::new();
        look::register_fonts(&mut fonts);
        let mut rasterizer = GlyphRasterizer::new();
        let sampler = gpu.create_sampler(
            "light icons",
            &SamplerDescriptor {
                mag_filter: Filter::Linear,
                min_filter: Filter::Linear,
                address_u: AddressMode::ClampToEdge,
                address_v: AddressMode::ClampToEdge,
            },
        )?;
        let mut material = |name: &str| -> Result<Material, RenderError> {
            let texels = icon_texels(&mut fonts, &mut rasterizer, name);
            let texture = gpu.create_texture(
                name,
                ICON_TEXELS,
                ICON_TEXELS,
                TextureFormat::Rgba8UnormSrgb,
                &texels,
            )?;
            renderer.create_unlit_material(
                gpu,
                name,
                &UnlitData {
                    texture: Some(SampledTexture {
                        texture: &texture,
                        sampler: &sampler,
                    }),
                    alpha_mode: AlphaMode::Blend,
                    double_sided: true,
                    ..UnlitData::default()
                },
            )
        };
        Ok(Self {
            point: material("lightbulb")?,
            spot: material("flashlight")?,
            directional: material("sun")?,
            square: renderer.create_mesh(gpu, "light icon", &MeshData::square())?,
        })
    }
}

/// The texels of an icon, in sRGB with alpha: Lucide's glyph `name` in white, in the middle of a
/// dark disc whose edge fades over a texel.
fn icon_texels(fonts: &mut Fonts, rasterizer: &mut GlyphRasterizer, name: &str) -> Vec<u8> {
    let side = ICON_TEXELS as usize;
    let middle = ICON_TEXELS as f32 / 2.0;
    let mut texels: Vec<u8> = (0..side * side)
        .flat_map(|index| {
            let (x, y) = ((index % side) as f32, (index / side) as f32);
            let distance = (x + 0.5 - middle).hypot(y + 0.5 - middle);
            let alpha = (middle - 1.0 - distance).clamp(0.0, 1.0) * 0.75;
            [24, 26, 32, (alpha * 255.0).round() as u8]
        })
        .collect();
    let style = TextStyle {
        fonts: vec![look::ICON_FAMILY.to_owned()],
        size: ICON_GLYPH,
        ..TextStyle::default()
    };
    let text = look::icon(name).map(String::from).unwrap_or_default();
    let layout = fonts.lay_out(&text, &style, 1.0, TextBounds::default());
    let Some(glyph) = layout.runs().iter().flat_map(|run| run.placed()).next() else {
        return texels;
    };
    let Ok(Some(image)) = rasterizer.rasterize(fonts, glyph.key, ICON_TEXELS) else {
        return texels;
    };
    let GlyphPixels::Coverage(coverage) = &image.pixels else {
        return texels;
    };
    // The glyph's image in the middle of the disc.
    let left = (ICON_TEXELS as i64 - i64::from(image.width)) / 2;
    let top = (ICON_TEXELS as i64 - i64::from(image.height)) / 2;
    for row in 0..image.height as i64 {
        for column in 0..image.width as i64 {
            let (x, y) = (left + column, top + row);
            if !(0..ICON_TEXELS as i64).contains(&x) || !(0..ICON_TEXELS as i64).contains(&y) {
                continue;
            }
            let cover =
                f32::from(coverage[(row * i64::from(image.width) + column) as usize]) / 255.0;
            let at = (y as usize * side + x as usize) * 4;
            // White over the disc, by the glyph's coverage.
            let under = f32::from(texels[at + 3]) / 255.0;
            let alpha = cover + under * (1.0 - cover);
            for channel in 0..3 {
                let below = f32::from(texels[at + channel]) * under * (1.0 - cover);
                let value = if alpha > 0.0 {
                    (255.0 * cover + below) / alpha
                } else {
                    0.0
                };
                texels[at + channel] = value.round().clamp(0.0, 255.0) as u8;
            }
            texels[at + 3] = (alpha * 255.0).round() as u8;
        }
    }
    texels
}

#[cfg(test)]
mod tests {
    use std::fs;

    use slime_math::DVec3;
    use slime_world::Transform;

    use super::*;

    /// A level and a viewport of a renderer on the GPU that the tests run on, the level's cooked
    /// data empty, and the directory that holds it, removed by the caller.
    fn viewport(name: &str) -> (Gpu, Renderer, Level, Viewport, std::path::PathBuf) {
        let directory = std::env::temp_dir().join(format!(
            "slime-editor-viewport-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        fs::write(
            directory.join(slime_assets::MANIFEST_FILE),
            slime_assets::Manifest::new().to_bytes(),
        )
        .expect("an empty manifest");
        let assets = CookedAssets::open(&directory).expect("the cooked data");
        let gpu = Gpu::new().expect("a GPU adapter, as CONTRIBUTING.md says");
        let format = TextureFormat::Rgba8UnormSrgb;
        let renderer = Renderer::new(&gpu, format).expect("the renderer");
        let level = Level::new(&gpu, &renderer, assets, Lighting::default()).expect("the level");
        let viewport = Viewport::new(&gpu, &renderer, "viewport", format).expect("the viewport");
        (gpu, renderer, level, viewport, directory)
    }

    fn marks(selection: Vec<Entity>) -> Marks {
        Marks {
            selection,
            proposed: Vec::new(),
            eyes: 0,
            wireframe: false,
            scale: 1.0,
            handles: None,
        }
    }

    #[test]
    fn each_picking_asked_draws_the_image_once_and_then_it_rests() {
        let (gpu, mut renderer, mut level, mut viewport, directory) = viewport("picks");
        let world = World::new();
        let camera = Camera::default();
        let size = (32, 24);
        let mut frame = |viewport: &mut Viewport| {
            viewport
                .prepare(
                    &mut level,
                    &gpu,
                    &world,
                    camera,
                    size,
                    &marks(Vec::new()),
                    false,
                    Instant::now(),
                )
                .expect("prepared");
            viewport.draw(&gpu, &mut renderer).expect("drawn");
            viewport.report().draws
        };
        assert_eq!(frame(&mut viewport), 1);
        assert_eq!(frame(&mut viewport), 1, "nothing changed");
        // Two pickings asked before a frame: the view draws one at each, the oldest first.
        let area = slime_render::Viewport {
            x: 4,
            y: 4,
            width: 1,
            height: 1,
        };
        let (first, second) = (viewport.pick(area), viewport.pick(area));
        assert_eq!(frame(&mut viewport), 2);
        assert_eq!(frame(&mut viewport), 3);
        assert_eq!(frame(&mut viewport), 3, "both drawn: it rests");
        let answered = |pick: &Pick| {
            (0..100).find_map(|_| {
                // As a frame's submissions would, which the window asks for meanwhile.
                gpu.wait_idle().expect("the device is there");
                pick.take(&gpu)
            })
        };
        for pick in [first, second] {
            let picked = answered(&pick).expect("answered").expect("drawn");
            assert_eq!(picked.at(0, 0), 0, "nothing in an empty world");
        }
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn what_an_entity_lies_below_is_found_from_it_up() {
        let mut world = World::new();
        let [yard, well, bucket] = [world.spawn(), world.spawn(), world.spawn()];
        world.set_parent(well, Some(yard)).expect("below the yard");
        world.set_parent(bucket, Some(well)).expect("in the well");
        let above = |entity, among: &[Entity]| -> Vec<Entity> {
            holders(&world, entity, &among.iter().copied().collect()).collect()
        };
        assert_eq!(above(bucket, &[yard, bucket]), [bucket, yard]);
        assert_eq!(above(bucket, &[well]), [well]);
        assert!(above(yard, &[well, bucket]).is_empty(), "not from it down");
        assert!(above(bucket, &[]).is_empty());
    }

    #[test]
    fn a_viewport_that_rests_draws_at_most_once_in_its_rest() {
        let (gpu, mut renderer, mut level, mut viewport, directory) = viewport("rest");
        let world = World::new();
        let size = (32, 24);
        let start = Instant::now();
        let mut frame = |viewport: &mut Viewport, eye: f64, at: Instant| {
            let camera = Camera {
                eye: DVec3::new(eye, 0.0, 5.0),
                ..Camera::default()
            };
            let due = viewport
                .prepare(
                    &mut level,
                    &gpu,
                    &world,
                    camera,
                    size,
                    &marks(Vec::new()),
                    true,
                    at,
                )
                .expect("prepared");
            viewport.draw(&gpu, &mut renderer).expect("drawn");
            (due, viewport.report().draws)
        };
        // Its first image, drawn at once.
        assert_eq!(frame(&mut viewport, 0.0, start), (None, 1));
        // What it shows changes at every frame, a hundredth of a second apart: it draws once its
        // rest has passed, and asks for a frame then.
        let at = |milliseconds| start + std::time::Duration::from_millis(milliseconds);
        assert_eq!(frame(&mut viewport, 1.0, at(10)), (Some(at(100)), 1));
        assert_eq!(frame(&mut viewport, 2.0, at(50)), (Some(at(100)), 1));
        assert_eq!(frame(&mut viewport, 3.0, at(100)), (None, 2));
        // A picking does not wait for it.
        let area = slime_render::Viewport {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let _pick = viewport.pick(area);
        assert_eq!(frame(&mut viewport, 3.0, at(110)), (None, 3));
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_selected_entity_that_draws_nothing_shows_as_the_box_that_its_transform_places() {
        let (_gpu, _renderer, mut level, _viewport, directory) = viewport("box");
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(
            entity,
            Transform {
                translation: DVec3::new(1.0, 2.0, 3.0),
                scale: 2.0,
                ..Transform::IDENTITY
            },
        );
        let mut drawings = Drawings::default();
        level.mark(
            &world,
            &Scene::new(Vec::new()),
            &mut drawings,
            &marks(vec![entity]),
        );
        assert_eq!(drawings.over_image.lines.len(), 12, "a box's edges");
        assert!(
            drawings.outline.picks.is_empty(),
            "nothing drawn to outline"
        );
        // Two metres a side, around where it stands.
        for line in &drawings.over_image.lines {
            for end in [line.from, line.to] {
                let offset = (end - DVec3::new(1.0, 2.0, 3.0)).abs();
                assert!(offset.abs_diff_eq(DVec3::ONE, 1e-9), "{end}");
            }
            assert_eq!((line.to - line.from).length(), 2.0);
        }
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn what_is_hidden_is_neither_drawn_nor_picked_nor_marked_nor_framed() {
        let (gpu, mut renderer, mut level, mut viewport, directory) = viewport("hidden");
        let mut world = World::new();
        let lamp = world.spawn();
        world.insert(lamp, Transform::IDENTITY);
        world.insert(
            lamp,
            slime_world::Light::Point {
                color: LinearColor::WHITE,
                intensity: 1.0,
                range: None,
            },
        );
        // Facing the light's icon, which stands above it.
        let camera = Camera {
            eye: DVec3::new(0.0, ICON_SIDE, 1.5),
            target: DVec3::new(0.0, ICON_SIDE, 0.0),
            ..Camera::default()
        };
        let size = (32, 24);
        let whole = slime_render::Viewport {
            x: 0,
            y: 0,
            width: size.0,
            height: size.1,
        };
        let mut marks = marks(vec![lamp]);
        // A frame, a picking of the whole image asked or not: how many times the viewport drew,
        // and whether the picking found the lamp.
        let mut frame = |viewport: &mut Viewport, level: &mut Level, marks: &Marks, asked: bool| {
            let pick = asked.then(|| viewport.pick(whole));
            viewport
                .prepare(
                    level,
                    &gpu,
                    &world,
                    camera,
                    size,
                    marks,
                    false,
                    Instant::now(),
                )
                .expect("prepared");
            viewport.draw(&gpu, &mut renderer).expect("drawn");
            let found = pick.is_some_and(|pick| {
                let picked = (0..100)
                    .find_map(|_| {
                        gpu.wait_idle().expect("the device is there");
                        pick.take(&gpu)
                    })
                    .expect("answered")
                    .expect("drawn");
                picked.numbers.contains(&lamp.to_bits())
            });
            (viewport.report().draws, found)
        };
        // A box of a metre where it stands, in a scene that draws nothing of it.
        let boxed = |level: &mut Level, marks: &Marks| {
            let mut drawings = Drawings::default();
            level.mark(&world, &Scene::new(Vec::new()), &mut drawings, marks);
            !drawings.over_image.lines.is_empty()
        };
        let (drawn, found) = frame(&mut viewport, &mut level, &marks, true);
        assert!(found, "its icon");
        assert_eq!(
            frame(&mut viewport, &mut level, &marks, false).0,
            drawn,
            "it rests"
        );
        assert!(boxed(&mut level, &marks));
        let framing = level.bounds(&gpu, &world, &[lamp]).expect("framed");
        assert!(matches!(framing, Framing::Sphere(..)), "{framing:?}");
        // Hidden: the marks that count the window's sets draw the image again, without its icon.
        level.hide(&HashSet::from([lamp]), 1);
        marks.eyes = 1;
        let (hidden, _) = frame(&mut viewport, &mut level, &marks, false);
        assert_eq!(hidden, drawn + 1);
        assert!(
            !frame(&mut viewport, &mut level, &marks, true).1,
            "nor its icon"
        );
        assert!(!boxed(&mut level, &marks));
        // Nor does what a proposal touches of it have a box, but once it shows again.
        let proposed = Marks {
            selection: Vec::new(),
            proposed: vec![lamp],
            ..marks.clone()
        };
        assert!(!boxed(&mut level, &proposed));
        level.hide(&HashSet::new(), 2);
        let mut drawings = Drawings::default();
        level.mark(&world, &Scene::new(Vec::new()), &mut drawings, &proposed);
        let lines = &drawings.over_image.lines;
        assert_eq!(lines.len(), 12);
        assert!(lines.iter().all(|line| line.color == PROPOSED_COLOR));
        assert!(drawings.outline.picks.is_empty(), "boxed, not outlined");
        level.hide(&HashSet::from([lamp]), 3);
        let framing = level.bounds(&gpu, &world, &[lamp]).expect("framed");
        assert_eq!(framing, Framing::Nothing);
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_wireframe_draws_each_edge_of_a_mesh_once() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        // Two triangles of a square, which share their diagonal, run each way round.
        let edges = edges_of(&positions, &[0, 1, 2, 0, 2, 3]);
        assert_eq!(edges.len(), 5);
        // An index beyond the positions draws nothing.
        assert!(edges_of(&positions, &[0, 1, 9]).len() == 1);
    }
}
