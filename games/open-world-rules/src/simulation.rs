//! The rules as a simulation that a host runs: what a step does, what the player's orders do
//! between two steps, and the save when the run stops.

use std::path::Path;
use std::time::Instant;

use slime_assets::{CookedAssets, ManifestWatch};
use slime_files::HeldFile;
use slime_reflect::{Reflect, Value};
use slime_sim::{
    AppError, GameCommand, RunCommand, Simulation, SimulationContext, StepContext, error_chain,
};
use slime_world::{Command, Component, Entity, SceneLibrary, World};

use crate::actions::{self, LOAD, LOOK, QUIT, RESTART, SAVE, USE};
use crate::person::{self, Look};
use crate::saves::{self, Resume};
use crate::station::{self, Station, Time};
use crate::{place, saves::log_loaded};

/// How long a notice stays, in seconds of game time.
const NOTICE: f32 = 6.0;

/// What the game tells the player for a moment, on the station's entity: a run saved, or why it is
/// not. A save keeps none of it.
#[derive(Clone, Debug, Default, PartialEq, Reflect)]
#[reflect(name = "open_world::Notice")]
pub struct Notice {
    /// What it says; empty for nothing.
    #[reflect(transient, default)]
    pub text: String,
    /// How long it still stays, in seconds of game time.
    #[reflect(transient, default)]
    pub left: f32,
}

impl Component for Notice {}

/// What the game tells the player now in `world`, if it tells anything.
pub fn notice(world: &World) -> Option<&str> {
    let (entity, _) = station::station(world)?;
    let notice = world.get::<Notice>(entity)?;
    (!notice.text.is_empty()).then_some(notice.text.as_str())
}

/// What the player orders between two steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Order")]
enum Order {
    /// Starts a new run.
    StartAgain,
    /// Saves the run to the save's file.
    Save,
    /// Loads the run of the save's file.
    Load,
    /// Takes the cooked data that changed.
    TakeAssets,
}

/// The game's rules, which a host runs: the scenes that a run is made of and the file it is saved
/// to. All the rest is in the world.
///
/// **What the renderer tells the rules enters a step as a recorded value**, an input as those of the
/// player: nothing does yet.
pub struct OpenWorld {
    scenes: SceneLibrary,
    /// The time of day that a new run starts at.
    starts_at: Time,
    /// The file that the run is saved to, which this copy of the game holds, or why it is not saved.
    save_file: Result<HeldFile, String>,
    /// Whether the run in the save's file is resumed at the start.
    resumes: bool,
    /// What tells when the cooked data changes, and the cooked data that the run's scenes come from.
    watch: Option<(ManifestWatch, CookedAssets)>,
    /// The cooked data that changed, which [`Order::TakeAssets`] takes.
    changed: Option<CookedAssets>,
}

impl OpenWorld {
    /// The rules of a run in the place of `scenes`, saved to `save_file`: a new one at night.
    pub fn new(scenes: SceneLibrary, save_file: Result<HeldFile, String>) -> Self {
        Self {
            scenes,
            starts_at: Time::Night,
            save_file,
            resumes: false,
            watch: None,
            changed: None,
        }
    }

    /// With the run of the save's file resumed at the start, if it holds one.
    #[must_use]
    pub fn resuming(mut self) -> Self {
        self.resumes = true;
        self
    }

    /// With new runs that start at `time`.
    #[must_use]
    pub fn starting_at(mut self, time: Time) -> Self {
        self.starts_at = time;
        self
    }

    /// Following `assets`, the cooked data that its scenes come from: a scene that changes there
    /// carries the run into the place as it is now.
    #[must_use]
    pub fn watching(mut self, assets: CookedAssets) -> Self {
        self.watch = Some((ManifestWatch::new(&assets, Instant::now()), assets));
        self
    }

    /// A new run.
    fn new_run(&mut self) -> Result<World, String> {
        let mut world = place::start(&mut self.scenes)?;
        station::set_time(&mut world, self.starts_at);
        station::settle(&mut world);
        Ok(world)
    }

    /// Saves the run in `world` to the save's file.
    fn save_run(&self, world: &World) -> Result<(), String> {
        match &self.save_file {
            Ok(file) => saves::write(world, file.path()),
            Err(why) => Err(why.clone()),
        }
    }

