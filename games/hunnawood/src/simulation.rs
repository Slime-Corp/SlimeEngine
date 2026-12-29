//! The game's rules as a simulation that a host runs (`slime_app::Simulation`,
//! `docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md`): at each
//! fixed step of game time, the hero walks where the player's actions ask, relative to where the
//! player looks, and rests by the campfire; between two steps, commands start the run again, load
//! the one saved and, with `--watch`, carry it into the scenes that change on disk; the run is
//! saved when the player asks and when the game stops, never after a panic, which leaves the last
//! save as it was. It has no GPU and no window: a test runs it with a host of its own, without
//! either.

use std::io;
use std::path::Path;
use std::time::Instant;

use slime_app::{AppError, GameCommand, RunCommand, Simulation, SimulationContext, StepContext};
use slime_assets::{CookedAssets, ManifestWatch};
use slime_files::HeldFile;
use slime_reflect::{Reflect, Value};
use slime_world::{Command, Loaded, SceneLibrary, World};

use crate::controls::{self, LOAD, LOOK, QUIT, REST, RESTART, SAVE};
use crate::look::Look;
use crate::rules::Game;
use crate::saves;
use crate::zone::Layout;

/// The game's own commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "hunnawood::Order")]
enum Order {
    /// Starts the run again.
    StartAgain,
    /// Saves the run to the save's file.
    Save,
    /// Loads the run of the save's file.
    Load,
    /// Takes the cooked data that changed.
    TakeAssets,
}

/// *Hunna Wood*'s rules, which a host runs: the game in its world, the scenes it is a game of, and
/// the save's file.
pub struct HunnaWood {
    /// The game's world, with the zone and the hero, from its making until
    /// [`Simulation::start`] gives it to the host, which keeps it.
    world: Option<World>,
    game: Game,
    /// The layout of the zone of the new game by day that the run started from, which its saves
    /// say ([`saves::save`]).
    layout: Layout,
    /// The scenes of the cooked data, the zone's, those it places and the hero's, of which a new
    /// game by day is made, which saves differ from: the scenes of the run in the world.
    scenes: SceneLibrary,
    /// The save's file, which this copy of the game holds, or why the run is not saved: the
    /// environment gives no data directory and `--save` names no file, another copy of the game
    /// holds the file, or the save there can be neither read nor set aside.
    save_file: Result<HeldFile, String>,
    /// With `--watch`, what tells when the cooked data changes, and the cooked data that the
    /// scenes of the run come from, which the library goes back to when the scenes that changed
    /// cannot be played.
    watch: Option<(ManifestWatch, CookedAssets)>,
    /// The cooked data that changed, which [`Order::TakeAssets`] takes.
    changed: Option<CookedAssets>,
}

impl HunnaWood {
    /// The rules of `game` in `world`, a game of `scenes` started from a new game whose zone's
    /// layout is `layout`, saving to `save_file`, following the cooked data that `watch` watches,
    /// if it watches it.
    pub fn new(
        (world, game): (World, Game),
        layout: Layout,
        scenes: SceneLibrary,
        save_file: Result<HeldFile, String>,
        watch: Option<(ManifestWatch, CookedAssets)>,
    ) -> Self {
        Self {
            world: Some(world),
            game,
            layout,
            scenes,
            save_file,
            watch,
            changed: None,
        }
    }

    /// The hero's look in `world`.
    fn look_in(&self, world: &World) -> Look {
        let look = world.get::<Look>(self.game.hero_entity());
        look.copied().unwrap_or(Look { yaw: 0.0 })
    }

    /// Makes the player look where `world` says, as a run that starts does.
    fn look_from(&self, ctx: &mut SimulationContext<'_>, world: &World) {
        let look = self.look_in(world);
        if ctx.input().value(LOOK) != look.yaw {
            ctx.set_input(LOOK, look.yaw);
        }
    }

    /// The command by which the world takes, while no step runs, the look that the player turned,
    /// so that a run saved or loaded again then keeps it; none once it has it. The paused game,
    /// whose frames run on demand, runs one more after each: so the view goes on turning while an
    /// arrow is held.
    fn look_kept(&self, ctx: &SimulationContext<'_>, world: &World) -> Option<Command> {
        let yaw = ctx.input().value(LOOK);
        let stands = ctx.time().game().delta().is_zero();
        if !stands || self.look_in(world).yaw == yaw {
            return None;
        }
        Some(Command::SetProperty {
            entity: world.persistent_id(self.game.hero_entity())?.clone(),
            component: "hunnawood::Look".to_owned(),
            path: "yaw".parse().expect("a path"),
            value: Value::F32(yaw),
        })
    }

