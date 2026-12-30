//! What the player sees of a game (`docs/adr/0107-the-execution-model.md`): the trait that a game
//! implements beside its rules, [`slime_sim::Simulation`].

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use slime_gfx::RenderTarget;
use slime_platform::Event;
use slime_reflect::{Reflect, ReflectError, Registry, Value};
use slime_sim::AppError;
use slime_world::{Entity, World};
use uwui::tree::Ui;

use crate::context::Context;

/// What the player sees and hears of a game: the camera, the drawing, the dev overlay
/// (`docs/adr/0107-the-execution-model.md`). It reads the world, and never writes it: every method
/// receives it as `&World`, or not at all. A change of the world that it asks for, as the dev
/// overlay's edits, is a command ([`Control::send`](slime_sim::Control::send)), which the host
/// applies between two steps
/// (`docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md`). It
/// keeps state of its own, its camera's, and runs on real time.
///
/// Every method has a default that does nothing. Only windowed runs call them; headless runs
/// ignore the presentation. [`run`](crate::run) calls:
///
/// 1. [`start`](Self::start), once, after the simulation's start, the window and the GPU open;
/// 2. for each frame, once its fixed steps ran, [`update`](Self::update), which takes what the
///    player did in the interface and sends its commands; then, once they are applied and the host
///    computed the world's transforms, [`extract`](Self::extract), which reads the world and makes
///    what the frame draws, then, when the window can show a new image, [`render`](Self::render),
///    which draws it without the world: the two calls of `docs/adr/0111-the-frame-contract.md`;
/// 3. [`stop`](Self::stop), once, after the last frame, before the simulation's stop, if the run
///    started and did not panic.
///
/// Between frames, it receives each event of the window ([`on_event`](Self::on_event)), and the
/// loss of the GPU device ([`gpu_lost`](Self::gpu_lost), [`gpu_restored`](Self::gpu_restored)).
///
/// A presentation that writes the world does not compile:
///
/// ```compile_fail,E0596
/// use slime_app::{Context, Presentation};
/// use slime_world::World;
///
/// struct Painter;
///
/// impl Presentation for Painter {
///     fn extract(&mut self, _ctx: &mut Context, world: &World) {
///         world.spawn();
///     }
/// }
/// ```
pub trait Presentation {
    /// Called once, after the simulation's [`Simulation::start`](slime_sim::Simulation::start),
    /// when the window and the GPU are open ([`Context::window`], [`Context::gpu`]): where a
    /// presentation creates its GPU objects, for targets of [`Context::surface_format`], from the
    /// world as the simulation started it.
    ///
    /// # Errors
    ///
    /// A presentation returns an error when it cannot start, for example because a shader does not
    /// compile: no frame runs, neither `stop` is called, and [`run`](crate::run) returns
    /// [`RunError::Init`](crate::RunError::Init) with this error.
    fn start(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        let _ = (ctx, world);
        Ok(())
    }

    /// Called for each event of the window that the presentation's interface did not take
    /// ([`ui`](Self::ui)), between frames, before the game's actions follow it
    /// ([`Controls`](crate::Controls)). Returns whether the presentation
    /// takes the event for itself, as a key that it alone reads: the simulation's input then does
    /// not see a key or a button that it puts down. A key or a button let go always reaches the
    /// input, so that none stays held. The default takes none.
    ///
    /// When the event is [`Event::CloseRequested`], the run stops after this call, as after
    /// [`Control::request_exit`](slime_sim::Control::request_exit).
    fn on_event(&mut self, ctx: &mut Context, event: &Event) -> bool {
        let _ = (ctx, event);
        false
    }

    /// Called once per frame, after its fixed steps and before the simulation's own update
    /// ([`Simulation::update`](slime_sim::Simulation::update)), while game time is paused too:
    /// where a presentation acts on what the player did, a menu's button pressed or a panel's value
    /// dragged, that its interface holds since the last frame ([`Ui::take_actions`]). The commands
    /// that it sends ([`Context::send`]) are applied before the frame's image, which shows them.
    fn update(&mut self, ctx: &mut Context, world: &World) {
        let _ = (ctx, world);
    }

