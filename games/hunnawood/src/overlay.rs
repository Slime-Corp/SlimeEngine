//! The engine's dev overlay (`slime-devui`) over the game: what each frame costs, the settings of
//! the hero's view and the game's time, shown and hidden with F1, and the world's entities, whose
//! components F2's panel edits. Tooling for whoever works on the game, not part of it: the build for
//! shipping leaves it out, with the `development` feature
//! (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`).

use slime_app::uwui;
use slime_devui::{Corner, Overlay, PanelId, PanelSpec, ValueEditor, WorldPanel, render_figures};
use slime_gfx::{GfxError, Gpu, RenderTarget};
use slime_render::{RenderStats, ViewSettings};
use slime_world::{Command, World};
use uwui::action::{ActionKind, FieldValue};
use uwui::host::TargetId;
use uwui::style::FlexDirection;
use uwui::tree::{Element, ElementId, Ui};

/// The slowest and the fastest that the statistics' slider sets game time to.
const SPEEDS: std::ops::RangeInclusive<f64> = 0.1..=4.0;

/// The overlay and what it shows.
pub struct DevOverlay {
    overlay: Overlay,
    /// The panel of the frame's statistics, the view's settings and the game's time, on F1.
    statistics: PanelId,
    /// The world panel, on F2.
    world: PanelId,
    panel: WorldPanel,
    view: ValueEditor,
    /// The frame's duration, in milliseconds, averaged over the last frames.
    frame_ms: f32,
    /// The elements of the statistics' panel that the game reads, as last built, and the revision
    /// of that build.
    built: Option<Built>,
    revision: u64,
}

/// The elements of the statistics' panel that the game reads.
#[derive(Clone, Copy)]
struct Built {
    speed: ElementId,
    lose: ElementId,
    lose_surface: ElementId,
}

/// The speed of the game's time, as the overlay shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSpeed {
    /// Whether it is paused.
    pub paused: bool,
    /// Its speed.
    pub speed: f64,
}

/// What the overlay asks of the game, as the user did in it.
#[derive(Default)]
pub struct Asked {
    /// Whether its button asks to lose the GPU device, which the game then does once the frame is
    /// drawn, to check by hand that it goes on with a new one.
    pub lose_device: bool,
    /// Whether its button asks to give the window's surface up, which the game then does once the
    /// frame is drawn, to check by hand that the run makes it again
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    pub lose_surface: bool,
    /// The world panel's changes, which the game sends to its host, to apply before the frame's
    /// image.
    pub commands: Vec<Command>,
    /// The speed of game time that its slider set, when it changed it.
    pub speed: Option<f64>,
}

impl Default for DevOverlay {
    fn default() -> Self {
        Self::new()
    }
}

impl DevOverlay {
    /// The overlay, its panels hidden.
    pub fn new() -> Self {
        let mut overlay = Overlay::new();
        let statistics = overlay.add_panel(PanelSpec {
            title: "Hunna Wood",
            chord: "F1",
            command: "statistics",
            corner: Corner::TopStart,
            size: [400.0, 720.0],
        });
        let world = overlay.add_panel(PanelSpec {
            title: "World",
            chord: "F2",
            command: "world",
            corner: Corner::TopEnd,
            size: [380.0, 640.0],
        });
        Self {
            overlay,
            statistics,
            world,
            panel: WorldPanel::default(),
            view: ValueEditor::default(),
            frame_ms: 0.0,
            built: None,
            revision: 0,
        }
    }

    /// The overlay's interface, which the game gives its host: the window's events reach it first.
    pub fn ui_mut(&mut self) -> &mut Ui {
        self.overlay.ui_mut()
    }

    /// Whether one of the overlay's fields takes the keys, which F3 and F4 leave to it.
    pub fn typing(&self) -> bool {
        let ui = self.overlay.ui();
        ui.focus().and_then(|focus| ui.field_text(focus)).is_some()
    }

    /// Drops the overlay's GPU objects, once the GPU device is lost, and keeps its panels
    /// ([`Overlay::release`]).
    pub fn release(&mut self) {
        self.overlay.release();
    }

    /// Counts a frame of `seconds`.
    pub fn frame(&mut self, seconds: f32) {
        self.frame_ms = self.frame_ms * 0.9 + seconds * 1000.0 * 0.1;
    }

    /// Shows in the world panel why the world refused one of its changes.
    pub fn refused(&mut self, error: &dyn std::fmt::Display) {
        self.panel.refused(error);
    }

    /// Reads what the user did since the last frame, which may change the `settings` of the hero's
    /// view, and returns what it asks of the game.
    pub fn act(&mut self, settings: &mut ViewSettings) -> Asked {
        let mut asked = Asked::default();
        let mut actions = self.overlay.take_actions();
        asked.commands = self.panel.act(&mut actions);
        self.view.apply(&actions, settings);
        for action in &actions {
            let Some(built) = self.built else {
                break;
            };
            match (&action.kind, action.element) {
                (
                    ActionKind::Changed(FieldValue::Number(speed))
                    | ActionKind::Committed(FieldValue::Number(speed)),
                    Some(element),
                ) if element == built.speed => asked.speed = Some(*speed),
                (ActionKind::Press, Some(element)) if element == built.lose => {
                    asked.lose_device = true;
                }
                (ActionKind::Press, Some(element)) if element == built.lose_surface => {
                    asked.lose_surface = true;
                }
                _ => {}
            }
        }
        asked
    }

