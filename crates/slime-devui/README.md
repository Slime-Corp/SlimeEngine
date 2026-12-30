# slime-devui

The dev overlay: panels on the engine's interface, `uwui`, drawn over a program's view, to show
statistics and tooling over a running game
([ADR-0152](../../docs/adr/0152-the-dev-overlay-on-the-engines-interface.md)).

## Status

Tooling only, built on the engine's interface in the editor's look (`slime-look`). Its panels
float over the window, as roots of the program's one interface: the run gives that interface the
window's events first, so that a press on a panel, or a key that one of its fields takes, does not
reach the game; agents read and use it through the development channel, and screen readers in a
program that builds their adapter. A focus that a press gave takes no keys, and Tab reaches the game
until F6 gives a panel the focus
([ADR-0153](../../docs/adr/0153-tab-and-f6-in-a-games-interface.md)).

Its world panel, `WorldPanel`, lists a world's entities, shows the persistent identity of the one
selected and, for a placement, its prefab (`docs/adr/0090-stage-5b-scenes-and-prefabs.md`), and
edits its components through reflection, for whoever works on a game, as
`docs/adr/0081-stage-5a-the-world.md` decided. Its list builds only the rows that show, and makes
its list of entities again only when the world's structure moves (`World::structure`), and reads
again the names that changed when the world's names move (`World::names`); `WorldPanel::alone`
shows the entity selected alone, without its filter and its list, as the editor shows it beside a
hierarchy of its own (`docs/adr/0167-the-hierarchy.md`). It does not
undo, add, remove or save components, which the editor of Stage 6c is to do. Its editors of
reflected values, `ValueEditor`, edit a value outside a world too, as a view's settings
(`docs/adr/0127-the-settings-of-a-view.md`); their fields change a value only when the user changed
it. What each edits, and its limits, are in their rustdoc.

## Role

- Holds the overlay's interface, in the editor's look, and its panels, which float over the
  window, each opened and closed by an action that the overlay declares, which a chord runs, a
  shortcut of the interface, and an agent too.
- Draws them after the view, through the engine's bridge to uwui, `slime_app::InterfaceRenderer`,
  which it makes at its first draw; it reaches no wgpu.
- Lists a world's entities by name and edits the components of the one selected through the
  world's type registry, without knowing their types (`slime-world`, `slime-reflect`). Each change
  is given as a command (`slime_world::Command`), which names the entity by its persistent
  identity, and which the program sends to its host, to apply between two fixed steps.

## Entry points

A program that shows a world through `slime-presentation` gives it `WithPanels::new(show)` in the
place of its own `Show`: the statistics, the views' settings, the speed of game time and the world
panel, with their keys, in one line. The `world` example and `games/open-world` do.

Any other presentation makes an `Overlay`, adds its panels, gives the overlay's interface to its host,
builds the panels that are open as it extracts its frame, and draws them after its view:

```rust,no_run
use slime_app::uwui::tree::{Element, Ui};
use slime_app::{Context, Presentation};
use slime_devui::{Corner, Overlay, PanelId, PanelSpec};
use slime_gfx::RenderTarget;
use slime_world::World;

struct Statistics {
    overlay: Overlay,
    panel: PanelId,
    frames: u64,
}

impl Statistics {
    fn new() -> Self {
        let mut overlay = Overlay::new();
        let panel = overlay.add_panel(PanelSpec {
            title: "Statistics",
            chord: "F1",
            command: "statistics",
            corner: Corner::TopStart,
            size: [320.0, 200.0],
        });
        Self { overlay, panel, frames: 0 }
    }
}

impl Presentation for Statistics {
    fn ui(&mut self) -> Option<&mut Ui> {
        Some(self.overlay.ui_mut())
    }

    fn extract(&mut self, _ctx: &mut Context, _world: &World) {
        // The panels' chords open and close them; the rest is the program's to read.
        let _actions = self.overlay.take_actions();
        self.frames += 1;
        if let Some(slot) = self.overlay.slot(self.panel) {
            let text = format!("{} frames", self.frames);
            self.overlay.ui_mut().build(slot, self.frames, |children| {
                children.add("frames", Element::label(text), |_| {});
            });
        }
    }

    fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
        let Some(gpu) = ctx.gpu() else {
            return;
        };
        // ... draw the view into `target` first ...
        if let Err(error) = self.overlay.draw(gpu, target) {
            ctx.exit_with_error(error);
        }
    }
}
```

