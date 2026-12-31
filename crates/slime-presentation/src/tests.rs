//! The stage alone, without a window: the examples' yard cooked and drawn on whatever adapter the
//! machine offers, then the GPU device lost, meshes missing, views and pickings asked for. The runs
//! of the `world` example and of *Hunna Wood* check the presentation itself in a window
//! (`scripts/check.sh`, `crates/slime-mcp/tests/views.rs`, `crates/slime-mcp/tests/drive.rs`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use slime_assets::{AssetId, CookedAssets};
use slime_color::LinearColor;
use slime_gfx::{GfxError, Gpu, GpuBackend, Image, RenderTarget, TextureFormat};
use slime_math::DVec3;
use slime_render::{AntiAliasing, Camera, Sky, Viewport};
use slime_world::{Entity, Hidden, Meshes, PersistentId, SceneLibrary, World};

use crate::show::{Picture, Seen};
use crate::stage::{LOSE_IN_OPEN, Stage};

const SIZE: u32 = 128;
const HOW_TO_COOK: &str = "cook them with the cooker";
/// The yard, `examples/assets/yard.scene`.
const YARD: AssetId = AssetId::from_u128(0xa9dd8206_26b1_4fa9_b880_175e7ffa0068);

/// The examples' sources cooked in a directory of `name`'s own.
fn cooked_in(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("slime-presentation-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/assets");
    slime_cook::cook(Path::new(sources), &directory).expect("the sample cooks");
    directory
}

/// The examples' sources cooked, once for these tests.
fn sample() -> CookedAssets {
    static SAMPLE: OnceLock<PathBuf> = OnceLock::new();
    CookedAssets::open(SAMPLE.get_or_init(|| cooked_in("sample"))).expect("the manifest is read")
}

fn yard() -> World {
    let mut scenes = SceneLibrary::of(sample());
    let mut world = World::new();
    let scene = scenes.resolve(world.registry(), YARD).expect("the yard");
    world.spawn_scene("yard", &scene).expect("spawned");
    world.update_transforms();
    world
}

fn node(world: &World, name: &str) -> Entity {
    world
        .find(&PersistentId::new(["yard", "sample", name]))
        .unwrap_or_else(|| panic!("the sample has a node `{name}`"))
}

fn meshes_of(world: &World, entity: Entity) -> Vec<AssetId> {
    let meshes = world.get::<Meshes>(entity).expect("the entity has meshes");
    meshes.ids.to_vec()
}

fn picture() -> Picture {
    let mut picture = Picture::seen_from(Camera {
        eye: DVec3::new(2.0, 4.0, 9.0),
        target: DVec3::ZERO,
        ..Camera::default()
    });
    picture.exposure = std::f32::consts::PI / 100_000.0;
    // An environment of the GPU's, which must not outlive its device.
    picture.sky = Some(Sky {
        zenith: LinearColor::WHITE,
        horizon: LinearColor::WHITE,
        ground: LinearColor::BLACK,
        sun: None,
    });
    picture
}

/// A stage, its device and its window's image.
struct Played {
    gpu: Gpu,
    target: RenderTarget,
    stage: Stage,
}

impl Played {
    fn open(assets: CookedAssets, world: &World, first: Vec<AssetId>) -> Self {
        Self::open_on(Gpu::new(), assets, world, first)
    }

    /// As [`open`](Self::open), for a test that loses the device: by wgpu, since the engine's own backend
    /// puts none back yet (`docs/plan/n.md`, N8).
    fn open_to_lose(assets: CookedAssets, world: &World, first: Vec<AssetId>) -> Self {
        Self::open_on(Gpu::new_by(GpuBackend::Wgpu), assets, world, first)
    }

    fn open_on(
        gpu: Result<Gpu, GfxError>,
        assets: CookedAssets,
        world: &World,
        first: Vec<AssetId>,
    ) -> Self {
        let gpu = gpu.expect("a GPU adapter; CONTRIBUTING.md lists the drivers");
        let mut played = Self {
            target: target(&gpu),
            gpu,
            stage: Stage::new(assets, HOW_TO_COOK.to_owned()),
        };
        played.reopen(world, first);
        played.stage.wait_for_first().expect("the first meshes");
        played
    }

    fn reopen(&mut self, world: &World, first: Vec<AssetId>) {
        self.stage
            .open(&self.gpu, TextureFormat::Rgba8UnormSrgb, world, first)
            .expect("the stage opens");
    }

    /// Loses the device and opens another, as the run does, without the stage opened with it.
    fn lose(mut self) -> Self {
        self.gpu.lose();
        self.stage.release();
        drop(self.target);
        let gpu = self.gpu.restore().expect("a new device opens");
        Self {
            target: target(&gpu),
            gpu,
            stage: self.stage,
        }
    }

