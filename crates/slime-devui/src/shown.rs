//! The panels that every game that shows a world has while it is made ([`WithPanels`]): what each
//! frame costs, the settings of its views, the speed of its time, and its entities.

use std::fmt;

use slime_app::{AppError, Context};
use slime_assets::{AssetId, CookedAssets};
use slime_gfx::RenderTarget;
use slime_platform::{ButtonState, Event, KeyCode, KeyEvent};
use slime_presentation::{Picture, Seen, Show, Stage};
use slime_render::{RenderStats, ViewSettings};
use slime_world::{Command, Entity, World};
use slime_world_render::Frame;
use uwui::action::{Action, ActionKind, FieldValue};
use uwui::host::TargetId;
use uwui::style::FlexDirection;
use uwui::tree::{Element, ElementId, Ui};

use crate::{Corner, Overlay, PanelId, PanelSpec, ValueEditor, WorldPanel, render_figures};

/// The slowest and the fastest that the statistics' slider sets game time to.
const SPEEDS: std::ops::RangeInclusive<f64> = 0.1..=4.0;

/// What a game shows of its world, `S`, with the engine's development panels over it: a [`Show`]
/// that a program gives [`WorldPresentation`](slime_presentation::WorldPresentation) in the place of
/// its own, which knows nothing of the panels.
///
/// - F1 shows and hides the statistics: what the last frame cost, each view's figures, size and
///   settings, which it changes, the speed of game time, and buttons that lose the GPU device and the
///   window's surface on purpose.
/// - F2 shows and hides the world's entities, whose components it edits ([`WorldPanel`]).
/// - F3 pauses game time and lets it run again; F4, while it is paused, runs one step of it. Neither
///   does while a field of the panels takes the keys. The game receives both keys all the same.
/// - F6 gives the keys to the panels, one after the other, then back to the game.
///
/// It is tooling: a game takes it behind its feature `development`, and its build for shipping gives
/// its own [`Show`] alone.
pub struct WithPanels<S> {
    show: S,
    panels: Panels,
    /// What the statistics' buttons asked to lose, which the frame being drawn does.
    lose: Losses,
}

/// What a frame loses on purpose once it is drawn, to check by hand that the run goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Losses {
    /// The GPU device, as when a driver is reset.
    device: bool,
    /// The window's surface.
    surface: bool,
}

impl<S: Show> WithPanels<S> {
    /// `show`, with the panels over it, closed.
    ///
    /// # Panics
    ///
    /// If `show` gives an interface of its own ([`Show::ui`]): a program has one interface, and the
    /// panels are not built in a game's yet.
    pub fn new(mut show: S) -> Self {
        assert!(
            show.ui().is_none(),
            "a game that has an interface cannot take the development panels, which are one too"
        );
        Self {
            show,
            panels: Panels::new(),
            lose: Losses::default(),
        }
    }
}

impl<S: Show> Show for WithPanels<S> {
    fn picture(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
    ) -> Result<Picture, AppError> {
        self.show.picture(ctx, world, stage)
    }

    fn first(&self, world: &World) -> Vec<AssetId> {
        self.show.first(world)
    }

    fn opened(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
        restored: bool,
    ) -> Result<(), AppError> {
        self.show.opened(ctx, world, stage, restored)
    }

    fn assets_read(&mut self, assets: &CookedAssets) {
        self.show.assets_read(assets);
    }

    fn on_event(&mut self, ctx: &mut Context, stage: &mut Stage, event: &Event) -> bool {
        if let Event::Key(KeyEvent {
            physical,
            state: ButtonState::Pressed,
            repeat: false,
            ..
        }) = event
            && !self.panels.typing()
        {
            match physical {
                KeyCode::F3 if ctx.paused() => ctx.resume(),
                KeyCode::F3 => ctx.pause(),
                KeyCode::F4 => ctx.step(),
                _ => {}
            }
        }
        self.show.on_event(ctx, stage, event)
    }

    fn update(&mut self, ctx: &mut Context, world: &World, stage: &mut Stage) {
        let asked = self.panels.act();
        for (view, editor) in &mut self.panels.settings {
            editor.apply(&asked.actions, stage.settings_mut(view));
        }
        self.lose.device |= asked.lose.device;
        self.lose.surface |= asked.lose.surface;
        if let Some(speed) = asked.speed {
            ctx.set_speed(speed);
        }
        for command in asked.commands {
            if let Err(full) = ctx.send(command) {
                self.panels.world.refused(&full);
            }
        }
        self.show.update(ctx, world, stage);
    }