    /// Called once per frame, after the commands and the world's transforms, before the window's
    /// image is acquired: reads the world, read only, and makes what [`render`](Self::render)
    /// draws, as `slime-world-render`'s frame builder does. It runs in frames that the window
    /// cannot show too, which `render` then does not draw. What moved during a fixed step is drawn
    /// at [`GameTime::alpha`](slime_sim::time::GameTime::alpha) of the way between its last two
    /// steps.
    fn extract(&mut self, ctx: &mut Context, world: &World) {
        let _ = (ctx, world);
    }

    /// Called once per frame that the window can show, after
    /// [`extract`](Self::extract): draws what it made into `target`, the window's image, with the
    /// GPU of [`Context::gpu`], without the world. The host shows the image once this method
    /// returns.
    ///
    /// It does not run in frames where the window cannot show a new image: while it has a size
    /// of zero (minimized), while the GPU has more than one image left to finish
    /// (`docs/adr/0344-images-that-never-queue-up.md`), or when its next image is not ready in time on Vulkan (see
    /// [`Surface::acquire`](slime_gfx::Surface::acquire); Direct3D 12 waits for it instead, and on
    /// Windows with Vulkan, wgpu treats a wait of more than one second as a lost device, which
    /// stops the run). The simulation's phases of such frames still run. A frame that draws nothing
    /// into `target`, as this default does, shows it cleared to black.
    fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
        let _ = (ctx, target);
    }

    /// The views that the last [`render`](Self::render) drew into the window's image, each by its
    /// name and its rectangle, through which a tool captures the part of the image that one draws
    /// (the development channel's capture, ADR-0126). A rectangle lies inside the image. The
    /// default names none: a tool then captures the whole image.
    fn views(&self) -> Vec<ShownView> {
        Vec::new()
    }

    /// The presentation's interface, as its last [`render`](Self::render) left it, if it has one:
    /// what a tool reads, acts on and captures element by element through the development channel
    /// (`docs/adr/0143-what-agents-see-of-the-interface.md`). A tool's action reaches it as a
    /// person's input does, the presses and the commands in the queue of actions that the
    /// presentation takes ([`Ui::take_actions`]). Its roots lie on the window's surface, their
    /// pixels the window's image's, as a tool counts them to find and capture an element.
    ///
    /// The run connects it to the window (`docs/adr/0145-text-edited.md`): before each frame, it
    /// gives its target the size of the window's images and the window's scale, which its roots
    /// fill ([`Ui::set_target_size`]); it gives it each event
    /// of the window first, which neither [`on_event`](Self::on_event) nor the game's input sees
    /// when the interface takes it, each with when it came on the host's clock, which counts a
    /// suspend ([`Ui::event`]), but the pointer's moves, which the game sees first and the
    /// interface as one, the last of a frame, before its next event or the frame; before each
    /// frame, its start, which it shows ([`Ui::set_frame_shown`]); the run's waker
    /// ([`Ui::set_waker`]); and after each frame drawn and each event that the interface took, it
    /// does what the interface's outputs ask ([`Ui::outputs`]): the pointer's shape, the input
    /// method allowed while one of its fields takes text, a text written on the system's clipboard
    /// and each read of it answered at once. The default has none.
    ///
    /// A tool's wait on its elements (`interface/wait`) is checked after
    /// [`extract`](Self::extract) and again after [`render`](Self::render) when a frame draws: a
    /// presentation frames its interface ([`Ui::frame`]) in one of them, or its waits are held
    /// until their tools' bounds. A frame that the window cannot show leaves what `render` would
    /// have framed, and the waits that it would answer, for the next frame that draws
    /// (`docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`).
    ///
    /// The interface, once given, is the same one at every call until the run ends: the outputs
    /// tell the window only what changed since the run last read them, so a presentation that
    /// gave none for a while, or another interface, would leave the window showing what the
    /// interface asked before
    /// (`docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`).
    fn ui(&mut self) -> Option<&mut Ui> {
        None
    }

    /// The settings of the view that the last [`render`](Self::render) drew under `name`, one of
    /// [`views`](Self::views), as reflection describes them: what a tool reads and changes through
    /// the development channel, as the renderer's `ViewSettings` for a view of `slime-render`
    /// (ADR-0127). `None` for a view whose settings a tool does not change, as the default gives
    /// for every view.
    fn view_settings(&self, name: &str) -> Option<Reflected> {
        let _ = name;
        None
    }

    /// Gives the view named `name` the settings that a tool changed: those that
    /// [`view_settings`](Self::view_settings) gave, a part of them changed, which reflection
    /// checked against their type and the ranges of their fields. The view draws with them from
    /// the next frame, as its renderer applies them: `slime-render` makes a view's targets at a new
    /// render scale once the size has held still.
    ///
    /// # Errors
    ///
    /// Why the presentation refuses them, which the tool is told, as the default does for every
    /// view.
    fn set_view_settings(&mut self, name: &str, settings: &Reflected) -> Result<(), String> {
        let _ = settings;
        Err(format!(
            "the game does not change the settings of its view `{name}`"
        ))
    }

    /// The reports that the presentation gives tools, each by its name and described by
    /// reflection, which the development channel lists in the game's state and reads one by one
    /// (`docs/adr/0128-asset-requests.md`): as the renderer's `CacheReport` of an asset cache,
    /// under `assets`, and its views' `RenderStats`, under `views`. They are made when a tool asks,
    /// not at each frame. The default gives none.
    fn reports(&self) -> Vec<(String, Reflected)> {
        Vec::new()
    }

    /// Picks, for a tool, the entity drawn at pixel `(x, y)` of the view that the last
    /// [`render`](Self::render) drew under `view`, one of [`views`](Self::views), counted from its
    /// rectangle's top left corner, within it (the development channel's picking,
    /// `docs/adr/0130-picking.md`): gives it to `answer` once it knows it, as a view of
    /// `slime-render` answers its picking, a frame or more later, or none where it picks nothing,
    /// which may be where something is drawn, as the editor picks nothing that its user locked.
    /// `answer` dropped without an answer tells the tool that none came, as a lost GPU device
    /// leaves it.
    ///
    /// # Errors
    ///
    /// Why it cannot pick there, which the tool is told, as the default does for every view.
    fn pick(&mut self, view: &str, (x, y): (u32, u32), answer: PickAnswer) -> Result<(), String> {
        let _ = (x, y, answer);
        Err(format!("the game does not pick in its view `{view}`"))
    }

    /// Whether the presentation goes on with a new GPU device when the run loses its own (ADR-0075):
    /// the run then opens one, between [`gpu_lost`](Self::gpu_lost) and
    /// [`gpu_restored`](Self::gpu_restored), which drop and create the presentation's GPU objects,
    /// rather than stop. Asked once, as the run starts. The default does not: a presentation that
    /// does not create its objects again stops cleanly, with
    /// [`GfxError::DeviceLost`](slime_gfx::GfxError::DeviceLost).
    fn restores_lost_device(&self) -> bool {
        false
    }

    /// Called between frames when the GPU device was lost and the run is about to open a new one,
    /// if the presentation [goes on with one](Self::restores_lost_device): the presentation
    /// drops every GPU object it made with the lost device, which [`Context::gpu`] still is, and
    /// every clone of that `Gpu`, its loads in progress included, whatever their state. The run
    /// then releases its own and opens the new device, which Direct3D 12 does only once nothing
    /// holds the lost one (ADR-0075). Objects kept past this call make the new device open on
    /// another adapter, if any, and panic if used with it. The default does nothing, which suits a
    /// presentation that keeps no GPU object between frames.
    fn gpu_lost(&mut self, ctx: &mut Context) {
        let _ = ctx;
    }

    /// Called between frames once the run opened a new GPU device after
    /// [`gpu_lost`](Self::gpu_lost): [`Context::gpu`] is the new device, and
    /// [`Context::surface_format`] the format of the window's images, which another adapter may
    /// change. The presentation creates its GPU objects again here, as in [`start`](Self::start),
    /// from the world as it is. The default does nothing.
    ///
    /// The run does not restore, and stops as without the setting, once it has opened three devices
    /// within five minutes, as a device lost again soon after each new one, when the device was
    /// lost because memory ran out, when only a CPU adapter is left where the lost device was a
    /// GPU's, or when no device opens ([`Surface::restore`](slime_gfx::Surface::restore)); nor when
    /// the run is stopping anyway. While the window's surface is given up, it waits, and restores
    /// once the surface is made again. When no device opens
    /// after `gpu_lost`, [`Context::gpu`] is `None` from then on, `stop` included.
    ///
    /// # Errors
    ///
    /// A presentation returns an error when it cannot go on with the new device. The run then stops
    /// as after [`Context::exit_with_error`], and [`run`](crate::run) returns
    /// [`RunError::App`](crate::RunError::App) with this error; but for the loss of the new device,
    /// which the run handles as any other loss (`exit_with_error` says how), opening another device
    /// within the limit above.
    fn gpu_restored(&mut self, ctx: &mut Context, world: &World) -> Result<(), AppError> {
        let _ = (ctx, world);
        Ok(())
    }

    /// Called once, after the last frame, however the run stopped, before the simulation's
    /// [`Simulation::stop`](slime_sim::Simulation::stop), unless the run did not start, it
    /// panicked, or the process ends before it stops (see [`run`](crate::run)): after a panic,
    /// neither `stop` is called. The window and the GPU still exist, but for a GPU lost that no new
    /// one replaced after [`gpu_lost`](Self::gpu_lost); a presentation that keeps a clone of the
    /// window should drop it here.
    fn stop(&mut self, ctx: &mut Context) {
        let _ = ctx;
    }
}