    /// Builds the overlay over the window, at the size that the game's host gave its interface,
    /// with `stats`, the last frame's, the name of the GPU's `adapter`, the game's `time`, the
    /// settings of the hero's view and the size it is drawn at, and the entities of `world`.
    /// [`DevOverlay::render`] draws it.
    pub fn build(
        &mut self,
        stats: &RenderStats,
        adapter: &str,
        time: GameSpeed,
        (settings, render_size): (&ViewSettings, Option<(u32, u32)>),
        world: &World,
    ) {
        if let Some(slot) = self.overlay.slot(self.world) {
            self.panel.build(self.overlay.ui_mut(), slot, world);
        }
        let Some(slot) = self.overlay.slot(self.statistics) else {
            self.built = None;
            return;
        };
        let [width, height] = self
            .overlay
            .ui()
            .target_size(TargetId::MAIN)
            .map_or([0; 2], |size| size.pixels());
        let speed = time.speed;
        let mut lines = vec![
            adapter.to_owned(),
            // The window's image, which the device may draw smaller than the window.
            format!("{width} × {height} pixels"),
            format!("frame: {:.2} ms", self.frame_ms),
        ];
        lines.extend(render_figures(stats));
        if let Some((width, height)) = render_size {
            lines.push(format!("the view, drawn at {width} × {height} pixels"));
        }
        let shown = if time.paused { "paused" } else { "running" };
        let speed_label = format!("game time × {speed:.2}, {shown}");
        self.revision += 1;
        let mut built = None;
        let mut view = None;
        self.overlay
            .ui_mut()
            .build(slot, self.revision, |children| {
                for (index, line) in lines.iter().enumerate() {
                    children.add(index, Element::label(line.as_str()), |_| {});
                }
                let column = Element::container().style(|s| s.direction(FlexDirection::Column));
                view = Some(children.add_slot("view", column));
                children.add("speed label", Element::label(speed_label.as_str()), |_| {});
                let slider = Element::slider(speed, *SPEEDS.start(), *SPEEDS.end(), 0.0)
                    .logarithmic()
                    .named("game time");
                let speed = children.add("speed", slider, |_| {});
                let hint = "F3 pauses and runs game time, F4 runs one step of it while paused";
                children.add("hint", Element::label(hint), |_| {});
                let lose = Element::button("Lose the GPU device");
                let lose = children.add("lose", lose, |_| {});
                let lose_surface = Element::button("Lose the window's surface");
                let lose_surface = children.add("lose surface", lose_surface, |_| {});
                children.add("hides", Element::label("F1 hides this"), |_| {});
                built = Some(Built {
                    speed,
                    lose,
                    lose_surface,
                });
            });
        self.built = built.or(self.built);
        if let Some(view) = view {
            self.view
                .build(self.overlay.ui_mut(), view, "view", settings);
        }
    }

    /// Draws over `target`, after the view, what [`DevOverlay::build`] made.
    ///
    /// # Errors
    ///
    /// As [`Overlay::draw`].
    pub fn render(&mut self, gpu: &Gpu, target: &RenderTarget) -> Result<(), GfxError> {
        self.overlay.draw(gpu, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::tests::every_component;

    #[test]
    fn the_world_panel_is_built_for_every_component_of_the_game() {
        let (world, _) = every_component();
        let entities: Vec<_> = world.entities().collect();
        for name in [
            "hunnawood::Collider",
            "hunnawood::Marker",
            "hunnawood::TimeOfDay",
            "hunnawood::Flickers",
            "hunnawood::Key",
            "hunnawood::Door",
            "hunnawood::Clock",
            "hunnawood::Look",
        ] {
            assert!(
                entities
                    .iter()
                    .any(|&entity| world.component_names(entity).contains(&name)),
                "an entity holds a {name}"
            );
        }
        let mut overlay = DevOverlay::new();
        overlay.overlay.toggle(overlay.statistics);
        overlay.overlay.toggle(overlay.world);
        let mut settings = ViewSettings::default();
        let time = GameSpeed {
            paused: false,
            speed: 1.0,
        };
        // The window that its host gives.
        let window = uwui::host::TargetSize::new([1280, 720], 1.0).expect("a size");
        overlay
            .ui_mut()
            .set_target_size(uwui::host::TargetId::MAIN, window);
        for entity in entities {
            overlay.panel.select(entity);
            for _ in 0..2 {
                let asked = overlay.act(&mut settings);
                overlay.build(
                    &RenderStats::default(),
                    "adapter",
                    time,
                    (&settings, None),
                    &world,
                );
                overlay.ui_mut().frame(uwui::host::TargetId::MAIN);
                assert_eq!(asked.commands, [], "nothing is touched");
                assert_eq!(asked.speed, None);
                assert!(!asked.lose_device);
                assert!(!asked.lose_surface);
            }
        }
        assert_eq!(settings, ViewSettings::default());
    }
}