    /// Saves the run in `world` to the save's file, as F5 asks and as stopping does.
    fn save_run(&mut self, world: &World) {
        let file = match &self.save_file {
            Ok(file) => file.path(),
            Err(why) => {
                tracing::error!("the run is not saved: {why}");
                return;
            }
        };
        match self.save_to(world, file) {
            Ok(()) => log_run(
                &self.game,
                world,
                &format!("the run is saved to {}", file.display()),
            ),
            Err(error) => tracing::error!("the run cannot be saved to {}: {error}", file.display()),
        }
    }

    /// Saves the run in `world` to `file`. A save written whose directory cannot be synced is saved,
    /// the log saying that a power cut may bring back the save before it.
    fn save_to(&self, world: &World, file: &Path) -> Result<(), String> {
        let text = saves::save(world, &self.layout)?;
        match slime_files::write(file, text.as_bytes()) {
            Err(error) if error.is_written() => {
                tracing::warn!("{error}");
                Ok(())
            }
            written => written.map_err(|error| error.to_string()),
        }
    }

    /// Loads the run of the save's file in place of the run in `world`, as F9 asks: the hero is
    /// drawn at once where the save puts it. A save that cannot be resumed leaves the run as it is.
    /// Returns whether it loaded one.
    fn load_run(&mut self, world: &mut World) -> bool {
        let file = match &self.save_file {
            Ok(file) => file.path().to_owned(),
            Err(why) => {
                tracing::warn!("no save is loaded: {why}");
                return false;
            }
        };
        match resume_from(&file, &mut self.scenes) {
            Resume::Run(run) => {
                self.take(world, *run);
                return true;
            }
            Resume::Nothing => {}
            Resume::Keep => self.save_file = Err(kept(&file)),
        }
        false
    }

    /// Puts `run`, a run resumed, in place of the run in `world`, its game starting at the time of
    /// day that the run's does.
    fn take(&mut self, world: &mut World, (resumed, mut game): (World, Game)) {
        game.set_starts_at_night(self.game.starts_at_night());
        *world = resumed;
        self.game = game;
        self.look_somewhere(world);
    }

    /// Makes the player look where the hero faces when the run holds no look, as the run of a save
    /// made before the game kept it.
    fn look_somewhere(&self, world: &mut World) {
        if world.get::<Look>(self.game.hero_entity()).is_none() {
            self.game.look_along_hero(world);
        }
    }

    /// With `--watch`, whether the cooked data changed, which [`Order::TakeAssets`] then takes.
    fn watch(&mut self) -> bool {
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
                tracing::warn!(
                    "the cooked data cannot be read: {error}; the game goes on with what it loaded"
                );
                false
            }
        }
    }

    /// Takes the cooked data that changed: when scenes changed, the zone's, those it places or the
    /// hero's, the run in `world` is carried into a new game of the scenes as they are now, or
    /// starts again in it when the zone's layout changed ([`saves::reload`]). Scenes that cannot be
    /// played change nothing: the library goes back to the scenes of the run. Returns whether the
    /// run starts again.
    fn take_assets(&mut self, world: &mut World) -> bool {
        let Some(assets) = self.changed.take() else {
            return false;
        };
        let mut restarted = false;
        tracing::info!("the cooked data changed: what changed loads again");
        let changed = self.scenes.reload(assets.clone());
        if !changed.is_empty() {
            let starts_at_night = self.game.starts_at_night();
            let reloaded = saves::reload(world, &self.layout, &mut self.scenes, starts_at_night);
            let reloaded = match reloaded {
                Ok(reloaded) => reloaded,
                Err(error) => {
                    if let Some((_, assets)) = &self.watch {
                        self.scenes.reload(assets.clone());
                    }
                    tracing::warn!(
                        "the scenes loaded again cannot be played: {error}; they stay as they were"
                    );
                    return false;
                }
            };
            for aside in reloaded.loaded.iter().flat_map(|loaded| &loaded.set_aside) {
                tracing::warn!(
                    entity = aside.entity,
                    component = aside.component,
                    "set aside from the run: {}",
                    aside.reason
                );
            }
            *world = reloaded.world;
            self.game = reloaded.game;
            self.layout = reloaded.layout;
            restarted = reloaded.restarted;
            if restarted {
                self.game.look_along_hero(world);
                tracing::info!("the zone's layout changed: the run starts again");
            } else {
                self.look_somewhere(world);
                tracing::info!(
                    scenes = changed.len(),
                    "the scenes changed, and the run goes on"
                );
            }
        }
        if let Some((_, watched)) = &mut self.watch {
            *watched = assets;
        }
        restarted
    }
}