- `Overlay::new()`: an overlay without panels, its interface in the editor's dark look, which
  leaves Tab to the game (`uwui::tree::Ui::set_tab_enters`). `Overlay::ui_mut()` is the
  interface that the presentation gives its host (`slime_app::Presentation::ui`).
- `Overlay::add_panel(spec)`: a panel, closed, of a title, a chord and an action that open and
  close it, a corner that it first opens at, and a size. `Overlay::open`, `Overlay::close` and
  `Overlay::toggle` open and close it from the program; a panel keeps its place while it is closed.
- `Overlay::take_actions()`: the actions of the overlay's interface since the last frame, but the
  panels' own, which open and close them; the program reads the others, and
  gives them to its `WorldPanel` and `ValueEditor`s. Taken each frame before the panels are
  built, it opens a panel that was opened before the window's size was known. The overlay reads
  that size, and its scale, from its interface's target, which its host gives
  (`uwui::tree::Ui::set_target_size`): `slime-app` gives the window's at each frame.
- `Overlay::slot(panel)`: the slot of an open panel, which the program builds what it shows in
  (`uwui::tree::Ui::build`), and which scrolls where the panel is smaller.
- `Overlay::draw(gpu, target)`: lays the overlay out and draws its panels over the target, its
  first draw making its renderer for the target's format; a frame with no panel open draws
  nothing. `Overlay::release()`, once the GPU device is lost, drops its renderer and the atlas of
  its glyphs, which the next draw makes again on the new device; the panels stay.
- `render_figures(&stats)`: the lines of a frame's statistics that the panels of statistics show.
- `WorldPanel::build(&mut ui, parent, &world)`: the world panel built under `parent`, a panel's
  slot, again only once what it shows changed; `WorldPanel::act(&mut actions)` takes from the
  actions those of the panel's elements, and gives the commands that they ask for, which the
  program sends to its host (`slime_app::Control::send`). The host hands each refusal back
  (`slime_app::Control::refused`), which the program gives the panel with `WorldPanel::refused`.
  The panel keeps the entity selected by its identity too, and finds it again when a load or a hot
  reload replaced the world.
- `ValueEditor::build(&mut ui, slot, label, &value)`: the editors of a value outside a world, in a
  slot; `ValueEditor::apply(&actions, &mut value)` sets the value as their actions ask, within its
  fields' ranges, as the statistics edit a view's settings (`slime_render::ViewSettings`).

## Dependencies

- `uwui`: the interface that the panels are built on.
- `slime-look`: the editor's look, its fonts among it.
- `slime-app`, without its features: the engine's bridge to uwui, `InterfaceRenderer`, which
  draws the panels.
- `slime-render`: the statistics of a frame that the panels show.
- `slime-gfx`: the GPU and the target drawn over.
- `slime-presentation`, `slime-platform` and `slime-world-render`: what a game shows of its world,
  which `WithPanels` lies over, and the keys that pause its time.
- `slime-world` and `slime-reflect`: the world that the world panel lists, and the reflection it
  edits its components and other values through.
- `slime-assets` and `slime-color`: the asset IDs and the colors that the world panel shows as
  such.

## Must not

- Be used by the engine's crates: it is a client of them, like the examples.
- Ship in a game built for shipping: a game leaves it out of that build, as *Hunna Wood* does with
  its `development` feature.
