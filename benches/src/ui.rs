//! What uwui's drawing costs the engine, which its bridge does: a game's menu and an editor's tree
//! drawn from their display lists (`docs/adr/0139-text-drawn-and-the-display-list.md`), with a font
//! of the examples'. What uwui costs alone is measured in its own repository
//! (`docs/adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md`).

use std::hint::black_box;
use std::time::Duration;

use uwui::color::Color;
use uwui::display::DisplayList;
use uwui::display::ImageKey;
use uwui::host::{TargetId, TargetSize};
use uwui::style::{Dimension, Display, FlexDirection, StyleBuilder, Track};
use uwui::text::{Fonts, TextBounds, TextStyle};
use uwui::theme::{StyleSheet, Theme};
use uwui::tree::{Element, ElementId, FrameStats, LayoutDirection, RootSettings, Ui};

use crate::allocations::counted;
use crate::measure::{Context, Row, ms, percentile, timed};

/// How many times each figure is taken.
pub(crate) const RUNS: usize = 15;

/// `count` labels of 12 to 30 letters, names of entities and components, the same at each run.
fn labels(count: usize) -> Vec<String> {
    const WORDS: &[&str] = &[
        "Transform",
        "Mesh",
        "Renderer",
        "Point",
        "Light",
        "Camera",
        "Collider",
        "Rigid",
        "Body",
        "Audio",
        "Source",
        "Spawn",
        "Marker",
        "Door",
        "Lantern",
        "Tree",
        "Rock",
        "Path",
        "Water",
        "Sky",
        "Shadow",
        "Cascade",
        "Trigger",
        "Volume",
        "Player",
        "Enemy",
        "Weapon",
        "Shield",
        "Torch",
        "Bridge",
        "Gate",
        "Tower",
        "Wall",
        "Floor",
        "Roof",
        "Window",
        "Banner",
        "Crate",
    ];
    // A xorshift generator: the same labels at each run.
    let mut state: u64 = 7;
    let mut next = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    (0..count)
        .map(|_| {
            let target = 12 + next(19);
            let mut label = String::new();
            while label.len() < target {
                if !label.is_empty() {
                    label.push(' ');
                }
                label.push_str(WORDS[next(WORDS.len())]);
            }
            label.truncate(30);
            label.trim_end().to_owned()
        })
        .collect()
}

/// The times of `runs` runs of `run`, after two that are not timed.
pub(crate) fn times<T>(runs: usize, mut run: impl FnMut() -> T) -> Vec<Duration> {
    black_box(run());
    black_box(run());
    (0..runs).map(|_| timed(|| black_box(run())).1).collect()
}

/// The counters of the frame of an interface standing still that `frame` runs, after frames that
/// left nothing to do: its elements, those that it visited, the items of its display list, and the
/// allocations of the calling thread and the bytes that they took
/// (`docs/adr/0186-counters-and-ratios-in-ci.md`).
pub(crate) fn still_counters(frame: impl FnOnce() -> (DisplayList, FrameStats)) -> Vec<Row> {
    let ((list, stats), allocations) = counted(frame);
    vec![
        Row::count("elements", stats.elements),
        Row::count("elements visited by a frame standing still", stats.visited),
        Row::count("items of a frame standing still", list.len()),
        Row::count("allocations of a frame standing still", allocations.calls),
        Row::count(
            "bytes allocated by a frame standing still",
            allocations.taken,
        ),
    ]
}