impl Simulation for HunnaWood {
    fn start(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
    ) -> Result<(), AppError> {
        if let Some(run) = self.world.take() {
            *world = run;
        }
        self.look_somewhere(world);
        self.look_from(ctx, world);
        Ok(())
    }

    fn fixed_step(&mut self, ctx: &mut StepContext<'_>, world: &mut World) {
        let hero = self.game.hero_entity();
        // Where the player looks as the step ends.
        let look = Look {
            yaw: ctx.input().value(LOOK),
        };
        if self.look_in(world) != look
            && let Some(mut held) = world.get_mut::<Look>(hero)
        {
            *held = look;
        }
        let direction = look.on_ground(controls::movement(ctx.input()));
        self.game.step(world, direction, ctx.step().as_secs_f32());
        if ctx.input().pressed(REST) && self.game.rest(world) {
            let time = if self.game.night(world) {
                "night"
            } else {
                "day"
            };
            tracing::info!("the hero rests by the campfire until the {time}");
        }
    }

    fn update(&mut self, ctx: &mut SimulationContext<'_>, world: &World) {
        let input = ctx.input();
        let asked = [
            (input.pressed(RESTART), Order::StartAgain),
            (input.pressed(SAVE), Order::Save),
            (input.pressed(LOAD), Order::Load),
        ];
        if ctx.input().pressed(QUIT) {
            ctx.request_exit();
        }
        let look = self.look_kept(ctx, world).map(RunCommand::World);
        let changed = (self.watch(), Order::TakeAssets);
        let orders = asked.into_iter().chain([changed]);
        let orders = orders
            .filter(|(asked, _)| *asked)
            .map(|(_, order)| GameCommand::new(&order).into());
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
        let another_run = match command.read()? {
            Order::StartAgain => {
                self.game.restart(world);
                self.game.look_along_hero(world);
                true
            }
            Order::Save => {
                self.save_run(world);
                false
            }
            Order::Load => self.load_run(world),
            Order::TakeAssets => self.take_assets(world),
        };
        // Where the player looks runs ahead of the world while it turns: only another run says
        // where they look.
        if another_run {
            self.look_from(ctx, world);
        }
        Ok(())
    }

    /// A look that a tool or the world panel gives the hero is the player's from then on.
    fn apply(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        command: &Command,
    ) -> Result<(), AppError> {
        let before = self.look_in(world);
        world.carry_out(command)?;
        if self.look_in(world) != before {
            self.look_from(ctx, world);
        }
        Ok(())
    }

    fn stop(&mut self, _ctx: &mut SimulationContext<'_>, world: &mut World) {
        // However the run stops: Escape, the window closed, a signal, an error; never after a
        // panic, which leaves the last save as it was (ADR-0298).
        self.save_run(world);
    }

    /// The game's library, through which its editor places prefabs while it plays the zone
    /// (`docs/adr/0165-editing-while-playing.md`).
    #[cfg(feature = "development")]
    fn scenes(&mut self) -> Option<&mut SceneLibrary> {
        Some(&mut self.scenes)
    }

    fn save(&mut self, world: &World, file: &Path) -> Result<(), AppError> {
        self.save_to(world, file)?;
        log_run(
            &self.game,
            world,
            &format!("the run is saved to {}", file.display()),
        );
        Ok(())
    }

    fn load(
        &mut self,
        ctx: &mut SimulationContext<'_>,
        world: &mut World,
        file: &Path,
    ) -> Result<(), AppError> {
        let text = saves::read(file)?;
        let start = saves::start(&mut self.scenes)?;
        let (resumed, game, loaded) = saves::resume(&text, start, &mut self.scenes)?;
        log_loaded(&loaded);
        log_run(
            &game,
            &resumed,
            &format!("the run is loaded from {}", file.display()),
        );
        self.take(world, (resumed, game));
        self.look_from(ctx, world);
        Ok(())
    }
}

