//! What each element draws, kept until it changes, and the display list gathered from it.

use std::sync::Arc;

use crate::Rect;
use crate::display::{
    BoxPrimitive, DisplayList, ImagePrimitive, Primitive, ShadowPrimitive, TextPrimitive, snap,
};
use crate::host::WindowButton;
use crate::style::{Display, PaintStyle};
use crate::text::{TextBounds, TextStyle};
use crate::tree::{ElementId, Kind, LayoutDirection, Ui};

/// Draws again the elements of `root` that changed since they were last drawn, and gives how
/// many, and how many elements it walked.
pub(crate) fn paint(ui: &mut Ui, root: ElementId) -> (usize, usize) {
    let Some(settings) = ui.root_box(root) else {
        return (0, 0);
    };
    let (mut painted, mut visited) = (0, 0);
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let Some(node) = ui.node(id) else {
            continue;
        };
        visited += 1;
        stack.extend(node.children.iter().copied());
        if !node.changed.paint {
            continue;
        }
        painted += 1;
        // A field places its caret and scrolls its text from the box that it was laid out in.
        if ui.node(id).is_some_and(|node| node.field.is_some()) {
            ui.settle_field(id);
        }
        let primitives = primitives(ui, id, settings.scale, settings.direction);
        let node = ui.node_mut(id).expect("walked above");
        node.primitives = primitives;
        node.changed.paint = false;
    }
    (painted, visited)
}

/// What `id` draws: its shadow, its box, then its text or its image, or a field's selection, text
/// and caret, cut to its content box.
fn primitives(
    ui: &mut Ui,
    id: ElementId,
    scale: f32,
    direction: LayoutDirection,
) -> Vec<(Primitive, Option<Rect>)> {
    // The node beside the fonts and the texts, so that its text is laid out without a copy.
    let (node, fonts, texts) = ui.node_and_texts(id).expect("an element");
    let rect = node.rect;
    let content = node.content_box();
    let element = &node.element;
    let paint = node.style.paint;
    let mut boxes = Vec::new();
    box_primitives(&paint, rect, scale, direction, &mut boxes);
    let mut primitives: Vec<(Primitive, Option<Rect>)> = boxes
        .into_iter()
        .map(|primitive| (primitive, None))
        .collect();
    let color = node.style.text.color;
    match &element.kind {
        Kind::Label(text)
        | Kind::Button { label: text, .. }
        | Kind::Tab {
            title: text,
            count: None,
        }
        | Kind::ToggleButton { label: text, .. }
        | Kind::Segment { title: text } => {
            let centred = !matches!(element.kind, Kind::Label(_));
            let layout = Arc::clone(texts.get(
                fonts,
                text,
                &node.style.text.style,
                scale,
                TextBounds::width(content.width / scale),
            ));
            // A button's label in the middle of its box, as browsers place it; a label's at its
            // top, as CSS does.
            let y = if centred {
                content.y + (content.height - layout.height()) / 2.0
            } else {
                content.y
            };
            primitives.push((
                Primitive::Text(TextPrimitive {
                    origin: [content.x, y],
                    layout,
                    color,
                }),
                None,
            ));
        }
        // A button of a window's frame: its glyph of the icons' font, in the middle of its box.
        Kind::WindowButton { button, restore } => {
            let icons = &node.style.icons;
            let glyph = match button {
                WindowButton::Minimize => &icons.minimize,
                WindowButton::Maximize if *restore => &icons.restore,
                WindowButton::Maximize => &icons.maximize,
                _ => &icons.close,
            };
            if !icons.font.is_empty() && !glyph.is_empty() {
                let style = TextStyle {
                    fonts: vec![icons.font.clone()],
                    ..node.style.text.style.clone()
                };
                let layout =
                    Arc::clone(texts.get(fonts, glyph, &style, scale, TextBounds::default()));
                let drawn = layout.drawn_box();
                primitives.push((
                    Primitive::Text(TextPrimitive {
                        origin: [
                            content.x + (content.width - drawn.width) / 2.0 - drawn.x,
                            content.y + (content.height - layout.height()) / 2.0,
                        ],
                        layout,
                        color,
                    }),
                    None,
                ));
            }
        }
        // A surface's image fills its box, where the pointer's places are counted from.
        Kind::Surface { image } => primitives.push((
            Primitive::Image(ImagePrimitive {
                rect,
                image: *image,
                part: Rect::new(0.0, 0.0, 1.0, 1.0),
                kind: crate::display::ImageKind::Color,
                color: crate::color::Color::WHITE,
            }),
            None,
        )),
        Kind::Image {
            image,
            part,
            kind,
            color,
        } => primitives.push((
            Primitive::Image(ImagePrimitive {
                rect: content,
                image: *image,
                part: *part,
                kind: *kind,
                color: *color,
            }),
            None,
        )),
        // A part of a color's picker: its marks at its edges show whole, past its box.
        Kind::ColorPart(_) => {
            for primitive in ui.control_primitives(id) {
                primitives.push((primitive, None));
            }
        }
        Kind::TextField { .. } | Kind::NumberField { .. } => {
            for primitive in ui.field_primitives(id) {
                primitives.push((primitive, Some(content)));
            }
            // A field's marks and prefix lie within its padding, out of its content box.
            for primitive in ui.field_marks(id) {
                primitives.push((primitive, None));
            }
        }
        Kind::CheckBox { .. }
        | Kind::Slider { .. }
        | Kind::Split { .. }
        | Kind::MenuItem { .. }
        | Kind::Choice { .. }
        | Kind::Progress { .. }
        | Kind::ColorWell { .. }
        | Kind::Tab { .. } => {
            for primitive in ui.control_primitives(id) {
                primitives.push((primitive, Some(content)));
            }
        }
        // A section's header lies within its padding, above its content box, as a floating
        // panel's bar does.
        Kind::Section { .. } | Kind::FloatingPanel { .. } => {
            for primitive in ui.control_primitives(id) {
                primitives.push((primitive, None));
            }
        }
        // A splitter is its box, as its style paints it.
        Kind::Container
        | Kind::Splitter { .. }
        | Kind::Scroll
        | Kind::List { .. }
        | Kind::TabBar { .. }
        | Kind::Menu
        | Kind::MenuBar
        | Kind::Segments { .. }
        | Kind::SectionHeader => {}
    }
    primitives
}