    fn built(
        &mut self,
        ctx: &mut Context,
        world: &World,
        stage: &mut Stage,
        frame: &mut Frame,
        views: &mut [Seen],
    ) -> Result<(), AppError> {
        self.show.built(ctx, world, stage, frame, views)?;
        self.panels
            .count_frame(ctx.time().real().delta().as_secs_f32());
        for refused in ctx.refused() {
            self.panels.world.refused(&refused.error);
        }
        let Some(drawing) = stage.drawing() else {
            return Ok(());
        };
        let views: Vec<ViewFigures> = views
            .iter()
            .map(|view| ViewFigures {
                name: view.name,
                stats: stage.stats(view.name),
                size: stage.render_size(view.name),
                settings: stage.settings(view.name),
            })
            .collect();
        let time = GameSpeed {
            paused: ctx.paused(),
            speed: ctx.speed(),
        };
        self.panels
            .build(drawing.gpu().adapter_name(), time, &views, world);
        Ok(())
    }

    /// The panels lie over what the game draws.
    fn draw_over(
        &mut self,
        ctx: &mut Context,
        stage: &mut Stage,
        target: &RenderTarget,
    ) -> Result<(), AppError> {
        self.show.draw_over(ctx, stage, target)?;
        let Some(drawing) = stage.drawing() else {
            return Ok(());
        };
        self.panels.overlay.draw(drawing.gpu(), target)?;
        let lose = std::mem::take(&mut self.lose);
        if lose.device {
            // Once the frame is drawn, as a driver's reset would come.
            tracing::warn!("the GPU device is lost on purpose");
            drawing.gpu().lose();
        }
        if lose.surface {
            // At the frame's end: the run holds its frames, then makes the surface again.
            tracing::warn!("the window's surface is given up on purpose");
            ctx.lose_surface();
        }
        Ok(())
    }

    fn picked(&mut self, entity: Option<Entity>) {
        self.show.picked(entity);
    }

    fn ui(&mut self) -> Option<&mut Ui> {
        Some(self.panels.overlay.ui_mut())
    }

    fn moves_while_paused(&self) -> bool {
        self.show.moves_while_paused()
    }

    fn lost(&mut self) {
        self.panels.overlay.release();
        self.show.lost();
    }

    fn stop(&mut self, ctx: &mut Context, stage: &Stage) {
        self.show.stop(ctx, stage);
    }
}

impl<S: fmt::Debug> fmt::Debug for WithPanels<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WithPanels")
            .field("show", &self.show)
            .finish_non_exhaustive()
    }
}

/// The two panels and what they show, apart from the run.
struct Panels {
    overlay: Overlay,
    /// The panel of the frame's statistics, the views' settings and the game's time, on F1.
    statistics: PanelId,
    /// The world panel, on F2.
    entities: PanelId,
    world: WorldPanel,
    /// The editor of each view's settings, by the view's name.
    settings: Vec<(&'static str, ValueEditor)>,
    /// The frame's duration, in milliseconds, averaged over the last frames.
    frame_ms: f32,
    /// The elements of the statistics that act, as last built, and the revision of that build.
    built: Option<Built>,
    revision: u64,
}

/// The elements of the statistics that act.
#[derive(Clone, Copy)]
struct Built {
    speed: ElementId,
    lose_device: ElementId,
    lose_surface: ElementId,
}

/// The speed of the game's time, as the statistics show it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GameSpeed {
    paused: bool,
    speed: f64,
}

/// What the statistics show of a view.
struct ViewFigures {
    name: &'static str,
    stats: RenderStats,
    /// The size that it is drawn at, in pixels, once it was drawn.
    size: Option<(u32, u32)>,
    settings: ViewSettings,
}

/// What the panels ask of the run, as the user did in them.
#[derive(Default)]
struct Asked {
    lose: Losses,
    /// The world panel's changes, to apply before the frame's image.
    commands: Vec<Command>,
    /// The speed of game time that the slider set, when it changed it.
    speed: Option<f64>,
    /// The interface's actions that are not the world panel's, among them those of the editors of
    /// the views' settings.
    actions: Vec<Action>,
}

impl Panels {
    fn new() -> Self {
        let mut overlay = Overlay::new();
        let statistics = overlay.add_panel(PanelSpec {
            title: "Statistics",
            chord: "F1",
            command: "statistics",
            corner: Corner::TopStart,
            size: [400.0, 720.0],
        });
        let entities = overlay.add_panel(PanelSpec {
            title: "World",
            chord: "F2",
            command: "world",
            corner: Corner::TopEnd,
            size: [380.0, 640.0],
        });
        Self {
            overlay,
            statistics,
            entities,
            world: WorldPanel::default(),
            settings: Vec::new(),
            frame_ms: 0.0,
            built: None,
            revision: 0,
        }
    }