/// A game's menu drawn from a display list through `uwui-render`
/// (`docs/adr/0139-text-drawn-and-the-display-list.md`), at the tiers' sizes: the panels, slots, rows
/// and buttons of `render.canvas`'s menu, without its icons, laid out for 1920 × 1080 and scaled to
/// fit, and real texts, laid out with the font of the examples at the screen's scale: a
/// description of some 1 500 characters, 34 rows of statistics, 30 buttons' labels and 100 counts,
/// some 2 400 glyphs, drawn through the engine's bridge, `slime_app::InterfaceRenderer`. The first
/// draw, which rasterizes its glyphs into the atlas, the canvas warmed before it; then the CPU of
/// `UiRenderer::draw` once they are there, and the canvas's GPU time, alone and what it adds to a
/// frame over a view (`render::ViewUnder`), which ADR-0137 bounds as ADR-0245 counts it.
pub fn menu(context: &mut Context) -> Result<Vec<Row>, String> {
    use std::sync::Arc;

    use slime_app::InterfaceRenderer;
    use slime_gfx::GfxError;
    use uwui::Rect;
    use uwui::display::{BoxPrimitive, DisplayList, ShadowPrimitive, TextPrimitive};
    use uwui::text::{TEXT_CACHE_BUDGET, TextCache};
    use uwui_render::canvas::{Canvas, CanvasBox, PixelRect};

    use crate::render::{CANVAS_FRAMES, FORMAT, TIERS, ViewUnder, canvas_frames};

    let runs = context.runs(CANVAS_FRAMES);
    let gpu = &context.gpu;
    let error = |error: GfxError| error.to_string();
    let mut fonts = latin()?;
    let path = Context::root().join("examples/texts/english.txt");
    let english =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let words: Vec<&str> = english.split_whitespace().collect();
    let description = english
        .lines()
        .cycle()
        .take(14)
        .collect::<Vec<_>>()
        .join(" ");
    let mut rows = Vec::new();
    let mut view = ViewUnder::new(gpu)?;
    for (width, height) in TIERS {
        let target = gpu
            .create_render_target("benchmark frame", width, height, FORMAT)
            .map_err(|error| error.to_string())?;
        let (w, h) = (width as f32, height as f32);
        let scale = (w / 1920.0).min(h / 1080.0);
        let (left, top) = ((w - 1920.0 * scale) / 2.0, (h - 1080.0 * scale) / 2.0);
        let rect = |x: f32, y: f32, width: f32, height: f32| {
            Rect::new(
                left + x * scale,
                top + y * scale,
                width * scale,
                height * scale,
            )
        };
        let mut texts = TextCache::new(TEXT_CACHE_BUDGET);
        let mut lay_out = |text: &str, size: f32, bounds: TextBounds| {
            let style = TextStyle {
                fonts: vec!["Noto Sans".to_owned()],
                size,
                ..TextStyle::default()
            };
            Arc::clone(texts.get(&mut fonts, text, &style, scale, bounds))
        };
        let mut list = DisplayList::new();
        let text = |list: &mut DisplayList, layout, (x, y): (f32, f32), clip| {
            list.push(
                TextPrimitive {
                    origin: [left + x * scale, top + y * scale],
                    layout,
                    color: Color::linear(0.9, 0.88, 0.8),
                },
                clip,
            );
        };
        let plain = |rect: Rect, fill: Color| BoxPrimitive {
            rect,
            radii: [6.0 * scale; 4],
            fill,
            border_width: 0.0,
            border: Color::BLACK,
        };
        list.push(
            plain(
                Rect::new(0.0, 0.0, w, h),
                Color::linear(0.0, 0.0, 0.0).with_alpha(0.6),
            ),
            None,
        );
        let panels = [
            (60.0, 80.0, 820.0, 860.0),
            (920.0, 80.0, 500.0, 520.0),
            (920.0, 640.0, 500.0, 300.0),
            (1460.0, 80.0, 400.0, 860.0),
        ];
        let cards = (0..16).map(|index| (60.0 + index as f32 * 112.0, 960.0, 100.0, 100.0));
        for (x, y, width, height) in panels.into_iter().chain(cards) {
            list.push(
                ShadowPrimitive {
                    rect: rect(x, y, width, height),
                    radii: [12.0 * scale; 4],
                    color: Color::linear(0.0, 0.0, 0.0).with_alpha(0.5),
                    offset: [0.0, 8.0 * scale],
                    blur: 24.0 * scale,
                    spread: 0.0,
                    covered: false,
                },
                None,
            );
            list.push(
                BoxPrimitive {
                    border_width: 2.0 * scale,
                    border: Color::linear(0.5, 0.42, 0.3),
                    ..plain(
                        rect(x, y, width, height),
                        Color::linear(0.08, 0.08, 0.1).with_alpha(0.92),
                    )
                },
                None,
            );
        }
        // The inventory's slots, and their counts.
        for index in 0..100 {
            let (x, y) = (
                80.0 + (index % 10) as f32 * 76.0,
                120.0 + (index / 10) as f32 * 76.0,
            );
            list.push(
                plain(rect(x, y, 68.0, 68.0), Color::linear(0.05, 0.05, 0.06)),
                None,
            );
            let count = lay_out(&format!("{}", 10 + index % 90), 12.0, TextBounds::default());
            text(&mut list, count, (x + 46.0, y + 50.0), None);
        }
        // The statistics, a list cut at its panel's bottom.
        let stats = Some(rect(1460.0, 120.0, 400.0, 800.0));
        for row in 0..34 {
            let y = 130.0 + row as f32 * 23.0;
            list.push(
                plain(rect(1480.0, y, 360.0, 21.0), Color::linear(0.1, 0.1, 0.1)),
                stats,
            );
            let line = format!(
                "{} {} {}: 3.14159, 1,024",
                words[row % words.len()],
                words[(row * 7 + 3) % words.len()],
                words[(row * 13 + 5) % words.len()]
            );
            text(
                &mut list,
                lay_out(&line, 14.0, TextBounds::line(352.0)),
                (1484.0, y + 2.0),
                stats,
            );
        }
        // The buttons, and the description, longer than its panel.
        for index in 0..30 {
            let (x, y) = (
                936.0 + (index % 3) as f32 * 160.0,
                656.0 + (index / 3) as f32 * 28.0,
            );
            list.push(
                plain(rect(x, y, 156.0, 24.0), Color::linear(0.18, 0.15, 0.12)),
                None,
            );
            let name = lay_out(
                words[(index * 5) % words.len()],
                13.0,
                TextBounds::line(140.0),
            );
            text(&mut list, name, (x + 8.0, y + 4.0), None);
        }
        let paragraph = lay_out(&description, 14.0, TextBounds::width(460.0));
        text(
            &mut list,
            paragraph,
            (940.0, 96.0),
            Some(rect(920.0, 80.0, 500.0, 520.0)),
        );

        let at = format!("at {width} × {height}");
        // The canvas warmed, so that the first draw measures the atlas: another bridge's draw gives
        // the menu's items, and the fresh bridge's canvas, its pipeline made with it, draws as many
        // boxes, which grows its buffer to hold them and uses its pipeline once, its atlas left
        // cold.
        let warming = InterfaceRenderer::new(gpu, FORMAT)
            .and_then(|mut other| other.draw(gpu, &fonts, &list, |_| None, &target))
            .map_err(error)?;
        let mut ui = InterfaceRenderer::new(gpu, FORMAT).map_err(error)?;
        let mut boxes = Canvas::new();
        for _ in 0..warming.canvas.items {
            boxes.draw_box(&CanvasBox {
                rect: PixelRect::new(0.0, 0.0, 1.0, 1.0),
                radii: [0.0; 4],
                fill: Color::BLACK,
                border_width: 0.0,
                border: Color::BLACK,
                clip: None,
            });
        }
        ui.draw_canvas(gpu, &boxes, &[], &target).map_err(error)?;
        gpu.wait_idle().map_err(|error| error.to_string())?;
        let (first, cold) = timed(|| ui.draw(gpu, &fonts, &list, |_| None, &target));
        let first = first.map_err(error)?;
        gpu.wait_idle().map_err(|error| error.to_string())?;
        let (cpu, gpu_times, last) = canvas_frames(
            gpu,
            runs,
            || ui.draw(gpu, &fonts, &list, |_| None, &target),
            |stats| stats.canvas.gpu_time,
        )?;
        rows.push(Row::new(
            format!("the first draw {at}, its glyphs rasterized into the atlas"),
            ms(cold),
        ));
        rows.push(Row::count(
            format!("glyphs rasterized by the first draw {at}"),
            first.rasterized,
        ));
        rows.extend(Row::times(
            &format!("CPU of `InterfaceRenderer::draw` {at}"),
            &cpu,
        ));
        if !gpu_times.is_empty() {
            rows.push(Row::new(
                format!(
                    "canvas on the GPU {at}, median of what {} frames reported",
                    gpu_times.len()
                ),
                ms(percentile(&gpu_times, 0.5)),
            ));
        }
        rows.push(Row::count(format!("glyphs drawn {at}"), last.glyphs));
        rows.push(Row::count(format!("items {at}"), last.canvas.items));
        rows.push(Row::count(format!("draws {at}"), last.canvas.draws));
        rows.push(Row::count(
            format!("bytes of the atlas {at}"),
            last.atlas_bytes,
        ));
        rows.extend(view.measure(gpu, &target, runs, &at, || {
            ui.draw(gpu, &fonts, &list, |_| None, &target)
                .map(|stats| stats.canvas)
                .map_err(error)
        })?);
    }
    Ok(rows)
}