/// A game that shows nothing, as a program that runs only its rules.
impl Presentation for () {}

/// A view that a presentation drew into the window's image ([`Presentation::views`]): its name, and
/// its rectangle, in pixels from the image's top left corner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownView {
    /// What a tool names it by: `map`.
    pub name: String,
    /// The column of its left edge.
    pub x: u32,
    /// The row of its top edge.
    pub y: u32,
    /// Its width, at least 1.
    pub width: u32,
    /// Its height, at least 1.
    pub height: u32,
}

/// Where a presentation gives the answer of a picking that a tool asked for
/// ([`Presentation::pick`]): the entity picked at the pixel, or none, once the presentation knows
/// it. Dropped without an answer, it tells the tool that none came.
#[derive(Debug)]
pub struct PickAnswer {
    slot: PickSlot,
}

/// Where a [`PickAnswer`] puts its answer: `None` until given, then the entity found, or none.
pub(crate) type PickSlot = Arc<Mutex<Option<Option<Entity>>>>;

impl PickAnswer {
    /// An answer to give, and where the development channel finds it once given.
    #[cfg_attr(
        not(feature = "development"),
        expect(dead_code, reason = "only the development channel asks for pickings")
    )]
    pub(crate) fn new() -> (Self, PickSlot) {
        let slot = Arc::new(Mutex::new(None));
        (
            Self {
                slot: Arc::clone(&slot),
            },
            slot,
        )
    }

    /// Gives `entity`, the one picked at the pixel, or `None` where none is.
    pub fn give(self, entity: Option<Entity>) {
        *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(entity);
    }
}