    /// Whether one of the panels' fields takes the keys.
    fn typing(&self) -> bool {
        let ui = self.overlay.ui();
        ui.focus().and_then(|focus| ui.field_text(focus)).is_some()
    }

    fn count_frame(&mut self, seconds: f32) {
        self.frame_ms = self.frame_ms * 0.9 + seconds * 1000.0 * 0.1;
    }

    /// Reads what the user did since the last frame, and returns what is asked of the run and of the
    /// views.
    fn act(&mut self) -> Asked {
        let mut actions = self.overlay.take_actions();
        let mut asked = Asked {
            commands: self.world.act(&mut actions),
            ..Asked::default()
        };
        let Some(built) = self.built else {
            asked.actions = actions;
            return asked;
        };
        for action in &actions {
            let Some(element) = action.element else {
                continue;
            };
            match &action.kind {
                ActionKind::Changed(FieldValue::Number(speed))
                | ActionKind::Committed(FieldValue::Number(speed))
                    if element == built.speed =>
                {
                    asked.speed = Some(*speed);
                }
                ActionKind::Press if element == built.lose_device => asked.lose.device = true,
                ActionKind::Press if element == built.lose_surface => asked.lose.surface = true,
                _ => {}
            }
        }
        asked.actions = actions;
        asked
    }

    /// Builds the panels that are open, with the name of the GPU's `adapter`, the game's `time`, the
    /// figures of `views`, those that the frame draws, and the entities of `world`.
    fn build(&mut self, adapter: &str, time: GameSpeed, views: &[ViewFigures], world: &World) {
        if let Some(slot) = self.overlay.slot(self.entities) {
            self.world.build(self.overlay.ui_mut(), slot, world);
        }
        let Some(slot) = self.overlay.slot(self.statistics) else {
            self.built = None;
            return;
        };
        self.build_statistics(slot, adapter, time, views);
    }

    fn build_statistics(
        &mut self,
        slot: ElementId,
        adapter: &str,
        time: GameSpeed,
        views: &[ViewFigures],
    ) {
        let [width, height] = self
            .overlay
            .ui()
            .target_size(TargetId::MAIN)
            .map_or([0; 2], |size| size.pixels());
        // The window's image, which the device may draw smaller than the window.
        let window = [
            adapter.to_owned(),
            format!("{width} × {height} pixels"),
            format!("frame: {:.2} ms", self.frame_ms),
        ];
        let shown = if time.paused { "paused" } else { "running" };
        let speed = format!("game time × {:.2}, {shown}", time.speed);
        self.revision += 1;
        let mut built = None;
        let mut slots = Vec::with_capacity(views.len());
        self.overlay
            .ui_mut()
            .build(slot, self.revision, |children| {
                for (index, line) in window.iter().enumerate() {
                    children.add(index, Element::label(line.as_str()), |_| {});
                }
                for view in views {
                    for (index, line) in view.lines().iter().enumerate() {
                        let key = format!("{} {index}", view.name);
                        children.add(key, Element::label(line.as_str()), |_| {});
                    }
                    let column = Element::container().style(|s| s.direction(FlexDirection::Column));
                    slots.push(children.add_slot(view.name, column));
                }
                children.add("speed label", Element::label(speed.as_str()), |_| {});
                let slider = Element::slider(time.speed, *SPEEDS.start(), *SPEEDS.end(), 0.0)
                    .logarithmic()
                    .named("game time");
                let speed = children.add("speed", slider, |_| {});
                let hint = "F3 pauses and runs game time, F4 runs one step of it while paused";
                children.add("hint", Element::label(hint), |_| {});
                let lose = Element::button("Lose the GPU device");
                let lose_device = children.add("lose", lose, |_| {});
                let lose = Element::button("Lose the window's surface");
                let lose_surface = children.add("lose surface", lose, |_| {});
                children.add("hides", Element::label("F1 hides this"), |_| {});
                built = Some(Built {
                    speed,
                    lose_device,
                    lose_surface,
                });
            });
        self.built = built.or(self.built);
        for (view, slot) in views.iter().zip(slots) {
            let at = self
                .settings
                .iter()
                .position(|(name, _)| *name == view.name)
                .unwrap_or_else(|| {
                    self.settings.push((view.name, ValueEditor::default()));
                    self.settings.len() - 1
                });
            self.settings[at]
                .1
                .build(self.overlay.ui_mut(), slot, view.name, &view.settings);
        }
    }
}

