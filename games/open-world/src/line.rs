//! The line at the bottom of the image that tells the player what E does, that they carry the fuse, and
//! whether the run is saved. It is drawn, never used: it takes no key and no press. The game's own
//! interface comes at M7.13.

use open_world_rules::{Act, Fuse, notice, station, within_reach};
use slime_app::{InterfaceRenderer, uwui};
use slime_gfx::{GfxError, Gpu, RenderTarget};
use slime_look::{Colors, Density};
use slime_world::World;
use uwui::host::{TargetId, TargetSize};
use uwui::style::{Align, FlexDirection, Justify};
use uwui::text::Fonts;
use uwui::tree::{Element, ElementId, RootSettings, Ui};

/// The line, and what draws it.
pub(crate) struct Line {
    ui: Ui,
    root: ElementId,
    /// What it says, and how many times that changed.
    said: String,
    changes: u64,
    /// Made by the first draw for its target's format.
    renderer: Option<InterfaceRenderer>,
}

/// What the line says in `world`; empty for nothing.
pub(crate) fn says(world: &World) -> String {
    if let Some(notice) = notice(world) {
        return notice.to_owned();
    }
    let act = within_reach(world).map(|(_, act)| match act {
        Act::TakeFuse => "E: take the fuse",
        Act::FuseMissing => "The panel has no fuse. It must be somewhere around.",
        Act::PutFuse => "E: put the fuse in",
        Act::SwitchOn => "E: switch the power on",
        Act::SwitchOff => "E: switch the power off",
        Act::Raise => "E: raise the load",
        Act::Lower => "E: lower the load",
        Act::HoistDead => "The hoist has no power.",
        Act::RestUntilDay => "E: rest until the morning",
        Act::RestUntilNight => "E: rest until the night",
        Act::OpenDoor => "E: open the door",
        Act::CloseDoor => "E: close the door",
    });
    let carries = station(world).is_some_and(|(_, station)| station.fuse == Fuse::Carried);
    match (act, carries) {
        (Some(act), _) => act.to_owned(),
        (None, true) => "You carry the fuse.".to_owned(),
        (None, false) => String::new(),
    }
}

impl Line {
    pub(crate) fn new() -> Self {
        let mut fonts = Fonts::new();
        slime_look::register_fonts(&mut fonts);
        let mut ui = Ui::new(fonts);
        ui.set_style(
            &[slime_look::style_sheet()],
            &slime_look::themes(Colors::Dark, Density::Comfortable),
        )
        .expect("the look's documents are valid, as its tests check");
        let root = ui.add_root("line", RootSettings::on(TargetId::MAIN), |s| {
            s.direction(FlexDirection::Column)
                .justify(Justify::End)
                .align_items(Align::Center)
                .padding(32.0)
        });
        Self {
            ui,
            root,
            said: String::new(),
            changes: 0,
            renderer: None,
        }
    }

    /// Draws `said` over what `target` holds, at the window's `scale`. The line is made again only when it
    /// says something else.
    pub(crate) fn draw(
        &mut self,
        said: &str,
        gpu: &Gpu,
        target: &RenderTarget,
        scale: f32,
    ) -> Result<(), GfxError> {
        if said != self.said {
            said.clone_into(&mut self.said);
            self.changes += 1;
            self.ui.build(self.root, self.changes, |children| {
                if !said.is_empty() {
                    let shade = uwui::color::Color::linear(0.0, 0.0, 0.0).with_alpha(0.6);
                    let back = Element::container()
                        .style(|s| s.padding(12.0).radius(8.0).background(shade));
                    children.add("line", back, |children| {
                        let text = Element::label(said).style(|s| s.font_size(18.0));
                        children.add("text", text, |_| {});
                    });
                }
            });
        }
        if said.is_empty() {
            return Ok(());
        }
        let Ok(size) = TargetSize::new([target.width(), target.height()], scale) else {
            return Ok(());
        };
        self.ui.set_target_size(TargetId::MAIN, size);
        let (list, _) = self.ui.frame(TargetId::MAIN);
        let renderer = match &mut self.renderer {
            Some(renderer) => renderer,
            None => self
                .renderer
                .insert(InterfaceRenderer::new(gpu, target.format())?),
        };
        renderer.draw(gpu, self.ui.fonts(), &list, |_| None, target)?;
        Ok(())
    }

    /// Drops what the GPU holds of it, once the device is lost: the next draw makes it again.
    pub(crate) fn lost(&mut self) {
        self.renderer = None;
    }
}