/// The shadow and the box that `paint` draws for a box at `rect`, its lengths in logical pixels
/// turned into pixels of the screen and its corners mirrored for a root laid out from right to
/// left.
fn box_primitives(
    paint: &PaintStyle,
    rect: Rect,
    scale: f32,
    direction: LayoutDirection,
    primitives: &mut Vec<Primitive>,
) {
    // The canvas's corners: top left, top right, bottom right, bottom left.
    let [top_start, top_end, bottom_end, bottom_start] = paint.radii.map(|radius| radius * scale);
    let radii = match direction {
        LayoutDirection::LeftToRight => [top_start, top_end, bottom_end, bottom_start],
        LayoutDirection::RightToLeft => [top_end, top_start, bottom_start, bottom_end],
    };
    if let Some(shadow) = paint.shadow {
        let along = match direction {
            LayoutDirection::LeftToRight => shadow.offset[0],
            LayoutDirection::RightToLeft => -shadow.offset[0],
        };
        primitives.push(Primitive::Shadow(ShadowPrimitive {
            rect,
            radii,
            color: shadow.color,
            offset: [along * scale, shadow.offset[1] * scale],
            blur: shadow.blur * scale,
            spread: shadow.spread * scale,
            // Under a box that hides it: its fill and its border opaque.
            covered: paint.background.alpha() >= 1.0
                && (paint.border_width <= 0.0 || paint.border.alpha() >= 1.0),
        }));
    }
    let border = paint.border_width > 0.0 && paint.border.alpha() > 0.0;
    if paint.background.alpha() > 0.0 || border {
        primitives.push(Primitive::Box(BoxPrimitive {
            rect,
            radii,
            fill: paint.background,
            border_width: if border {
                paint.border_width * scale
            } else {
                0.0
            },
            border: paint.border,
        }));
    }
}

/// Adds to `list` what `root` and the elements below it draw, each before its children, those not
/// laid out left out, and what a clip hides whole, whose glyphs the renderer would look up for
/// nothing; a box that scrolls and a list, their scroll bars after their children, over
/// them; a layer's backdrop, or the prompt's of a person's root, first, over the whole window. Gives
/// how many elements it walked.
pub(crate) fn gather(ui: &Ui, root: ElementId, list: &mut DisplayList) -> usize {
    // A layer's backdrop covers the window's rect, whose size the layer takes, which changes
    // without drawing the layer again: made at each gathering rather than kept. The prompt, a
    // person's root, dims what lies below it as a modal layer does.
    if let Some(node) = ui.node(root)
        && (node.layer.is_some() || ui.is_persons(root))
        && node.style.layout.display != Display::None
        && node.style.paint.backdrop.alpha() > 0.0
    {
        let scale = ui.laid_out_size(node.drawn_on).scale();
        let backdrop = Primitive::Box(BoxPrimitive {
            rect: ui.window_rect(node.drawn_on).scaled(scale),
            radii: [0.0; 4],
            fill: node.style.paint.backdrop,
            border_width: 0.0,
            border: node.style.paint.backdrop,
        });
        let opacity = node.style.paint.opacity.clamp(0.0, 1.0);
        list.push(backdrop.snapped().faded(opacity), None);
    }
    // An element entered, its own then its children's, or left, what it draws over them; with the
    // opacity of its ancestors and its own.
    let mut visited = 0;
    let mut push = |primitive: &Primitive, opacity: f32, clip: Option<Rect>| {
        // Asked before the whole pixels that it is placed on, which its edges rounded outward hold.
        if !clip.is_some_and(|clip| primitive.hidden_by(clip)) {
            list.push(primitive.clone().snapped().faded(opacity), clip);
        }
    };
    let mut stack = vec![(root, true, 1.0_f32)];
    while let Some((id, entered, opacity)) = stack.pop() {
        let Some(node) = ui.node(id) else {
            continue;
        };
        let clip = node.clip.map(snap);
        if !entered {
            for primitive in ui.bar_primitives(id) {
                push(&primitive, opacity, clip);
            }
            continue;
        }
        visited += 1;
        if node.style.layout.display == Display::None {
            continue;
        }
        let opacity = opacity * node.style.paint.opacity.clamp(0.0, 1.0);
        for (primitive, own) in &node.primitives {
            let clip = match own {
                Some(own) => Some(snap(crate::layout::intersect(node.clip, *own))),
                None => clip,
            };
            push(primitive, opacity, clip);
        }
        if matches!(node.element.kind, Kind::Scroll | Kind::List { .. }) {
            stack.push((id, false, opacity));
        }
        stack.extend(
            node.children
                .iter()
                .rev()
                .map(|&child| (child, true, opacity)),
        );
    }
    visited
}