/// What the save's file gives a run.
enum Resume {
    /// The run of the save, resumed in a new game.
    Run(Box<(World, Game)>),
    /// No run: the file holds no save, or held one that is set aside, which the next save does not
    /// write over.
    Nothing,
    /// No run, and a save that can be neither read nor set aside, a save not checked as the zone
    /// cannot be played, or what is not a file in its place: the next save would write over it,
    /// which the game must not do.
    Keep,
}

/// The run of the save in `file`, resumed in a new game of `scenes`, if the file holds one that can
/// be resumed ([`saves::resume`]); logged either way. A save that is not resumed is set aside
/// (`slime_files::set_aside`), so that the next save does not write over it, under a name that says
/// why ([`saves::NotResumed::aside`]): `unreadable`, `earlier-version`, `later-version`,
/// `other-layout`, `unknown-content`, `unplayable`. What is not a file, a directory or a pipe, is
/// neither read nor moved.
fn resume_from(file: &Path, scenes: &mut SceneLibrary) -> Resume {
    let shown = file.display();
    match std::fs::metadata(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            tracing::info!("there is no save in {shown}");
            return Resume::Nothing;
        }
        Ok(metadata) if !metadata.is_file() => {
            tracing::warn!("{shown} is not a file: it is neither read nor set aside");
            return Resume::Keep;
        }
        _ => {}
    }
    let text = match saves::read(file) {
        Ok(text) => text,
        Err(error) => return set_aside(file, "unreadable", &error.to_string()),
    };
    let start = match saves::start(scenes) {
        Ok(start) => start,
        Err(error) => {
            tracing::warn!(
                "the save in {shown} is not resumed: the zone cannot be played: {error}"
            );
            return Resume::Keep;
        }
    };
    match saves::resume(&text, start, scenes) {
        Ok((world, game, loaded)) => {
            log_loaded(&loaded);
            log_run(&game, &world, &format!("the run resumes from {shown}"));
            Resume::Run(Box::new((world, game)))
        }
        Err(why) => set_aside(file, why.aside(), &why.to_string()),
    }
}

/// What the start of the program makes of `save_file`: the run that it gives ([`resume_from`]), none
/// for a `new` one asked, and the file to save to, no longer this one when its save must be kept.
pub fn resume_held(
    save_file: Result<HeldFile, String>,
    new: bool,
    scenes: &mut SceneLibrary,
) -> (Option<(World, Game)>, Result<HeldFile, String>) {
    let file = match save_file {
        Ok(file) => file,
        Err(why) => {
            tracing::warn!("no save is resumed, and the run is not saved: {why}");
            return (None, Err(why));
        }
    };
    if new {
        return (None, Ok(file));
    }
    match resume_from(file.path(), scenes) {
        Resume::Run(run) => (Some(*run), Ok(file)),
        Resume::Nothing => (None, Ok(file)),
        Resume::Keep => (None, Err(kept(file.path()))),
    }
}

/// Logs what loading a save said: the scenes that changed since, and what it set aside.
fn log_loaded(loaded: &Loaded) {
    for scene in &loaded.scenes_changed {
        tracing::info!("the scene `{scene}` changed since the save");
    }
    for aside in &loaded.set_aside {
        tracing::warn!(
            entity = aside.entity,
            component = aside.component,
            "set aside from the save: {}",
            aside.reason
        );
    }
}

/// Sets aside the save in `file`, which is not resumed for `why`, under a name that ends in `what`,
/// and logs it: [`Resume::Nothing`] once it is, [`Resume::Keep`] if it cannot be.
fn set_aside(file: &Path, what: &str, why: &str) -> Resume {
    match slime_files::set_aside(file, what) {
        Ok(aside) => {
            tracing::warn!(
                "the save in {} is not resumed: {why}; it is set aside as {}",
                file.display(),
                aside.display()
            );
            Resume::Nothing
        }
        Err(error) => {
            tracing::warn!(
                "the save in {} is not resumed: {why}; nor can it be set aside: {error}",
                file.display()
            );
            Resume::Keep
        }
    }
}

/// Why the run is not saved to `file`, whose save it keeps.
fn kept(file: &Path) -> String {
    format!(
        "the save in {} can be neither resumed nor set aside, and is kept as it is; --save names \
         another file",
        file.display()
    )
}