    /// A frame of `world` through `picture`; what the pickings that came back found.
    fn frame(&mut self, world: &World, picture: Picture) -> Vec<Option<Entity>> {
        self.stage.poll();
        let picked = self.stage.take_picks(world);
        let frame = self
            .stage
            .build(world, picture.sky, 0.0)
            .expect("the frame is built")
            .expect("a device is open");
        self.stage.keep(frame, picture).expect("the views");
        assert!(self.stage.render(&self.target).expect("drawn"));
        picked
    }

    /// Frames until the world is drawn whole and nothing loads, then the image of one more.
    fn settle(&mut self, world: &World) -> Image {
        for _ in 0..10_000 {
            self.frame(world, picture());
            if self.stage.whole() && self.stage.settled() {
                self.frame(world, picture());
                return self
                    .gpu
                    .read_render_target(&self.target)
                    .expect("read back");
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("the world still loads");
    }

    /// The answer of the picking asked last.
    fn answer(&mut self, world: &World) -> Option<Vec<Option<Entity>>> {
        for _ in 0..1000 {
            let picked = self.frame(world, picture());
            if !picked.is_empty() {
                return Some(picked);
            }
            if !self.stage.picking() {
                return None;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("the picking never came back");
    }
}

fn target(gpu: &Gpu) -> RenderTarget {
    gpu.create_render_target("window", SIZE, SIZE, TextureFormat::Rgba8UnormSrgb)
        .expect("the GPU has memory for it")
}

/// After a lost device: the same image, the views' settings kept, one of a view that is not drawn
/// too, and a mesh that had been drawn, then hidden, loaded again.
#[test]
fn a_lost_device_leaves_the_world_as_it_was_shown() {
    let mut world = yard();
    let ring = node(&world, "ring");
    let mut played = Played::open_to_lose(sample(), &world, meshes_of(&world, ring));
    let first = played.stage.drawing().expect("open").cache();
    for id in meshes_of(&world, ring) {
        assert!(first.mesh(id).is_some(), "the first meshes are waited for");
    }
    played.settle(&world);
    world.insert(ring, Hidden);
    played.stage.settings_mut("main").anti_aliasing = AntiAliasing::Off;
    played.stage.settings_mut("map").shadows = false;
    let before = played.settle(&world);
    // A picking that the lost device drew: it goes with it.
    played.stage.pick_at(SIZE / 2, SIZE / 2);
    played.frame(&world, picture());

    let mut played = played.lose();
    assert!(played.stage.drawing().is_none() && !played.stage.settled());
    assert!(played.stage.shown().is_empty(), "no view is drawn");
    assert!(!played.stage.picking());
    played.reopen(&world, meshes_of(&world, node(&world, "floor")));
    assert!(!played.stage.whole());
    let handles = |stage: &Stage| stage.drawing().expect("open").cache().report().handles;
    let [now, soon, _] = handles(&played.stage);
    assert!(now > 0 && soon > 0, "the first meshes, then the rest");
    // Lost before anything is shown, then another while the stage opens with it: the next one still
    // knows what was hidden.
    let mut played = played.lose();
    LOSE_IN_OPEN.set(true);
    let (gpu, format) = (played.gpu.clone(), TextureFormat::Rgba8UnormSrgb);
    let opened = played.stage.open(&gpu, format, &world, Vec::new());
    opened.expect_err("the device is lost");
    drop(gpu);
    let mut played = played.lose();
    played.reopen(&world, Vec::new());
    played
        .stage
        .wait_for_first()
        .expect("nothing is waited for");
    assert_eq!(handles(&played.stage)[1], 0, "all is urgent from now on");
    let after = played.settle(&world);
    assert!(before.pixels == after.pixels, "the same image");
    assert_eq!(
        played.stage.settings("main").anti_aliasing,
        AntiAliasing::Off
    );
    assert!(!played.stage.settings("map").shadows);
    let cache = played.stage.drawing().expect("open").cache();
    for id in meshes_of(&world, ring) {
        assert!(cache.mesh(id).is_some(), "what is hidden is loaded again");
    }
}

/// A device lost while the world loads for the first time fails its loads: the run goes on with the
/// next one, no data being missing.
#[test]
fn a_loss_during_the_first_load_does_not_stop_the_run() {
    let world = yard();
    let mut played = Played::open_to_lose(sample(), &world, Vec::new());
    assert!(!played.stage.whole(), "the world still loads");
    played.gpu.lose();
    let mut waited = 0;
    while !played.stage.has_failed() {
        assert!(waited < 10_000, "the loads fail with the device");
        waited += 1;
        std::thread::sleep(Duration::from_millis(1));
        played.stage.poll();
    }
    let error = played.stage.check_loads().expect_err("the device is lost");
    assert!(
        matches!(
            error.downcast_ref::<GfxError>(),
            Some(GfxError::DeviceLost { .. })
        ),
        "the loss, which the run handles, not the data: {error}"
    );
    let mut played = played.lose();
    played.reopen(&world, Vec::new());
    played.stage.wait_for_first().expect("the loads start anew");
    played.settle(&world);
}

/// Once shown, a world that names a mesh that cannot be loaded goes on without it; before, the run
/// stops, and says how to cook it.
#[test]
fn a_missing_mesh_stops_the_run_only_before_the_world_is_shown() {
    let directory = cooked_in("missing");
    let assets = CookedAssets::open(&directory).expect("the manifest is read");
    for file in fs::read_dir(&directory).expect("read") {
        let file = file.expect("a file").path();
        if file.extension().is_some_and(|kind| kind == "mesh") {
            fs::remove_file(file).expect("removed");
        }
    }
    let world = yard();
    let gpu = Gpu::new_by(GpuBackend::Wgpu).expect("a GPU adapter");
    let mut stage = Stage::new(assets, HOW_TO_COOK.to_owned());
    let first = meshes_of(&world, node(&world, "ring"));
    let error = stage
        .open(&gpu, TextureFormat::Rgba8UnormSrgb, &world, first)
        .and_then(|()| stage.wait_for_first())
        .expect_err("the meshes are missing");
    assert!(error.to_string().contains(HOW_TO_COOK), "{error}");
    fs::remove_dir_all(&directory).expect("removed");

    let mut world = yard();
    let mut played = Played::open_to_lose(sample(), &world, Vec::new());
    played.settle(&world);
    let unknown = AssetId::from_u128(1);
    let stray = world.spawn();
    let mut meshes = world
        .get::<Meshes>(node(&world, "ring"))
        .expect("meshes")
        .clone();
    meshes.ids = [unknown].into_iter().collect();
    world.insert(stray, slime_world::Transform::IDENTITY);
    world.insert(stray, meshes);
    world.update_transforms();
    played.settle(&world);
    // Nor does it stop the run when a new device loads the world again.
    let mut played = played.lose();
    played.reopen(&world, Vec::new());
    played.stage.wait_for_first().expect("the world was shown");
    played.settle(&world);
}

/// A click finds what is drawn there; the sky, nothing; outside every view, no question is asked;
/// and an answer drawn from a world that another replaced meanwhile names nothing in it.
#[test]
fn a_picking_names_what_the_world_draws() {
    let mut world = yard();
    let mut played = Played::open(sample(), &world, Vec::new());
    played.stage.pick_at(SIZE / 2, SIZE / 2);
    assert!(!played.stage.picking(), "no view is drawn yet");
    played.settle(&world);
    played.stage.pick_at(SIZE / 2, SIZE / 2);
    let found = played.answer(&world).expect("an answer");
    assert!(
        matches!(found[..], [Some(entity)] if world.get::<Meshes>(entity).is_some()),
        "{found:?}"
    );
    played.stage.pick_at(0, 0);
    assert_eq!(played.answer(&world), Some(vec![None]), "the sky");
    played.stage.pick_at(SIZE, 0);
    assert!(!played.stage.picking(), "outside every view");

    played.stage.pick_at(SIZE / 2, SIZE / 2);
    played.frame(&world, picture());
    world = yard();
    assert_eq!(played.answer(&world), None, "the world is another");
}

/// The last view drawn over a pixel is the one picked, and a view without a place, as in a window
/// too small for it, is not drawn, nor answers.
#[test]
fn a_view_is_drawn_and_picked_in_its_place() {
    let world = yard();
    let mut played = Played::open(sample(), &world, Vec::new());
    played.settle(&world);
    let corner = |place| {
        let mut picture = picture();
        let mut sky = Seen::new(
            "corner",
            Camera {
                eye: DVec3::new(0.0, 5.0, 0.0),
                target: DVec3::new(0.0, 6.0, 0.1),
                ..Camera::default()
            },
        );
        sky.place = place;
        picture.views.push(sky);
        picture
    };
    let middle = |width, height| {
        Some(Viewport {
            x: width / 4,
            y: height / 4,
            width: width / 2,
            height: height / 2,
        })
    };
    played.frame(&world, corner(middle));
    let shown = played.stage.shown();
    let names: Vec<&str> = shown.iter().map(|view| view.name.as_str()).collect();
    assert_eq!(names, ["main", "corner"]);
    assert_eq!((shown[1].x, shown[1].width), (SIZE / 4, SIZE / 2));
    played.stage.pick_at(SIZE / 2, SIZE / 2);
    let mut found = Vec::new();
    while played.stage.picking() {
        found.extend(played.frame(&world, corner(middle)));
    }
    assert_eq!(found, [None], "the corner sees the sky there");

    played.stage.pick_at(SIZE / 2, SIZE / 2);
    played.frame(&world, corner(|_, _| None));
    assert_eq!(played.stage.shown().len(), 1);
    assert!(!played.stage.picking(), "nothing would answer");
    assert!(played.stage.known_settings("corner").is_some());
    assert!(played.stage.known_settings("another").is_none());
}

#[test]
#[should_panic(expected = "two views of a picture are named `main`")]
fn two_views_of_one_name_are_refused() {
    let world = yard();
    let mut played = Played::open(sample(), &world, Vec::new());
    let mut picture = picture();
    picture.views.push(picture.views[0].clone());
    played.frame(&world, picture);
}