    /// The run of the save's file, if it holds one, or what the player is told.
    fn saved_run(&mut self) -> Result<World, Option<String>> {
        let file = match &self.save_file {
            Ok(file) => file.path().to_owned(),
            Err(why) => return Err(Some(format!("the run is not saved: {why}"))),
        };
        match saves::resume_from(&file, &mut self.scenes) {
            Resume::Run(world) => Ok(*world),
            Resume::None(why) => Err(why),
            Resume::Keep(why) => {
                self.save_file = Err(why.clone());
                Err(Some(format!("the run is not saved: {why}")))
            }
        }
    }

    /// With the cooked data watched, whether it changed, which [`Order::TakeAssets`] then takes.
    fn assets_changed(&mut self) -> bool {
        let Some((watch, _)) = &mut self.watch else {
            return false;
        };
        match watch.poll(Instant::now()) {
            Ok(Some(assets)) => {
                self.changed = Some(assets);
                true
            }
            Ok(None) => false,
            Err(error) => {
                tracing::warn!("the cooked data cannot be read: {}", error_chain(&error));
                false
            }
        }
    }

    /// Carries the run in `world` into the place as the cooked data that changed says it. Scenes
    /// that cannot be played leave the run and the library as they were.
    fn take_assets(&mut self, world: &mut World) {
        let Some((assets, (_, before))) = self.changed.take().zip(self.watch.as_mut()) else {
            return;
        };
        if self.scenes.reload(assets.clone()).is_empty() {
            *before = assets;
            return;
        }
        let carried = place::start(&mut self.scenes).and_then(|new| {
            let (carried, loaded) = world
                .carry(new, &mut self.scenes, &mut |_, _| {})
                .map_err(|error| error_chain(&error))?;
            place::check(&carried)?;
            Ok((carried, loaded))
        });
        match carried {
            Ok((carried, loaded)) => {
                log_loaded(&loaded);
                *world = carried;
                *before = assets;
                tracing::info!("the scenes changed, and the run goes on");
            }
            Err(why) => {
                self.scenes.reload(before.clone());
                tracing::warn!("the scenes that changed are not taken: {why}");
            }
        }
    }
}

/// Tells the player `text` in `world`, and the log.
fn tell(world: &mut World, text: String) {
    tracing::info!("{text}");
    let Some((entity, _)) = station::station(world) else {
        return;
    };
    world.insert(entity, Notice { text, left: NOTICE });
}

/// Puts `run` in place of the run in `world`, everything where its state says.
fn take(world: &mut World, run: World) {
    *world = run;
    world.update_transforms();
    station::settle(world);
}

/// Makes the player look where `world` says, as a run that starts does.
fn look_from(ctx: &mut SimulationContext<'_>, world: &World) {
    let yaw = person::look(world).yaw;
    if ctx.input().value(LOOK) != yaw {
        ctx.set_input(LOOK, yaw);
    }
}

/// While no step runs, the command by which the world takes the look that the player turned, so
/// that a run saved then keeps it, and the paused game goes on turning while a key is held.
fn look_kept(ctx: &SimulationContext<'_>, world: &World) -> Option<Command> {
    let yaw = ctx.input().value(LOOK);
    if !ctx.time().game().delta().is_zero() || person::look(world).yaw == yaw {
        return None;
    }
    let (entity, _) = person::person(world)?;
    Some(Command::SetProperty {
        entity: world.persistent_id(entity)?,
        component: Look::type_name(),
        path: "yaw".parse().ok()?,
        value: Value::F32(yaw),
    })
}

impl Simulation for OpenWorld {
    fn start(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
    ) -> Result<(), AppError> {
        // A place that cannot be played stops the program before anything touches the save.
        let new = self.new_run()?;
        let saved = if self.resumes {
            self.saved_run()
        } else {
            let unsaved = self.save_file.as_ref().err();
            Err(unsaved.map(|why| format!("the run is not saved: {why}")))
        };
        match saved {
            Ok(saved) => take(world, saved),
            Err(why) => {
                take(world, new);
                if let Some(why) = why {
                    tell(world, why);
                }
            }
        }
        look_from(ctx, world);
        Ok(())
    }