/// Logs `what`, with where the run that `game` plays in `world` stands.
pub fn log_run(game: &Game, world: &World, what: &str) {
    let hero = game.hero(world);
    tracing::info!(
        x = hero.position.x,
        z = hero.position.y,
        key = game.has_item(world),
        door = game.door_open(world),
        night = game.night(world),
        "{what}"
    );
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::Duration;

    use slime_app::{Action, Host, HostConfig};

    use slime_render::glam::Vec2;

    use super::*;
    use crate::controls::{FORWARD, RIGHT};
    use crate::look::TURN_SPEED;
    use crate::rules::tests::zone;
    use crate::rules::{self, HERO_SPEED};
    use crate::zone::cooked;

    /// The rules of a game in a zone without colliders, the hero at its middle facing +x, started
    /// in a host without a window or a GPU.
    pub(crate) fn hosted() -> (Host, HunnaWood) {
        let plan = zone([0.0, 0.0], Vec::new());
        let (world, game) = plan.play();
        let layout = game.zone().layout(&world);
        let mut rules = HunnaWood::new(
            (world, game),
            layout,
            plan.scenes(),
            Err("a test saves nothing".to_owned()),
            None,
        );
        let mut host = Host::new(&HostConfig::default());
        host.start(&mut rules).expect("the rules start");
        (host, rules)
    }

    /// Where the hero of the host's world stands.
    fn hero(host: &Host, rules: &HunnaWood) -> Vec2 {
        rules.game.hero(host.world()).position
    }

    #[test]
    fn the_rules_run_hundreds_of_steps_through_a_host_without_a_gpu() {
        let (mut host, mut rules) = hosted();
        let entity = rules::hero_in(host.world()).expect("a hero");
        let look = *host
            .world()
            .get::<Look>(entity)
            .expect("the player looks where it faces");
        assert!(look.ground_axes().0.abs_diff_eq(Vec2::X, 1e-5), "{look:?}");
        // Five seconds of game time, forward: the hero walks along where the player looks.
        host.input_mut().set(FORWARD, 1.0);
        let step = HostConfig::default().fixed_step;
        for _ in 0..300 {
            host.frame(&mut rules, step);
        }
        let walked = hero(&host, &rules);
        assert!(
            (walked.x - HERO_SPEED * 5.0).abs() < 0.01 && walked.y.abs() < 1e-4,
            "{walked}"
        );
        // Paused, the hero stays where it is, whatever is asked; one step walks one step.
        host.control_mut().pause();
        for _ in 0..60 {
            host.frame(&mut rules, step);
        }
        assert_eq!(hero(&host, &rules), walked);
        host.control_mut().step();
        host.frame(&mut rules, step);
        let stepped = hero(&host, &rules).x - walked.x;
        assert!((stepped - HERO_SPEED / 60.0).abs() < 1e-4, "{stepped}");
        // Where the player looks turns while the game is paused, at real time, and the world keeps
        // it, for a save.
        host.input_mut().set(FORWARD, 0.0);
        host.input_mut().turn(LOOK, TURN_SPEED);
        host.frame(&mut rules, step);
        let turned = *host.world().get::<Look>(entity).expect("a look");
        assert!((turned.yaw - look.yaw - TURN_SPEED / 60.0).abs() < 1e-4);
        assert_eq!(turned.yaw, host.control().input().value(LOOK));
        assert!(host.take_frame_request(), "it still turns");
        // Started again, paused, in the frame that asks for it, looking where the hero faces.
        host.input_mut().turn(LOOK, 0.0);
        host.input_mut().set(RESTART, 1.0);
        host.frame(&mut rules, step);
        assert_eq!(hero(&host, &rules), Vec2::ZERO);
        assert_eq!(host.world().get::<Look>(entity), Some(&look));
        assert_eq!(host.control().input().value(LOOK), look.yaw);
        assert!(!host.control().exit_requested());
        host.input_mut().set(QUIT, 1.0);
        host.frame(&mut rules, step);
        assert!(host.control().exit_requested());
    }

    /// The look that a tool or the world panel puts in the world is the player's from then on.
    #[test]
    fn a_look_set_in_the_world_is_the_players() {
        for paused in [false, true] {
            let (mut host, mut rules) = hosted();
            let entity = rules::hero_in(host.world()).expect("a hero");
            let id = host.world().persistent_id(entity).expect("one").clone();
            let step = HostConfig::default().fixed_step;
            host.frame(&mut rules, step);
            if paused {
                host.control_mut().pause();
            }
            let set = Command::SetProperty {
                entity: id,
                component: "hunnawood::Look".to_owned(),
                path: "yaw".parse().expect("a path"),
                value: Value::F32(2.5),
            };
            host.control_mut().send(set).expect("room");
            for _ in 0..3 {
                host.frame(&mut rules, step);
                let look = host.world().get::<Look>(entity).expect("a look");
                assert_eq!(look.yaw, 2.5, "paused: {paused}");
                let camera = host.control().input().value(LOOK);
                assert_eq!(camera, 2.5, "in the image of its frame: {paused}");
            }
        }
    }

    /// Saving, or loading where there is no save, leaves the player's look where it turned to,
    /// ahead of the last step.
    #[test]
    fn an_order_that_puts_no_other_run_in_place_leaves_the_players_look() {
        for order in [None, Some(SAVE), Some(LOAD)] {
            let (mut host, mut rules) = hosted();
            let start = host.control().input().value(LOOK);
            host.input_mut().turn(LOOK, TURN_SPEED);
            // A step, then a frame of a quarter of one, which runs none.
            let step = HostConfig::default().fixed_step;
            host.frame(&mut rules, step);
            if let Some(order) = order {
                host.input_mut().set(order, 1.0);
            }
            host.frame(&mut rules, step / 4);
            let turned = start + TURN_SPEED * (step + step / 4).as_secs_f32();
            let look = host.control().input().value(LOOK);
            assert!(
                (look - turned).abs() < 1e-5,
                "{order:?}: {look}, not {turned}"
            );
        }
    }

    /// Paused, the game runs a frame when one is asked: an arrow held asks for the next, until it
    /// is let go.
    #[test]
    fn paused_the_view_turns_while_an_arrow_is_held_then_the_game_rests() {
        let (mut host, mut rules) = hosted();
        host.control_mut().pause();
        host.input_mut().turn(LOOK, TURN_SPEED);
        let image = Duration::from_micros(4_167);
        for _ in 0..10 {
            host.frame(&mut rules, image);
            assert!(host.take_frame_request(), "the next is asked for");
        }
        host.input_mut().turn(LOOK, 0.0);
        host.frame(&mut rules, image);
        host.take_frame_request();
        host.frame(&mut rules, image);
        assert!(!host.take_frame_request(), "at rest");
    }

    /// Started again, the run looks where the hero faces, though no step ran since the player began
    /// to turn.
    #[test]
    fn a_run_started_again_as_the_player_turns_looks_where_the_hero_faces() {
        let (mut host, mut rules) = hosted();
        let start = host.control().input().value(LOOK);
        host.input_mut().turn(LOOK, TURN_SPEED);
        host.input_mut().set(RESTART, 1.0);
        host.frame(&mut rules, HostConfig::default().fixed_step / 4);
        assert_eq!(host.control().input().value(LOOK), start);
    }

    /// A run loaded, by F9 or by a tool, looks where its save says.
    #[test]
    fn a_run_loaded_looks_where_it_was_saved() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-looks-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let file = directory.join("save.toml");
        let (mut host, mut rules) = hosted();
        rules.save_file = Ok(HeldFile::hold(file.clone()).expect("held"));
        let step = HostConfig::default().fixed_step;
        host.input_mut().set(LOOK, 2.5);
        host.frame(&mut rules, step);
        rules.save(host.world(), &file).expect("saved");
        for by_a_tool in [false, true] {
            host.input_mut().set(LOOK, 0.5);
            host.frame(&mut rules, step);
            if by_a_tool {
                host.load(&mut rules, &file).expect("loaded");
            } else {
                host.input_mut().set(LOAD, 1.0);
                host.frame(&mut rules, Duration::ZERO);
            }
            let look = host.control().input().value(LOOK);
            assert_eq!(look, 2.5, "by a tool: {by_a_tool}");
            host.frame(&mut rules, step);
            assert_eq!(rules.look_in(host.world()).yaw, 2.5, "the next step's");
        }
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    /// R, F5 and F9 pressed for one image act in this order, as they did one after the other: the
    /// run started again is the one saved, then loaded.
    #[test]
    fn a_run_started_again_and_saved_at_once_is_saved_as_it_starts() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-again-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let (mut host, mut rules) = hosted();
        let file = directory.join("save.toml");
        rules.save_file = Ok(HeldFile::hold(file).expect("held"));
        host.input_mut().set(FORWARD, 1.0);
        host.frame(&mut rules, Duration::from_millis(100));
        assert_ne!(hero(&host, &rules), Vec2::ZERO);
        for action in [LOAD, SAVE, RESTART] {
            host.input_mut().set(action, 1.0);
        }
        host.frame(&mut rules, Duration::ZERO);
        assert_eq!(hero(&host, &rules), Vec2::ZERO);
        assert!(host.control().refused().is_empty());
        assert_eq!(saved_hero(&rules), Vec2::ZERO, "F5 wrote it");
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    /// Where the hero stands in the run that the save of `rules` holds.
    fn saved_hero(rules: &HunnaWood) -> Vec2 {
        let file = rules.save_file.as_ref().expect("a save's file").path();
        let mut scenes = zone([0.0, 0.0], Vec::new()).scenes();
        let Resume::Run(run) = resume_from(file, &mut scenes) else {
            panic!("no run in {}", file.display());
        };
        run.1.hero(&run.0).position
    }

    /// Whatever stops the game saves the run, as the player left it.
    #[test]
    fn a_game_stopped_saves_the_run_where_the_hero_stands() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-stopped-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let (mut host, mut rules) = hosted();
        rules.save_file = Ok(HeldFile::hold(directory.join("save.toml")).expect("held"));
        host.input_mut().set(FORWARD, 1.0);
        host.frame(&mut rules, Duration::from_millis(100));
        let stood = hero(&host, &rules);
        assert_ne!(stood, Vec2::ZERO);
        host.stop(&mut rules);
        assert_eq!(saved_hero(&rules), stood);
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    /// A run loaded in a game that starts at night starts again at night.
    #[test]
    fn a_run_loaded_starts_again_at_the_time_of_day_of_the_game() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-night-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let file = directory.join("save.toml");
        let (mut host, mut rules) = hosted();
        rules.save(host.world(), &file).expect("saved by day");
        rules.game.set_starts_at_night(true);
        host.load(&mut rules, &file).expect("loaded");
        assert!(!rules.game.night(host.world()), "the save's");
        host.input_mut().set(RESTART, 1.0);
        host.frame(&mut rules, Duration::ZERO);
        assert!(rules.game.night(host.world()));
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    /// A save that can be neither read nor set aside is written over by nothing, once what held it
    /// lets it go: neither by the game that starts, nor by one that tried to load it.
    #[test]
    fn a_save_that_must_be_kept_is_never_written_over() {
        let directory = std::env::temp_dir().join(format!("hunnawood-kept-{}", std::process::id()));
        let file = directory.join("save.toml");
        std::fs::create_dir_all(&file).expect("a directory in its place");
        let held = || HeldFile::hold(file.clone()).map_err(|error| error.to_string());
        let mut scenes = zone([0.0, 0.0], Vec::new()).scenes();
        let (run, save_file) = resume_held(held(), false, &mut scenes);
        assert!(run.is_none() && save_file.is_err(), "at the start");

        let (mut host, mut rules) = hosted();
        rules.save_file = held();
        assert!(rules.save_file.is_ok());
        host.input_mut().set(LOAD, 1.0);
        host.frame(&mut rules, Duration::ZERO);
        std::fs::remove_dir(&file).expect("let go");
        host.stop(&mut rules);
        assert!(!file.exists(), "nothing is saved in its place");
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    /// One script of the player's hands, played at 40 images a second and at 240, then at uneven
    /// ones: the same world, to the last bit, though the look turns at real time and the inputs
    /// fall anywhere in the steps and the images.
    #[test]
    fn one_script_gives_the_same_world_at_40_and_at_240_images_a_second() {
        enum Do {
            Set(Action, f32),
            Turn(f32),
        }
        let script = [
            (103, Do::Set(FORWARD, 1.0)),
            (411, Do::Turn(TURN_SPEED)),
            (1_237, Do::Turn(0.0)),
            (1_502, Do::Set(RIGHT, -1.0)),
            (1_777, Do::Set(REST, 1.0)),
            (1_790, Do::Set(REST, 0.0)),
            (2_009, Do::Turn(-TURN_SPEED)),
            (2_503, Do::Set(FORWARD, 0.0)),
            (3_111, Do::Turn(0.0)),
            (3_456, Do::Set(FORWARD, -1.0)),
            (4_321, Do::Set(RIGHT, 0.0)),
        ];
        let run = |speed: f64, frames: &[Duration]| {
            let (mut host, mut rules) = hosted();
            host.control_mut().set_speed(speed);
            let mut start = Duration::ZERO;
            let mut lengths = frames.iter().cycle();
            let end = Duration::from_millis(5_005);
            while start < end {
                let length = (*lengths.next().expect("a length")).min(end - start);
                for (at, what) in &script {
                    let at = Duration::from_millis(*at);
                    if !(start..start + length).contains(&at) {
                        continue;
                    }
                    match *what {
                        Do::Set(action, value) => {
                            host.input_mut().set_after(action, value, at - start);
                        }
                        Do::Turn(rate) => host.input_mut().turn_after(LOOK, rate, at - start),
                    }
                }
                host.frame(&mut rules, length);
                start += length;
            }
            let steps = host.control().time().game().steps();
            let layout = rules.game.zone().layout(host.world());
            (
                steps,
                saves::save(host.world(), &layout).expect("saved"),
                hero(&host, &rules),
            )
        };
        let second = Duration::from_secs(1);
        let millis = Duration::from_millis;
        for (speed, steps) in [(1.0, 300), (0.5, 150)] {
            let slow = run(speed, &[second / 40]);
            assert_eq!(slow.0, steps);
            assert!(slow.2.length() > 1.0, "the hero walked: {}", slow.2);
            assert_eq!(run(speed, &[second / 240]), slow);
            let uneven = [millis(3), millis(41), millis(17), millis(8)];
            assert_eq!(run(speed, &uneven), slow);
        }
    }

    #[test]
    fn what_is_not_a_file_at_the_save_s_place_is_neither_read_nor_moved() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-not-a-file-{}", std::process::id()));
        let file = directory.join("save.toml");
        std::fs::create_dir_all(file.join("inside")).expect("a directory in its place");
        let mut scenes = zone([0.0, 0.0], Vec::new()).scenes();
        assert!(matches!(resume_from(&file, &mut scenes), Resume::Keep));
        assert!(file.join("inside").is_dir(), "left where it was");
        assert_eq!(std::fs::read_dir(&directory).expect("listed").count(), 1);
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    #[test]
    fn a_save_not_resumed_is_set_aside_under_a_name_that_says_why() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-set-aside-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let file = directory.join("save.toml");
        let plan = zone([0.0, 0.0], Vec::new());
        let mut scenes = plan.scenes();
        let (world, game) = saves::start(&mut scenes).expect("playable");
        let text = saves::save(&world, &game.zone().layout(&world)).expect("saved");
        let later = text.replacen(
            &format!("version = \"{}\"", saves::THIS_VERSION),
            "version = \"99.0.0\"",
            1,
        );
        for (written, name) in [
            (later.as_str(), "save.toml.later-version"),
            ("not = [ a save", "save.toml.unreadable"),
            ("", "save.toml.unreadable.2"),
            (later.as_str(), "save.toml.later-version.2"),
        ] {
            std::fs::write(&file, written).expect("written");
            assert!(matches!(resume_from(&file, &mut scenes), Resume::Nothing));
            assert!(!file.exists());
            let aside = std::fs::read_to_string(directory.join(name)).expect("set aside");
            assert_eq!(aside, written, "{name}");
        }
        // The save itself is resumed.
        std::fs::write(&file, &text).expect("written");
        assert!(matches!(resume_from(&file, &mut scenes), Resume::Run(_)));
        std::fs::remove_dir_all(&directory).expect("removed");
    }

    #[test]
    #[ignore = "needs the cooked zone (scripts/check.sh runs it)"]
    fn a_save_of_an_earlier_version_of_the_engine_is_set_aside_and_a_new_run_starts() {
        let directory =
            std::env::temp_dir().join(format!("hunnawood-0.3-save-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("a directory");
        let file = directory.join("save.toml");
        std::fs::write(&file, include_str!("../fixtures/save-0.3.toml")).expect("written");
        let mut scenes = cooked::zone().1;
        assert!(matches!(resume_from(&file, &mut scenes), Resume::Nothing));
        assert!(!file.exists(), "set aside");
        let aside = directory.join("save.toml.earlier-version");
        assert_eq!(
            std::fs::read_to_string(&aside).expect("set aside"),
            include_str!("../fixtures/save-0.3.toml")
        );
        std::fs::remove_dir_all(&directory).expect("removed");
    }
}
