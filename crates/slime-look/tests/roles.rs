//! The look gives every role of uwui's core, and every color of the prompt and the mark of agents,
//! in each theme of colors and density: a role lacking takes a fallback of uwui's and is warned of
//! (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`). A file of its own, its one test
//! alone in its process: `tracing` keeps whether a call site is heard across threads, which other
//! tests running beside it would change.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use slime_look::{Colors, Density, style_sheet, themes};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};
use uwui::text::Fonts;
use uwui::theme::Theme;
use uwui::tree::Ui;

/// A subscriber that counts the warnings given while it is the default.
struct Warnings(AtomicUsize);

impl Subscriber for Warnings {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, event: &Event<'_>) {
        if *event.metadata().level() == Level::WARN {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

#[test]
fn the_look_gives_every_role_in_every_theme() {
    let warnings = Arc::new(Warnings(AtomicUsize::new(0)));
    let told = || warnings.0.swap(0, Ordering::Relaxed);
    tracing::subscriber::with_default(Arc::clone(&warnings), || {
        for colors in [Colors::Dark, Colors::Light, Colors::HighContrast] {
            for density in [Density::Comfortable, Density::Compact] {
                Ui::new(Fonts::new())
                    .set_style(&[style_sheet()], &themes(colors, density))
                    .expect("the look's documents are valid");
                assert_eq!(told(), 0, "{colors:?}, {density:?}: a role lacks");
            }
        }
        // A theme of one role is warned of the others: the count above would hear one.
        let accent = Theme::from_text("accent.theme", "color {\n    accent \"#2BB673\"\n}\n");
        Ui::new(Fonts::new())
            .set_style(&[], &[accent])
            .expect("a theme of one role");
        // Six roles of the core, and the nine colors of the prompt and the mark.
        assert_eq!(told(), 15, "each role lacking");
    });
}