    fn fixed_step(&mut self, ctx: &mut StepContext<'_>, world: &mut World) {
        let seconds = ctx.step().as_secs_f32();
        let look = Look {
            yaw: ctx.input().value(LOOK),
        };
        if let Some((entity, _)) = person::person(world)
            && let Some(mut held) = world.get_mut::<Look>(entity)
        {
            held.set_if_differs(look);
        }
        person::walk(world, actions::movement(ctx.input()), seconds);
        // Where the person stands now decides what is within reach.
        world.update_transforms();
        if ctx.input().pressed(USE)
            && let Some(act) = station::use_within_reach(world)
        {
            tracing::info!(?act, "used");
        }
        station::hoist(world, seconds);
        station::turn_doors(world, seconds);
        station::settle(world);
        fade_notice(world, seconds);
    }

    fn update(&mut self, ctx: &mut SimulationContext<'_>, world: &World) {
        if ctx.input().pressed(QUIT) {
            ctx.request_exit();
        }
        let input = ctx.input();
        let asked = [
            (input.pressed(RESTART), Order::StartAgain),
            (input.pressed(SAVE), Order::Save),
            (input.pressed(LOAD), Order::Load),
            (self.assets_changed(), Order::TakeAssets),
        ];
        let orders = asked
            .into_iter()
            .filter(|(asked, _)| *asked)
            .map(|(_, order)| GameCommand::new(&order).into());
        let look = look_kept(ctx, world).map(RunCommand::World);
        for command in look.into_iter().chain(orders) {
            if let Err(full) = ctx.send(command) {
                tracing::warn!("{full}: `{}` is not done", full.0);
            }
        }
    }

    fn command(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &GameCommand,
    ) -> Result<(), AppError> {
        match command.read()? {
            Order::StartAgain => {
                let new = self.new_run()?;
                take(world, new);
                look_from(ctx, world);
            }
            Order::Save => {
                let told = match self.save_run(world) {
                    Ok(()) => "the run is saved".to_owned(),
                    Err(why) => format!("the run is not saved: {why}"),
                };
                tell(world, told);
            }
            Order::Load => match self.saved_run() {
                Ok(saved) => {
                    take(world, saved);
                    look_from(ctx, world);
                }
                Err(why) => tell(world, why.unwrap_or("there is no save".to_owned())),
            },
            Order::TakeAssets => {
                self.take_assets(world);
                station::settle(world);
            }
        }
        Ok(())
    }

    /// What a tool or a panel changes shows at once, paused or not, and a look that it gives is the
    /// player's from then on.
    fn apply(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &Command,
    ) -> Result<(), AppError> {
        let before = person::look(world);
        world.carry_out(command)?;
        station::settle(world);
        if person::look(world) != before {
            look_from(ctx, world);
        }
        Ok(())
    }

    /// However the run stops, but after a panic: a run that cannot be saved ends in an error, which
    /// the player sees where the game was started from.
    fn stop(&mut self, ctx: &mut SimulationContext<'_>, world: &mut World) {
        if let Err(why) = self.save_run(world) {
            ctx.exit_with_error(format!("the run is not saved: {why}"));
        }
    }

    fn scenes(&mut self) -> Option<&mut SceneLibrary> {
        Some(&mut self.scenes)
    }

    fn save(&mut self, world: &World, file: &Path) -> Result<(), AppError> {
        Ok(saves::write(world, file)?)
    }

    fn load(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        file: &Path,
    ) -> Result<(), AppError> {
        let text = slime_files::read_text(file, slime_serialize::MAX_SIZE as u64)?;
        let new = place::start(&mut self.scenes)?;
        let (saved, loaded) = saves::resume(&text, new, &mut self.scenes)?;
        log_loaded(&loaded);
        take(world, saved);
        look_from(ctx, world);
        Ok(())
    }
}

/// Takes `seconds` off the notice of `world`, which goes once its time is over.
fn fade_notice(world: &mut World, seconds: f32) {
    let holder: Option<Entity> = world.query::<&Station>().next().map(|(entity, _)| entity);
    let Some(mut notice) = holder.and_then(|entity| world.get_mut::<Notice>(entity)) else {
        return;
    };
    if notice.text.is_empty() {
        return;
    }
    let left = notice.left - seconds;
    *notice = if left > 0.0 {
        Notice {
            left,
            text: notice.text.clone(),
        }
    } else {
        Notice::default()
    };
}