/// A value described by reflection, with the registry of its type: a view's settings
/// ([`Presentation::view_settings`]), or a report ([`Presentation::reports`]). Through it, a tool
/// reads a presentation's values without `slime-app` knowing their types, and changes a view's
/// settings, its changes checked against the type and the ranges of its fields before the
/// presentation gets them back ([`Presentation::set_view_settings`]).
pub struct Reflected {
    /// Describes its type and the types it holds, through which the development channel reads and
    /// changes it.
    #[cfg_attr(
        not(feature = "development"),
        expect(
            dead_code,
            reason = "the development channel alone reads them through it"
        )
    )]
    pub(crate) registry: Registry,
    /// Its type's name.
    pub(crate) ty: String,
    /// The value.
    pub(crate) value: Value,
}

impl fmt::Debug for Reflected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reflected")
            .field("ty", &self.ty)
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

impl Reflected {
    /// `value`, described by its type's reflection.
    #[must_use]
    pub fn new<T: Reflect>(value: &T) -> Self {
        let mut registry = Registry::new();
        registry.register::<T>();
        Self {
            registry,
            ty: T::type_name(),
            value: value.to_value(),
        }
    }

    /// The value, as a value of `T`.
    ///
    /// # Errors
    ///
    /// When it is not a value of type `T`, with the part at fault.
    pub fn get<T: Reflect>(&self) -> Result<T, ReflectError> {
        T::from_value(&self.value)
    }
}