/// The Latin font of the examples, `examples/fonts/NotoSans.ttf`.
fn latin() -> Result<Fonts, String> {
    let path = Context::root().join("examples/fonts/NotoSans.ttf");
    let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut fonts = Fonts::new();
    fonts
        .register(bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(fonts)
}

/// Writes the style of a text of the tree's benchmarks: its color left to its kind's, so that the
/// rules that give one win (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`).
fn look(s: StyleBuilder) -> StyleBuilder {
    s.fonts(vec!["Noto Sans".to_owned()])
        .locale(Some("en".to_owned()))
}

/// Writes that an element lays its children out in a column.
fn column(s: StyleBuilder) -> StyleBuilder {
    s.direction(FlexDirection::Column)
}

/// Writes a size of `width` by `height` logical pixels.
fn sized(s: StyleBuilder, width: f32, height: f32) -> StyleBuilder {
    s.width(Dimension::Pixels(width))
        .height(Dimension::Pixels(height))
}

/// The colors that [`EDITOR_STYLE`] names, and the core's roles.
const EDITOR_THEME: &str = r##"
color {
    text "#e3e5e8"
    muted "#9aa0a6"
    button "#3a3d43"
    border "#4e525a"
    panel "#26282c"
    canvas_text $text
    gray_text $muted
    button_face $button
    accent "#4c6ef5"
    highlight $accent
    highlight_text $text
    focus $accent
}
"##;

/// A root on the main target, from left to right.
const SCREEN: RootSettings = RootSettings {
    direction: LayoutDirection::LeftToRight,
    modal: false,
    target: TargetId::MAIN,
    person: false,
};

/// Gives `ui`'s main target 1920 × 1080 pixels at scale 1, as its host would.
fn give_screen(ui: &mut Ui) {
    let size = TargetSize::new([1920, 1080], 1.0).expect("a size");
    ui.set_target_size(TargetId::MAIN, size);
}

/// The editor's style sheet: its labels, buttons and panels, the inspector's names apart.
const EDITOR_STYLE: &str = r#"
label {
    select kind=Label
    text color=$text
}

button {
    select kind=Button
    paint background=$button border_width=1 border=$border { radii 4 4 4 4; }
}

panel {
    select kind=Scroll
    paint background=$panel border_width=1 border=$border
}

name {
    select kind=Label { inside kind=Container class=fields; }
    text color=$muted
}
"#;

/// The dark theme of the editor's style sheet, which gives the core's roles too
/// (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`).
fn theme() -> Theme {
    Theme::from_text("editor.theme.kdl", EDITOR_THEME)
}

/// An editor's window: a toolbar, a hierarchy, a viewport, an inspector and a browser of assets,
/// each panel a slot built by its own revision: for each of its labels, a row of the hierarchy
/// and of the browser, and a field of the inspector, a name and a value, in a component of ten.
struct Editor {
    ui: Ui,
    labels: Vec<String>,
    panels: [ElementId; 4],
    /// The value that the inspector shows in its first field, which a change moves.
    value: u64,
}

impl Editor {
    /// The tree, laid out with `fonts`, its labels and buttons in the tree's text.
    fn new(fonts: Fonts, labels: Vec<String>) -> Self {
        let mut ui = Ui::new(fonts);
        give_screen(&mut ui);
        let root = ui.add_root("main", SCREEN, column);
        ui.set_style(
            &[StyleSheet::from_text("editor.style.kdl", EDITOR_STYLE)],
            &[theme()],
        )
        .expect("the tree's style");
        let mut panels = Vec::new();
        ui.build(root, 0, |children| {
            let toolbar = Element::container().style(|s| s.column_gap(4.0));
            panels.push(children.add_slot("toolbar", toolbar));
            let main =
                Element::container().style(|s| s.grow(1.0).min_height(Dimension::Pixels(0.0)));
            children.add("main", main, |children| {
                let panel = |width: f32| {
                    Element::scroll()
                        .style(|s| column(s).width(Dimension::Pixels(width)).padding(4.0))
                };
                panels.push(children.add_slot("hierarchy", panel(300.0)));
                let viewport = Element::container().style(|s| s.grow(1.0));
                children.add("viewport", viewport, |_| {});
                panels.push(children.add_slot("inspector", panel(400.0)));
                panels.push(children.add_slot("assets", panel(300.0)));
            });
        });
        let mut editor = Self {
            ui,
            labels,
            panels: [panels[0], panels[1], panels[2], panels[3]],
            value: 0,
        };
        editor.build(0);
        editor
    }

    /// Builds the panels whose revision moved: all of them at first, then the inspector alone,
    /// which reads `revision`.
    fn build(&mut self, revision: u64) {
        let [toolbar, hierarchy, inspector, assets] = self.panels;
        let labels = &self.labels;
        let button = |label: String| Element::button(label).style(look);
        self.ui.build(toolbar, 0, |children| {
            for index in 0..30_usize {
                children.add(index, button(format!("Tool {index}")), |_| {});
            }
        });
        self.ui.build(hierarchy, 0, |children| {
            for (index, label) in labels.iter().enumerate() {
                let row = Element::container()
                    .style(|s| s.padding_start((index % 4) as f32 * 12.0).column_gap(4.0));
                children.add(index, row, |children| {
                    children.add("name", Element::label(label.as_str()).style(look), |_| {});
                    children.add("shown", button("o".to_owned()), |_| {});
                });
            }
        });
        let value = self.value;
        // A component's fields in a grid of names and values, ten to a component.
        self.ui.build(inspector, revision, |children| {
            let grid = |s: StyleBuilder| {
                s.display(Display::Grid)
                    .columns(vec![Track::Pixels(160.0), Track::Fraction(1.0)])
                    .row_gap(2.0)
                    .column_gap(8.0)
            };
            for (component, fields) in labels.chunks(10).enumerate() {
                children.add(component, Element::container().style(column), |children| {
                    let header = Element::label(fields[0].as_str()).style(look);
                    children.add("header", header, |_| {});
                    children.add(
                        "fields",
                        Element::container().style(grid).class("fields"),
                        |children| {
                            for (index, label) in fields.iter().enumerate() {
                                let name = Element::label(label.as_str()).style(look);
                                children.add(format!("{index} name"), name, |_| {});
                                let first = component == 0 && index == 0;
                                let shown = if first { value } else { index as u64 };
                                let value = Element::label(format!("{shown}.25")).style(look);
                                children.add(format!("{index} value"), value, |_| {});
                            }
                        },
                    );
                });
            }
        });
        self.ui.build(assets, 0, |children| {
            for (index, label) in labels.iter().enumerate() {
                let row = Element::container().style(|s| s.column_gap(4.0));
                children.add(index, row, |children| {
                    let icon =
                        Element::image(ImageKey(index as u64 % 16)).style(|s| sized(s, 16.0, 16.0));
                    children.add("icon", icon, |_| {});
                    children.add("name", Element::label(label.as_str()).style(look), |_| {});
                });
            }
        });
    }
}

/// A tree of the editor's size, some 12 500 elements, drawn: whole frames, the tree's part then the renderer's, which looks up in
/// the atlas each glyph of the texts of its display list, after one value of the inspector changed
/// and with nothing changed, drawn through the engine's bridge, `slime_app::InterfaceRenderer`, into
/// a target of the tree's size, each waited for on the GPU after it was timed. Counted: what the
/// renderer was given, the display list's items and the glyphs looked up, which follow what shows
/// and not what the tree holds, and the items that the canvas drew.
pub fn draw_editor(context: &mut Context) -> Result<Vec<Row>, String> {
    use slime_app::{InterfaceImage, InterfaceRenderer};
    use slime_gfx::TextureFormat;

    use crate::render::{CANVAS_FRAMES, FORMAT, canvas_frames};

    let runs = context.runs(CANVAS_FRAMES);
    let gpu = &context.gpu;
    let target = gpu
        .create_render_target("benchmark frame", 1920, 1080, FORMAT)
        .map_err(|error| error.to_string())?;
    let icon = gpu
        .create_texture("icon", 16, 16, TextureFormat::Rgba8UnormSrgb, &[200; 1024])
        .map_err(|error| error.to_string())?;
    let fonts = latin()?;
    let mut renderer = InterfaceRenderer::new(gpu, FORMAT).map_err(|error| error.to_string())?;
    let mut editor = Editor::new(fonts, labels(1_500));
    // As many digits whatever the number of frames, since the glyphs are counted.
    editor.value = 1_000;
    let mut rows = Vec::new();
    for (name, changes) in [
        ("after one value of the inspector changed", true),
        ("with nothing changed", false),
    ] {
        let mut drawing = Vec::new();
        let (whole, _, (items, stats)) = canvas_frames(
            gpu,
            runs,
            || {
                editor.value += u64::from(changes);
                editor.build(editor.value);
                let (list, _) = editor.ui.frame(TargetId::MAIN);
                let image = |_| Some(InterfaceImage::Texture(&icon));
                let (drawn, time) =
                    timed(|| renderer.draw(gpu, editor.ui.fonts(), &list, image, &target));
                drawing.push(time);
                drawn.map(|stats| (list.len(), stats))
            },
            |_| None,
        )?;
        // The frames that warm up come first, and are not measured.
        let drawing = &drawing[drawing.len() - whole.len()..];
        rows.push(Row::count(format!("items of a frame {name}"), items));
        rows.push(Row::count(
            format!("glyphs looked up by a frame {name}"),
            stats.looked_up,
        ));
        rows.push(Row::count(
            format!("items drawn by a frame {name}"),
            stats.canvas.items,
        ));
        rows.extend(Row::times(&format!("CPU of a frame {name}, drawn"), &whole));
        rows.extend(Row::times(
            &format!("its part in `InterfaceRenderer::draw`, {name}"),
            drawing,
        ));
    }
    Ok(rows)
}
