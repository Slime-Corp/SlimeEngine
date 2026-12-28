//! The prompt that asks the person whether an agent may drive the program, and the mark of the
//! agents attached, in the look's colors
//! (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`):
//! their words stand out in each theme of colors, 4.5 to 1 at least, and 3 to 1 while they take no
//! press; what tells one part from another, 3 to 1; and what lies below the prompt is dimmed.

use uwui::agents::consent::{Mark, Prompt};
use uwui::color::Color;
use uwui::display::Primitive;
use uwui::host::{Person, TargetId, TargetSize};
use uwui::input::{ButtonState, MouseButton};
use uwui::text::Fonts;
use uwui::time::{FrameShown, Instant};
use uwui::tree::{ElementId, PERSON_ROOT_DELAY, Ui};
use uwui_agent::{Agent, Attached, Level, Named};

use slime_look::{Colors, Density, themes};

/// When the prompt opens: past the clock's zero.
const OPENED: Instant = Instant::from_nanos(1_000_000_000);

fn agent() -> Agent {
    Agent {
        agent: Named::new("an agent", "1.0"),
        client: Named::new("an MCP server", "0.1"),
        executable: None,
        session: 7,
    }
}

/// An interface of 800 × 600 in the look's `colors`, and the prompt open over it.
fn asked(colors: Colors) -> (Ui, Prompt) {
    let mut ui = Ui::new(Fonts::new());
    let size = TargetSize::new([800, 600], 1.0).expect("a size");
    ui.set_target_size(TargetId::MAIN, size);
    ui.set_style(&[], &themes(colors, Density::Comfortable))
        .expect("the look's themes are valid");
    ui.set_frame_shown(TargetId::MAIN, FrameShown::simulated(OPENED));
    let prompt = Prompt::open(&mut ui, TargetId::MAIN, "a program", &agent());
    ui.frame(TargetId::MAIN);
    (ui, prompt)
}

/// The element at `path`, its fill and its text's color.
fn painted(ui: &Ui, path: &str) -> (ElementId, Color, Color) {
    let id = ui.element_by_path(path).expect("an element");
    let style = ui.style(id).expect("a style");
    (id, style.paint.background, style.text.color)
}

/// The contrast of two opaque colors, from 1 to 21, as WCAG 2 defines it.
fn contrast(a: Color, b: Color) -> f32 {
    let [a, b] = [a, b].map(|color| {
        let [r, g, b, _] = color.to_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    });
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `above`, of opacity `alpha`, laid over `below`.
fn over(above: Color, alpha: f32, below: Color) -> Color {
    let (above, below) = (above.to_linear(), below.to_linear());
    let [r, g, b] = [0, 1, 2].map(|at| above[at] * alpha + below[at] * (1.0 - alpha));
    Color::linear(r, g, b)
}

const ONCE: &str = "agents-prompt/panel/buttons/allow-once";
const LEVEL: &str = "agents-prompt/panel/texts/may/level";

#[test]
fn the_words_of_the_prompt_stand_out_in_every_theme() {
    for colors in [Colors::Dark, Colors::Light, Colors::HighContrast] {
        let (mut ui, _prompt) = asked(colors);
        let least = |ground: Color, text: Color, least: f32, what: &str| {
            let words = contrast(ground, text);
            assert!(words >= least, "{colors:?}: {what}, {words}");
        };
        let (_, panel, _) = painted(&ui, "agents-prompt/panel");
        assert!((panel.alpha() - 1.0).abs() < 1e-6, "an opaque panel");
        for text in ["title", "look"] {
            let path = format!("agents-prompt/panel/texts/{text}");
            least(panel, painted(&ui, &path).2, 4.5, text);
        }
        let button = |ui: &Ui, state: &str, ratio: f32| {
            let (_, fill, text) = painted(ui, ONCE);
            least(fill, text, ratio, state);
        };
        // Before its half second has passed, it takes no press, and shows faded over the panel.
        button(&ui, "a button disabled", 3.0);
        let (chosen, fill, text) = painted(&ui, &format!("{LEVEL}/look"));
        let faded = ui.style(chosen).expect("a style").paint.opacity;
        let fill = over(fill, faded, panel);
        assert!(faded < 1.0);
        least(fill, over(text, faded, fill), 3.0, "a segment disabled");

        let ready = FrameShown::simulated(OPENED + PERSON_ROOT_DELAY);
        ui.set_frame_shown(TargetId::MAIN, ready);
        ui.frame(TargetId::MAIN);
        button(&ui, "a button at rest", 4.5);
        let rect = ui.rect(painted(&ui, ONCE).0).expect("laid out");
        ui.pointer_moved(rect.x + 4.0, rect.y + 4.0);
        ui.frame(TargetId::MAIN);
        button(&ui, "a button hovered", 4.5);
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        ui.frame(TargetId::MAIN);
        button(&ui, "a button pressed", 4.5);
        let [chosen, other] = ["look", "act"].map(|key| {
            let (_, fill, text) = painted(&ui, &format!("{LEVEL}/{key}"));
            least(fill, text, 4.5, key);
            fill
        });
        least(chosen, other, 3.0, "the segment chosen beside the other");

        // What the mark says of an agent that asked to act calls the eye, and reads as the rest.
        let waits = Attached {
            agent: agent(),
            granted: false,
            level: Level::Look,
            asked_to_act: true,
        };
        Mark::new().show(&mut ui, TargetId::MAIN, &[waits]);
        ui.frame(TargetId::MAIN);
        let [says, named] =
            ["asked", "name"].map(|key| painted(&ui, &format!("agents-mark/panel/#7/{key}")).2);
        least(panel, says, 4.5, "asked to act");
        assert_ne!(says, named, "{colors:?}: told by its color");
    }
}

#[test]
fn the_focus_shows_on_the_prompts_buttons_in_every_theme() {
    use uwui::action::{Action, ActionKind, Intent, Origin};

    for colors in [Colors::Dark, Colors::Light, Colors::HighContrast] {
        let (mut ui, _prompt) = asked(colors);
        let ready = FrameShown::simulated(OPENED + PERSON_ROOT_DELAY);
        ui.set_frame_shown(TargetId::MAIN, ready);
        ui.frame(TargetId::MAIN);
        ui.act(Action {
            element: None,
            kind: ActionKind::Intent(Intent::Next),
            origin: Origin::Person,
        });
        ui.frame(TargetId::MAIN);
        let focused = ui.focus().expect("a Tab gives the focus");
        let ring = ui.style(focused).expect("a style").paint.border;
        let seen = contrast(painted(&ui, "agents-prompt/panel").1, ring);
        assert!(seen >= 3.0, "{colors:?}: the focus's border, {seen}");
        let style = ui.style(focused).expect("a style");
        let words = contrast(style.paint.background, style.text.color);
        assert!(words >= 4.5, "{colors:?}: a button focused, {words}");
    }
}

#[test]
fn the_looks_scrim_dims_what_lies_below_the_prompt() {
    for (colors, scrim) in [(Colors::Dark, 0.6), (Colors::Light, 0.4)] {
        let (ui, _prompt) = asked(colors);
        let list = ui.person_frame(TargetId::MAIN).expect("the person's");
        let Primitive::Box(first) = &list.items()[0].primitive else {
            panic!("a box first");
        };
        assert_eq!((first.rect.width, first.rect.height), (800.0, 600.0));
        let alpha = first.fill.alpha();
        assert!((alpha - scrim).abs() < 0.01, "{colors:?}: {alpha}");
    }
}