impl ViewFigures {
    /// What the last frame of the view cost, and its size.
    fn lines(&self) -> Vec<String> {
        let mut lines = vec![match self.size {
            Some((width, height)) => {
                format!("the view {}, drawn at {width} × {height} pixels", self.name)
            }
            None => format!("the view {}, not drawn yet", self.name),
        }];
        lines.extend(render_figures(&self.stats));
        lines
    }
}

#[cfg(test)]
mod tests {
    use uwui::action::Origin;
    use uwui::host::TargetSize;
    use uwui::tree::Role;

    use super::*;
    use crate::reflected::tests::world;

    const TIME: GameSpeed = GameSpeed {
        paused: false,
        speed: 1.0,
    };

    /// The panels open over a window of 1280 × 720 pixels.
    fn open() -> Panels {
        let mut panels = Panels::new();
        let window = TargetSize::new([1280, 720], 1.0).expect("a size");
        panels
            .overlay
            .ui_mut()
            .set_target_size(TargetId::MAIN, window);
        panels.overlay.open(panels.statistics);
        panels.overlay.open(panels.entities);
        panels
    }

    fn figures(name: &'static str, settings: ViewSettings) -> ViewFigures {
        ViewFigures {
            name,
            stats: RenderStats::default(),
            size: Some((640, 360)),
            settings,
        }
    }

    /// The elements of `role` named `name`, in the order of the panels.
    fn elements(panels: &Panels, role: Role, name: &str) -> Vec<ElementId> {
        let meaning = panels.overlay.ui().meaning();
        let named = meaning
            .iter()
            .filter(|element| element.role == role && element.name == name);
        named.map(|element| element.id).collect()
    }

    /// The one element of `role` named `name`.
    fn element(panels: &Panels, role: Role, name: &str) -> ElementId {
        let found = elements(panels, role, name);
        assert_eq!(found.len(), 1, "one {role:?} named {name:?}");
        found[0]
    }

    fn act(panels: &mut Panels, element: ElementId, kind: ActionKind) {
        panels.overlay.ui_mut().act(Action {
            element: Some(element),
            kind,
            origin: Origin::Agent(1),
        });
    }

    #[test]
    fn untouched_the_panels_ask_nothing() {
        let (world, entities) = world();
        let mut panels = open();
        let settings = ViewSettings::default();
        for entity in entities {
            panels.world.select(entity);
            for _ in 0..2 {
                let asked = panels.act();
                panels.build("adapter", TIME, &[figures("main", settings)], &world);
                panels.overlay.ui_mut().frame(TargetId::MAIN);
                assert_eq!(asked.commands, []);
                assert_eq!(asked.speed, None);
                assert_eq!(asked.lose, Losses::default());
                assert_eq!(asked.actions, []);
            }
        }
    }

    #[test]
    fn the_buttons_and_the_slider_ask_the_run() {
        let world = World::new();
        let mut panels = open();
        let settings = ViewSettings::default();
        panels.build("adapter", TIME, &[figures("main", settings)], &world);
        panels.overlay.ui_mut().frame(TargetId::MAIN);
        let slider = element(&panels, Role::Slider, "game time");
        let device = element(&panels, Role::Button, "Lose the GPU device");
        let surface = element(&panels, Role::Button, "Lose the window's surface");

        act(
            &mut panels,
            slider,
            ActionKind::Changed(FieldValue::Number(2.0)),
        );
        let asked = panels.act();
        assert_eq!((asked.speed, asked.lose), (Some(2.0), Losses::default()));
        act(&mut panels, device, ActionKind::Press);
        let asked = panels.act();
        assert!(asked.lose.device && !asked.lose.surface);
        act(&mut panels, surface, ActionKind::Press);
        let asked = panels.act();
        assert!(!asked.lose.device && asked.lose.surface);
    }

    #[test]
    fn each_view_has_settings_of_its_own() {
        let world = World::new();
        let mut panels = open();
        let mut settings = [ViewSettings::default(); 2];
        let views = [figures("yard", settings[0]), figures("map", settings[1])];
        panels.build("adapter", TIME, &views, &world);
        panels.overlay.ui_mut().frame(TargetId::MAIN);
        let shadows = elements(&panels, Role::CheckBox, "shadows");
        let [_, map] = shadows[..] else {
            panic!("{} boxes of shadows", shadows.len());
        };
        act(
            &mut panels,
            map,
            ActionKind::Committed(FieldValue::Checked(false)),
        );
        let asked = panels.act();
        for ((_, editor), settings) in panels.settings.iter_mut().zip(&mut settings) {
            editor.apply(&asked.actions, settings);
        }
        assert!(settings[0].shadows && !settings[1].shadows);
    }
}
