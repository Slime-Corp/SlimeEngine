//! The canvas: boxes, their shadows, gradients and images, drawn in two dimensions over a target,
//! as an interface draws (`docs/adr/0137-the-canvas.md`).
//!
//! A [`Canvas`] is data alone: the items of a frame, in their order, each image named by its index
//! ([`ImageId`]) in the list of images given when it is drawn. A renderer draws it over a target, or
//! clears the target first where it draws a window ([`Canvas::draw_window`]), with one shader,
//! `canvas.wgsl`, in two pipelines, one whose items lie over the target and one whose items replace
//! what it holds, a window's margins (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`), the items read by their index from the
//! *store*, a storage buffer, or a texture where the device cannot read a storage buffer in both
//! stages of a pipeline, as WebGL2
//! (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`).
//!
//! Several renderers draw it, each with a feature of the crate and a graphics interface of its own,
//! all recording for a host that submits
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`): `CanvasRenderer`,
//! here, with wgpu (`wgpu`, on by default), `vulkan::CanvasRenderer` with Vulkan itself (`vulkan`),
//! `d3d12::CanvasRenderer` with Direct3D 12 itself (`d3d12`, on Windows), `metal::CanvasRenderer`
//! with Metal itself (`metal`, on macOS) and `webgpu::CanvasRenderer` with the browser's WebGPU itself
//! (`webgpu`, on the web). What does not depend on the graphics interface is in `canvas.rs`, which
//! knows no GPU, and is written once: the shapes, the items, the bytes that the shader reads and the
//! draws that they take (`Drawn`).
//!
//! [`ImagePart`] and the writer of values as bytes, `push_f32s`, mirror `slime-render`'s:
//! `uwui-render` leaves the engine's repository with uwui, and cannot depend on its renderer
//! (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`).

#[cfg(feature = "wgpu")]
mod on_wgpu;
#[cfg(any(
    feature = "vulkan",
    all(feature = "d3d12", windows),
    all(feature = "metal", target_os = "macos"),
    all(feature = "webgpu", target_family = "wasm")
))]
pub(crate) mod slots;

use std::fmt::Debug;
use std::ops::Range;
use std::time::Duration;

use slime_color::{LinearColor, linear_to_srgb};

#[cfg(feature = "wgpu")]
pub use on_wgpu::{CanvasRenderer, ItemStore, SHADER};

/// The bytes of a word of the store, four 32-bit values: a texel of the store's texture.
const WORD_SIZE: u64 = 16;

/// The bytes of an item as the shader reads it: nine words.
const ITEM_SIZE: u64 = 9 * WORD_SIZE;
/// The bytes of the frame's values that the shader reads (`canvas.wgsl`'s `Frame`): the target's
/// size, whether colors are encoded, where the transforms start, and the window's edges and radii.
pub(crate) const FRAME_SIZE: u64 = 48;

/// The transforms of the plane that items name, after the items in the store, two words each:
/// the identity alone until uwui's first stage (`docs/debt.md`).
const TRANSFORMS: [[f32; 8]; 1] = [[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0]];

/// The bytes of the transforms in the store.
const TRANSFORMS_SIZE: u64 = TRANSFORMS.len() as u64 * 2 * WORD_SIZE;

/// The vertices that draw an item, two triangles that the shader places from their index alone.
pub(crate) const ITEM_VERTICES: u32 = 6;

/// The most items one canvas draws, on any device: past them, or past what a renderer's store holds
/// where it holds fewer, the last ones are left out, with a warning. A storage buffer of
/// items, 144 bytes an item, grows by powers of two up to 128 MiB, the largest that every device
/// of the engine's floor binds.
pub const MAX_CANVAS_ITEMS: usize = 1 << 19;

/// A rectangle of a target, in its pixels, from its top left corner, y down; fractions of a pixel
/// included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelRect {
    /// The left edge.
    pub x: f32,
    /// The top edge.
    pub y: f32,
    /// The width; nothing is drawn where it is not above zero.
    pub width: f32,
    /// The height; nothing is drawn where it is not above zero.
    pub height: f32,
}

impl PixelRect {
    /// The rectangle of `width` × `height` pixels whose top left corner is (`x`, `y`).
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// The rectangle of edges `edges`: left, top, right, bottom.
    fn from_edges([left, top, right, bottom]: [f32; 4]) -> Self {
        Self::new(left, top, right - left, bottom - top)
    }

    /// Its edges: left, top, right, bottom.
    fn edges(self) -> [f32; 4] {
        [self.x, self.y, self.x + self.width, self.y + self.height]
    }

    /// Whether it holds no pixel, or holds a value that is not finite.
    fn is_empty(self) -> bool {
        !(self.width > 0.0 && self.height > 0.0 && self.edges().iter().all(|edge| edge.is_finite()))
    }
}

/// The radii of a box's corners, in pixels: top left, top right, bottom right, bottom left. Each is
/// made no larger than half the box's shorter side.
pub type Radii = [f32; 4];

/// A box: a rectangle with rounded corners, filled, and bordered inside its edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasBox {
    /// Where it lies.
    pub rect: PixelRect,
    /// The radii of its corners.
    pub radii: Radii,
    /// Its fill, inside its border.
    pub fill: LinearColor,
    /// Its border's width, in pixels, inside its edges: none at 0. Its inner corners are rounded by
    /// the outer radii less the width.
    pub border_width: f32,
    /// Its border's color.
    pub border: LinearColor,
    /// The rectangle outside which it is not drawn; none for the whole target.
    pub clip: Option<PixelRect>,
}

/// A box filled with a gradient: a rectangle with rounded corners, its corners' colors mixed across
/// it, each point's the mix of the four by its place, as the target mixes colors: on their sRGB
/// encoding into an sRGB target or one of 8 bits a channel, as CSS mixes a gradient, linear into
/// one of floats (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`). It has no border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasGradient {
    /// Where it lies.
    pub rect: PixelRect,
    /// The radii of its corners.
    pub radii: Radii,
    /// Its corners' colors: top left, top right, bottom right, bottom left.
    pub corners: [LinearColor; 4],
    /// The rectangle outside which it is not drawn; none for the whole target.
    pub clip: Option<PixelRect>,
}

/// The shadow that a box casts, drawn under it: the box, moved, grown and blurred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasShadow {
    /// The box that casts it.
    pub rect: PixelRect,
    /// The radii of the box's corners.
    pub radii: Radii,
    /// The shadow's color, its alpha its darkness where it is whole.
    pub color: LinearColor,
    /// How far the shadow lies from the box, in pixels, right and down.
    pub offset: [f32; 2],
    /// How far its edge fades, in pixels: twice the standard deviation of the Gaussian that
    /// blurs it, as CSS's `box-shadow` measures it; a sharp edge at 0.
    pub blur: f32,
    /// How much larger than the box the shadow is on each side, in pixels, before the blur;
    /// smaller where it is negative. Its corners' radii grow by as much, a square corner staying
    /// square, as CSS's `box-shadow` grows them.
    pub spread: f32,
    /// Whether the box that casts it is opaque and drawn over it next: the shadow is then drawn
    /// around the box alone, never under it, where nothing of it would show.
    pub covered: bool,
    /// The rectangle outside which it is not drawn; none for the whole target.
    pub clip: Option<PixelRect>,
}

/// A window that an interface draws itself, its frame's margins around it: its rounded rectangle,
/// filled with its color, the shadows that it casts into the margins, and what is drawn after it
/// kept within it ([`Canvas::draw_window`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasWindow<'a> {
    /// The window: the target less its margins, taken in the whole pixels that it covers whole.
    pub rect: PixelRect,
    /// The radii of its corners.
    pub radii: Radii,
    /// Its color, opaque, which fills it.
    pub background: LinearColor,
    /// The shadows that it casts, drawn in order, each over the one before: their boxes, radii and
    /// clips are the window's own and are not read.
    pub shadows: &'a [CanvasShadow],
    /// The whole target, its margins included, which is cleared.
    pub bounds: PixelRect,
}

/// The image that an [`ImageQuad`] draws: its index in the list of images that a renderer is given
/// with the canvas, `ImageId(0)` the first. A canvas holds no image: the same
/// canvas may be drawn with other images of the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageId(pub u32);

/// How an image's texels are drawn: the display list's own kinds. Of [`ImageKind::Coverage`], the
/// red of each texel is how much of it a shape covers, drawn in the quad's color, as a glyph is.
pub use uwui::display::ImageKind;

/// A part of an image, in fractions of the whole image's width and height, from its top left
/// corner; [`ImagePart::WHOLE`] is the whole image. What an [`ImageQuad`] shows of its image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImagePart {
    /// The part's left edge, from 0 at the image's left edge to 1 at its right.
    pub x: f32,
    /// The part's top edge, from 0 at the image's top edge to 1 at its bottom.
    pub y: f32,
    /// The part's width, positive, a fraction of the image's width.
    pub width: f32,
    /// The part's height, positive, a fraction of the image's height.
    pub height: f32,
}

impl ImagePart {
    /// The whole image.
    pub const WHOLE: Self = Self {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    };
}

/// A part of an image drawn into a rectangle of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageQuad {
    /// Where it is drawn.
    pub rect: PixelRect,
    /// The image.
    pub image: ImageId,
    /// The part of the image drawn, read at its first level, its own texels, filtered between them:
    /// an image drawn much smaller than it is shows steps.
    pub part: ImagePart,
    /// How its texels are drawn.
    pub kind: ImageKind,
    /// The color of a coverage, or, of an image of colors, its alpha alone, which fades it.
    pub color: LinearColor,
    /// The rectangle outside which it is not drawn; none for the whole target.
    pub clip: Option<PixelRect>,
}

/// What an interface draws in a frame: boxes, shadows, gradients and images, in the order they are
/// added, each over what was added before it, each clipped to its rectangle; a window first, if it draws one ([`Canvas::draw_window`]), the
/// target cleared with its color, every item after it kept within it. Coordinates are the target's
/// pixels, from its top left corner, y down. It is data alone: its images are named by their index
/// in the list given when it is drawn ([`ImageId`]).
#[derive(Debug, Default)]
pub struct Canvas {
    items: Vec<Item>,
    /// The image of each item, if it has one, beside it.
    item_images: Vec<Option<ImageId>>,
    /// The color that the target is cleared with before the items, straight; none where they are
    /// drawn over what it holds.
    clear: Option<LinearColor>,
    /// How many of the first items replace what lies under them rather than lie over it: the
    /// margins of a window drawn first ([`Canvas::draw_window`]).
    replacing: usize,
    /// The window that the items added since [`Canvas::draw_window`], or
    /// [`Canvas::keep_within`], lie within: its edges and its corners' radii.
    window: Option<([f32; 4], [f32; 4])>,
}

/// An item as the shader reads it.
#[derive(Clone, Copy, Debug)]
struct Item {
    quad: [f32; 4],
    shape: [f32; 4],
    radii: [f32; 4],
    /// The fill, or the shadow's or the quad's color, straight: not multiplied by its alpha, which
    /// [`store_bytes`] does, as the target mixes colors.
    color: [f32; 4],
    /// A box's border's color, straight; a shadow's exponents (`canvas.wgsl`).
    border: [f32; 4],
    uv: [f32; 4],
    clip: [f32; 4],
    widths: [f32; 4],
    /// What the item is, the index of its transform and that of its layer: the identity and the
    /// root's until Stage 7 (`docs/adr/0132-the-engines-ui-framework.md`); then [`MASKED`] for an
    /// item kept within the canvas's window, 0 otherwise.
    kind: [u32; 4],
}

const BOX: u32 = 0;
const SHADOW: u32 = 1;
const COVERAGE: u32 = 2;
const IMAGE: u32 = 3;
/// A gradient keeps its corners' colors in `color`, `border`, `uv` and `widths` (`canvas.wgsl`).
const GRADIENT: u32 = 4;
/// The flag of an item kept within the canvas's window and its rounded corners (`canvas.wgsl`).
const MASKED: u32 = 1;

/// No color.
const TRANSPARENT: LinearColor = LinearColor::rgba(0.0, 0.0, 0.0, 0.0);

/// A clip that holds every pixel.
const NO_CLIP: [f32; 4] = [-f32::MAX, -f32::MAX, f32::MAX, f32::MAX];

impl Canvas {
    /// An empty canvas.
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws the box `shape`. A box of no pixel, or whose rectangle is not finite, draws nothing.
    pub fn draw_box(&mut self, shape: &CanvasBox) {
        if shape.rect.is_empty() {
            return;
        }
        let edges = shape.rect.edges();
        let width = shape.border_width.max(0.0);
        self.push(
            Item {
                quad: outward(edges),
                shape: edges,
                radii: radii(shape.radii, shape.rect),
                color: straight(shape.fill),
                border: straight(shape.border),
                uv: [0.0; 4],
                clip: clip(shape.clip),
                widths: [width, 0.0, 0.0, 0.0],
                kind: [BOX, 0, 0, 0],
            },
            None,
        );
    }

    /// Draws the gradient `shape`. A gradient of no pixel, or whose rectangle is not finite, draws
    /// nothing.
    pub fn draw_gradient(&mut self, shape: &CanvasGradient) {
        if shape.rect.is_empty() {
            return;
        }
        let edges = shape.rect.edges();
        let [top_left, top_right, bottom_right, bottom_left] = shape.corners.map(straight);
        self.push(
            Item {
                quad: outward(edges),
                shape: edges,
                radii: radii(shape.radii, shape.rect),
                color: top_left,
                border: top_right,
                uv: bottom_right,
                clip: clip(shape.clip),
                widths: bottom_left,
                kind: [GRADIENT, 0, 0, 0],
            },
            None,
        );
    }

    /// Draws the shadow `shadow`. A shadow of a box of no pixel, or that the spread leaves
    /// without one, draws nothing.
    ///
    /// The box blurred by a Gaussian is Raph Levien's approximation of it, whose error against the
    /// box blurred exactly, measured in the alpha of a shadow whose own is 1, is at most: 0.015 for
    /// a square of 24 pixels, its corners of 4, blurred by 8; 0.03 for a panel of 48 × 16, its
    /// corners of 6, blurred by 6; 0.04 for a box of 40 × 24 of corners of 12 and 0; 0.02 for a
    /// box of 8 pixels blurred by 12; and 0.06 for a circle of 32 pixels blurred by 10, the worst
    /// that the canvas's tests found, a blur nearing the radius. The blur also counts a pixel's
    /// own width, so that one of less than a pixel is drawn smooth; a blur of 0, or one that is not
    /// a number, draws a sharp edge, as a box's, and an infinite one nothing.
    ///
    /// A shadow [`covered`](CanvasShadow::covered) by its box is drawn as up to eight items around
    /// it, which never overlap: four strips outside the box and the squares of its corners, so that
    /// its pixels are the ring's alone, not the box's.
    pub fn draw_shadow(&mut self, shadow: &CanvasShadow) {
        let Some(item) = shadow_item(shadow) else {
            return;
        };
        let hole = inward(shadow.rect.edges());
        let [left, top, right, bottom] = item.quad;
        // Around a hole that the shadow's quad holds whole; drawn whole where its offset or its
        // spread takes the box out of it.
        let held = hole[0] < hole[2]
            && hole[1] < hole[3]
            && hole[0] >= left
            && hole[1] >= top
            && hole[2] <= right
            && hole[3] <= bottom;
        if shadow.covered && held {
            for piece in around(item.quad, hole, whole_radii(shadow.radii, hole)) {
                self.push(
                    Item {
                        clip: intersect(item.clip, piece),
                        ..item
                    },
                    None,
                );
            }
        } else {
            self.push(item, None);
        }
    }

    /// Draws `window` first, before every other item: clears the target with its color, draws its
    /// shadows around it, the first one replacing the color there, so that its margins hold the
    /// shadows alone, transparent beyond them, then its rounded corners; and keeps every item
    /// added after it within it, its corners rounded. Its fill costs nothing beyond the clear: only
    /// the margins and the squares of its corners are drawn. Its rect is taken in whole pixels,
    /// those that it covers whole, and its radii are rounded up to whole pixels, so that what its
    /// margins replace and what its corners draw again meet on whole pixels.
    ///
    /// A canvas that holds items already draws it over them: its color fills it whole, and its
    /// shadows lie over what its margins held.
    pub fn draw_window(&mut self, window: &CanvasWindow<'_>) {
        let rect = PixelRect::from_edges(inward(window.rect.edges()));
        if rect.is_empty() {
            return;
        }
        let first = self.items.is_empty();
        let edges = rect.edges();
        let corners = whole_radii(window.radii, edges);
        let bounds = window.bounds.edges();
        let pieces = around(bounds, edges, corners);
        if first {
            self.clear = Some(window.background);
            // The first shadow replaces the window's color in the margins; a transparent one where
            // it gives none or draws nothing.
            let transparent = CanvasShadow {
                rect,
                radii: corners,
                color: TRANSPARENT,
                offset: [0.0; 2],
                blur: 0.0,
                spread: 0.0,
                covered: true,
                clip: None,
            };
            let cast = window
                .shadows
                .first()
                .and_then(|shadow| {
                    shadow_item(&CanvasShadow {
                        rect,
                        radii: corners,
                        covered: true,
                        clip: None,
                        ..*shadow
                    })
                })
                .or_else(|| shadow_item(&transparent));
            if let Some(item) = cast {
                for piece in pieces {
                    self.push(
                        Item {
                            quad: piece,
                            clip: piece,
                            ..item
                        },
                        None,
                    );
                }
            }
            self.replacing = self.items.len();
        }
        let rest = if first {
            window.shadows.get(1..).unwrap_or_default()
        } else {
            window.shadows
        };
        for shadow in rest {
            self.draw_shadow(&CanvasShadow {
                rect,
                radii: corners,
                covered: true,
                clip: Some(window.bounds),
                ..*shadow
            });
        }
        let fill = CanvasBox {
            rect,
            radii: corners,
            fill: window.background,
            border_width: 0.0,
            border: TRANSPARENT,
            clip: None,
        };
        if first {
            // Its corners alone: the clear filled the rest.
            for corner in corner_squares(edges, corners) {
                self.draw_box(&CanvasBox {
                    clip: Some(PixelRect::from_edges(corner)),
                    ..fill
                });
            }
        } else {
            self.draw_box(&fill);
        }
        self.window = Some((edges, corners));
    }

    /// Keeps every item added after it within `rect` and its corners of these `radii`, as
    /// [`Canvas::draw_window`] keeps those of the window that it draws, rounded to the same whole
    /// pixels, and draws nothing itself: for a canvas drawn over the image of a window that
    /// another drew. Within a rectangle of no pixel, nothing is drawn.
    pub fn keep_within(&mut self, rect: PixelRect, radii: Radii) {
        let edges = inward(rect.edges());
        self.window = Some((edges, whole_radii(radii, edges)));
    }

    /// Draws a part of an image, the one that `quad.image` names in the list that the canvas is
    /// drawn with. A quad of no pixel draws nothing.
    pub fn draw_image(&mut self, quad: &ImageQuad) {
        if quad.rect.is_empty() {
            return;
        }
        let edges = quad.rect.edges();
        let kind = match quad.kind {
            ImageKind::Coverage => COVERAGE,
            ImageKind::Color => IMAGE,
            // A kind of image that uwui gained and that the canvas does not draw yet.
            _ => return,
        };
        self.push(
            Item {
                quad: edges,
                shape: edges,
                radii: [0.0; 4],
                color: straight(quad.color),
                border: [0.0; 4],
                uv: [
                    quad.part.x,
                    quad.part.y,
                    quad.part.x + quad.part.width,
                    quad.part.y + quad.part.height,
                ],
                clip: clip(quad.clip),
                widths: [0.0; 4],
                kind: [kind, 0, 0, 0],
            },
            Some(quad.image),
        );
    }

    /// How many items it draws.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether it draws nothing: no item, and no window's clear.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.clear.is_none()
    }

    /// Adds `item`, its quad cut down to the pixels that its clip holds in part: none, or a clip
    /// that is empty, and it is left out. An image's coordinates follow its quad's edges.
    fn push(&mut self, mut item: Item, image: Option<ImageId>) {
        if let Some((window, _)) = self.window {
            item.clip = intersect(item.clip, window);
            item.kind[3] = MASKED;
        }
        let [left, top, right, bottom] = item.quad;
        if !(item.clip[0] < item.clip[2] && item.clip[1] < item.clip[3]) {
            return;
        }
        let clip = outward(item.clip);
        let quad = [
            left.max(clip[0]),
            top.max(clip[1]),
            right.min(clip[2]),
            bottom.min(clip[3]),
        ];
        if !(quad[0] < quad[2] && quad[1] < quad[3]) {
            return;
        }
        if image.is_some() {
            let [u0, v0, u1, v1] = item.uv;
            let u = |x: f32| u0 + (u1 - u0) * (x - left) / (right - left);
            let v = |y: f32| v0 + (v1 - v0) * (y - top) / (bottom - top);
            item.uv = [u(quad[0]), v(quad[1]), u(quad[2]), v(quad[3])];
        }
        item.quad = quad;
        self.items.push(item);
        self.item_images.push(image);
    }

    /// The canvas as a renderer whose store holds `max_items` items draws it, given `images`
    /// images.
    ///
    /// # Panics
    ///
    /// If an item drawn reads an [`ImageId`] that is not below `images`.
    pub(crate) fn drawn(&self, max_items: usize, images: usize) -> Drawn<'_> {
        let count = self.items.len().min(max_items);
        let batches = self.batches(count);
        // The image of a run is the image of each of its items that reads one.
        if let Some(ImageId(missing)) = batches
            .iter()
            .filter_map(|batch| batch.image)
            .find(|image| image.0 as usize >= images)
        {
            panic!(
                "an item of the canvas reads image {missing}, beyond the images given ({images})"
            );
        }
        Drawn {
            items: &self.items[..count],
            left_out: self.items.len() - count,
            batches,
            clear: self.clear,
            window: self.window,
        }
    }

    /// The runs of items that one draw takes: those that read one image, or none, in a row, the
    /// items that replace what lies under them in runs of their own.
    fn batches(&self, count: usize) -> Vec<Batch> {
        let mut batches: Vec<Batch> = Vec::new();
        for (index, &image) in (0..).zip(&self.item_images[..count]) {
            let replaces = (index as usize) < self.replacing;
            match batches.last_mut() {
                Some(batch)
                    if batch.replaces == replaces
                        && (image.is_none() || batch.image == image || batch.image.is_none()) =>
                {
                    batch.items.end = index + 1;
                    if batch.image.is_none() {
                        batch.image = image;
                    }
                }
                _ => batches.push(Batch {
                    items: index..index + 1,
                    image,
                    replaces,
                }),
            }
        }
        batches
    }
}

/// A canvas as a renderer draws it, the same for every graphics interface: a pass that clears its
/// target first or keeps what it holds, the bytes that the shader reads, and the draws, in their
/// order. The shader is given, by their roles: the frame's values, the store, whose length is its
/// bytes', one image for each draw and one sampler. What the bytes hold, and how many they are, is
/// known here alone: a renderer hands them to the GPU whole. Nothing here waits for the GPU, nor
/// says how a renderer reaches it.
pub(crate) struct Drawn<'c> {
    /// The items drawn.
    items: &'c [Item],
    /// How many items were left out, past what the renderer's store holds.
    pub(crate) left_out: usize,
    /// The draws.
    pub(crate) batches: Vec<Batch>,
    clear: Option<LinearColor>,
    window: Option<([f32; 4], [f32; 4])>,
}

/// A run of items that one draw takes: [`ITEM_VERTICES`] vertices an item, without a buffer of them,
/// the first of the item `i` numbered `i` times as many, by which the shader finds the item.
pub(crate) struct Batch {
    /// The items, by their index in the store.
    pub(crate) items: Range<u32>,
    /// The image that its items read, if one does: an index below the images given.
    pub(crate) image: Option<ImageId>,
    /// Whether its items replace what lies under them, rather than lie over it.
    pub(crate) replaces: bool,
}

impl Drawn<'_> {
    /// How many items it draws.
    pub(crate) fn count(&self) -> usize {
        self.items.len()
    }

    /// Whether some of its items replace what lies under them, in a pipeline of their own.
    pub(crate) fn replaces(&self) -> bool {
        self.batches.iter().any(|batch| batch.replaces)
    }

    /// Whether it draws anything: an item, or a color over the whole target.
    #[cfg(any(
        feature = "vulkan",
        all(feature = "d3d12", windows),
        all(feature = "metal", target_os = "macos"),
        all(feature = "webgpu", target_family = "wasm")
    ))]
    pub(crate) fn draws(&self) -> bool {
        self.count() > 0 || self.clear.is_some()
    }

    /// The color that the target is cleared with first, as the target mixes colors; none where it
    /// keeps what it holds.
    pub(crate) fn clear(&self, encode: bool) -> Option<[f32; 4]> {
        self.clear.map(|color| mixed(straight(color), encode))
    }

    /// The bytes of the store, as the shader reads them ([`store_bytes`]).
    pub(crate) fn store(&self, encode: bool) -> Vec<u8> {
        store_bytes(self.items, encode)
    }

    /// The frame's values, `canvas.wgsl`'s `Frame`, for a target of `size` pixels.
    pub(crate) fn frame(&self, size: [u32; 2], encode: bool) -> Vec<u8> {
        let mut frame = Vec::with_capacity(FRAME_SIZE as usize);
        let [width, height] = size.map(|side| side as f32);
        push_f32s(&mut frame, &[width, height, if encode { 1.0 } else { 0.0 }]);
        let transforms = u32::try_from(self.items.len() as u64 * ITEM_SIZE / WORD_SIZE)
            .expect("within MAX_CANVAS_ITEMS");
        frame.extend_from_slice(&transforms.to_le_bytes());
        let (window, window_radii) = self.window.unwrap_or_default();
        push_f32s(&mut frame, &window);
        push_f32s(&mut frame, &window_radii);
        frame
    }

    /// Says once for each renderer, whose `warned` it is, that a canvas draws more items than the
    /// `max_items` of its store.
    pub(crate) fn warn_of_items(&self, max_items: usize, warned: &mut bool) {
        if self.left_out > 0 && !*warned {
            tracing::warn!(
                left_out = self.left_out,
                "a canvas draws more than {max_items} items: the last ones are left out (said once \
                 per renderer)"
            );
            *warned = true;
        }
    }
}

/// Refuses a target that a renderer of targets of the format `renderer` cannot draw into: one of
/// another format, `target`, or of several `samples` a pixel.
///
/// # Panics
///
/// For either: a program that gives one has a bug.
pub(crate) fn check_target<F: PartialEq + Debug>(renderer: F, target: F, samples: u32) {
    assert!(
        target == renderer,
        "the renderer draws canvases into {renderer:?} targets, not into one of {target:?}"
    );
    assert!(
        samples == 1,
        "a canvas draws into targets of one sample per pixel, not of {samples}"
    );
}

/// The most items that a store of `words` words holds with the transforms, [`MAX_CANVAS_ITEMS`] at
/// most.
#[cfg(feature = "wgpu")]
fn items_within(words: u64) -> usize {
    let items = (words - TRANSFORMS_SIZE / WORD_SIZE) / (ITEM_SIZE / WORD_SIZE);
    usize::try_from(items).map_or(MAX_CANVAS_ITEMS, |items| items.min(MAX_CANVAS_ITEMS))
}

/// The bytes that a store grown to hold `length` bytes takes: a power of two, so that a canvas that
/// grows little by little makes it grow seldom, and 64 items at least.
pub(crate) fn grown_size(length: u64) -> u64 {
    length.next_power_of_two().max(ITEM_SIZE * 64)
}

/// `color`, its components made no less than 0 and its alpha no more than 1.
fn straight(color: LinearColor) -> [f32; 4] {
    [
        color.r.max(0.0),
        color.g.max(0.0),
        color.b.max(0.0),
        color.a.clamp(0.0, 1.0),
    ]
}

/// `color`, straight, as the shader lays it over the target: multiplied by its alpha, and
/// sRGB-encoded first, each component no more than 1, if `encode`.
fn mixed(color: [f32; 4], encode: bool) -> [f32; 4] {
    let [r, g, b, alpha] = color;
    let value = |component: f32| {
        if encode {
            linear_to_srgb(component.min(1.0))
        } else {
            component
        }
    };
    [value(r) * alpha, value(g) * alpha, value(b) * alpha, alpha]
}

/// `radii`, each made no larger than half the shorter side of `rect`, and not negative: 0 where it
/// is not a number.
fn radii(radii: Radii, rect: PixelRect) -> [f32; 4] {
    let largest = rect.width.min(rect.height) / 2.0;
    radii.map(|radius| radius.max(0.0).min(largest))
}

fn clip(clip: Option<PixelRect>) -> [f32; 4] {
    clip.map_or(NO_CLIP, PixelRect::edges)
}

/// `edges` grown to whole pixels: those whose centre lies less than half a pixel outside them, and
/// which a shape or a clip that ends there covers in part, are then inside.
fn outward(edges: [f32; 4]) -> [f32; 4] {
    [
        edges[0].floor(),
        edges[1].floor(),
        edges[2].ceil(),
        edges[3].ceil(),
    ]
}

/// The item that draws `shadow` whole, over its box and three deviations around it; none for a
/// shadow that draws nothing.
fn shadow_item(shadow: &CanvasShadow) -> Option<Item> {
    let spread = shadow.spread;
    let rect = PixelRect::new(
        shadow.rect.x + shadow.offset[0] - spread,
        shadow.rect.y + shadow.offset[1] - spread,
        shadow.rect.width + 2.0 * spread,
        shadow.rect.height + 2.0 * spread,
    );
    if shadow.rect.is_empty() || rect.is_empty() || shadow.blur == f32::INFINITY {
        return None;
    }
    let sigma = shadow.blur.max(0.0) / 2.0;
    // Three deviations beyond the box, where the Gaussian leaves nothing to see.
    let reach = 3.0 * sigma;
    let edges = rect.edges();
    let corners = radii(
        shadow
            .radii
            .map(|radius| if radius > 0.0 { radius + spread } else { 0.0 }),
        rect,
    );
    // Raph Levien's approximation, as `canvas.wgsl` reads it. Its deviation is the Gaussian's
    // times √2, widened by a pixel's own, whose variance is 1/12, so that a blur thinner than a
    // pixel is drawn smooth; none for a sharp shadow, whose box is then drawn as a box is.
    let deviation = if sigma > 0.0 {
        (2.0 * sigma * sigma + 1.0 / 6.0).sqrt()
    } else {
        0.0
    };
    let (width, height) = (rect.width, rect.height);
    let shorter = width.min(height);
    let largest = shorter / 2.0;
    let mut radius = [0.0; 4];
    let mut exponent = [2.0; 4];
    for (corner, &corner_radius) in corners.iter().enumerate() {
        let r0 = corner_radius.hypot(1.15 * deviation).min(largest);
        radius[corner] = corner_radius.hypot(2.0 * deviation).min(largest);
        if r0 > 0.0 {
            exponent[corner] = 2.0 * radius[corner] / r0;
        }
    }
    // The longer side pulled in, the box made less long, as a blur makes it look.
    let (mut long_width, mut long_height) = (width, height);
    let mut scale = 1.0;
    if deviation > 0.0 {
        let fade = |side: f32| (-(0.5 * side / deviation).powi(2)).exp();
        let delta = 1.25 * deviation * (fade(width) - fade(height));
        long_width += delta.min(0.0);
        long_height -= delta.max(0.0);
        let mean_radius = corners.iter().sum::<f32>() / 4.0;
        scale = 0.5 * erf(0.5 * (long_width.max(long_height) - 0.5 * mean_radius) / deviation);
    }
    let center = [(edges[0] + edges[2]) / 2.0, (edges[1] + edges[3]) / 2.0];
    Some(Item {
        quad: outward([
            edges[0] - reach,
            edges[1] - reach,
            edges[2] + reach,
            edges[3] + reach,
        ]),
        shape: [
            center[0] - long_width / 2.0,
            center[1] - long_height / 2.0,
            center[0] + long_width / 2.0,
            center[1] + long_height / 2.0,
        ],
        radii: radius,
        color: straight(shadow.color),
        border: exponent,
        uv: exponent.map(|exponent| 1.0 / exponent),
        clip: clip(shadow.clip),
        widths: [
            shorter,
            scale,
            if deviation > 0.0 {
                1.0 / deviation
            } else {
                0.0
            },
            0.0,
        ],
        kind: [SHADOW, 0, 0, 0],
    })
}

/// `edges` shrunk to whole pixels: those that they cover whole.
fn inward(edges: [f32; 4]) -> [f32; 4] {
    [
        edges[0].ceil(),
        edges[1].ceil(),
        edges[2].floor(),
        edges[3].floor(),
    ]
}

/// The edges that both `a` and `b` hold.
fn intersect(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

/// The radii `corners` of the box of edges `edges`, made no larger than half its shorter side, then
/// rounded up to whole pixels, within the whole pixels of that half: the squares of its corners lie
/// on whole pixels, and hold its arcs.
fn whole_radii(corners: Radii, edges: [f32; 4]) -> [f32; 4] {
    let rect = PixelRect::from_edges(edges);
    let half = (rect.width.min(rect.height) / 2.0).floor();
    radii(corners, rect).map(|radius| radius.ceil().min(half))
}

/// The squares of the corners of the box of edges `edges` and radii `radii`, each its corner's
/// radius wide: top left, top right, bottom right, bottom left.
fn corner_squares(edges: [f32; 4], radii: [f32; 4]) -> [[f32; 4]; 4] {
    let [left, top, right, bottom] = edges;
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    [
        [left, top, left + top_left, top + top_left],
        [right - top_right, top, right, top + top_right],
        [right - bottom_right, bottom - bottom_right, right, bottom],
        [left, bottom - bottom_left, left + bottom_left, bottom],
    ]
}

/// What of `bounds` lies outside the box of edges `hole` and radii `radii` or in its corners'
/// squares, as eight pieces that never overlap: the strips above and below it across `bounds`, those
/// beside it, and the squares of its corners. A piece that holds nothing is empty, its right or
/// bottom edge not beyond its left or top.
fn around(bounds: [f32; 4], hole: [f32; 4], radii: [f32; 4]) -> [[f32; 4]; 8] {
    let [left, top, right, bottom] = bounds;
    let [hole_left, hole_top, hole_right, hole_bottom] = intersect(hole, bounds);
    let [tl, tr, br, bl] = corner_squares([hole_left, hole_top, hole_right, hole_bottom], radii);
    [
        [left, top, right, hole_top],
        [left, hole_bottom, right, bottom],
        [left, hole_top, hole_left, hole_bottom],
        [hole_right, hole_top, right, hole_bottom],
        tl,
        tr,
        br,
        bl,
    ]
}

/// The error function, as `canvas.wgsl` computes it.
fn erf(x: f32) -> f32 {
    let y = x.clamp(-10.0, 10.0) * std::f32::consts::FRAC_2_SQRT_PI;
    let yy = y * y;
    let z = y + (0.24295 + (0.03395 + 0.0104 * yy) * yy) * (y * yy);
    z / (1.0 + z * z).sqrt()
}

/// A format of the targets that the canvas draws into, on the paths that call a graphics interface
/// themselves: each names its own formats so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetFormat {
    /// Red, green, blue and alpha, of 8 bits each: colors are written encoded as sRGB.
    Rgba8Unorm,
    /// The same, encoded as sRGB by the GPU: drawn into without its encoding, the colors encoded
    /// first, so that they mix as sRGB values.
    Rgba8UnormSrgb,
    /// Blue, green, red and alpha, as [`TargetFormat::Rgba8Unorm`].
    Bgra8Unorm,
    /// Blue, green, red and alpha, as [`TargetFormat::Rgba8UnormSrgb`].
    Bgra8UnormSrgb,
    /// Floats of 16 bits: colors mix linearly.
    Rgba16Float,
}

#[cfg(any(
    feature = "vulkan",
    all(feature = "d3d12", windows),
    all(feature = "metal", target_os = "macos"),
    all(feature = "webgpu", target_family = "wasm")
))]
impl TargetFormat {
    /// Whether the canvas encodes its colors as sRGB before they mix.
    pub(crate) fn encodes(self) -> bool {
        self != Self::Rgba16Float
    }
}

/// What a renderer drew of a canvas, and what it cost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasStats {
    /// The items drawn.
    pub items: usize,
    /// The items left out, past what the renderer's store holds, [`MAX_CANVAS_ITEMS`] at most.
    pub left_out: usize,
    /// The draws it took: one per run of items that read one image.
    pub draws: usize,
    /// The render passes it took: one, none for a canvas that draws nothing, but over a target that
    /// holds nothing to keep, which a pass clears. Each boundary between passes costs the GPU a wait,
    /// which the interface's budget counts
    /// (`docs/adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md`).
    pub passes: usize,
    /// How long a canvas took on the GPU: the latest that the renderer drew whose time came back, a
    /// few canvases ago, which is not this frame's total where it draws several; none where the
    /// device does not time passes (wgpu's `TIMESTAMP_QUERY`, a queue family of Vulkan's without
    /// timestamps, a host of Direct3D 12's that has none timed, a browser without
    /// `timestamp-query`), and with Metal itself.
    pub gpu_time: Option<Duration>,
}

/// The store's bytes, as the shader reads them, little-endian: `items`, their colors mixed as the
/// target mixes them ([`mixed`]), sRGB-encoded if `encode`, then the transforms.
fn store_bytes(items: &[Item], encode: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(items.len() * ITEM_SIZE as usize + TRANSFORMS_SIZE as usize);
    // Items in a row often share their colors, as the glyphs of a text do: each is mixed once.
    let mut last = [([f32::NAN; 4], [0.0; 4]); 2];
    let mut mix = |color: [f32; 4], slot: usize| {
        if color != last[slot].0 {
            last[slot] = (color, mixed(color, encode));
        }
        last[slot].1
    };
    for item in items {
        let gradient = item.kind[0] == GRADIENT;
        let border = match item.kind[0] {
            BOX => mix(item.border, 1),
            GRADIENT => mixed(item.border, encode),
            _ => item.border,
        };
        // A gradient's corners are colors, mixed as the target mixes them.
        let (uv, widths) = if gradient {
            (mixed(item.uv, encode), mixed(item.widths, encode))
        } else {
            (item.uv, item.widths)
        };
        // The item's bytes laid out in place, then appended at once: as fast however the
        // compiler inlines a vector's growth.
        let mut laid_out = [0; ITEM_SIZE as usize];
        let floats = [
            item.quad,
            item.shape,
            item.radii,
            mix(item.color, 0),
            border,
            uv,
            item.clip,
            widths,
        ];
        let (words, kind) = laid_out.as_chunks_mut::<4>().0.split_at_mut(32);
        for (word, value) in words.iter_mut().zip(floats.as_flattened()) {
            *word = value.to_le_bytes();
        }
        for (word, value) in kind.iter_mut().zip(item.kind) {
            *word = value.to_le_bytes();
        }
        bytes.extend_from_slice(&laid_out);
    }
    push_f32s(&mut bytes, TRANSFORMS.as_flattened());
    bytes
}

/// Appends `values` as little-endian 32-bit floats.
fn push_f32s(bytes: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader kept for Metal checks none of its reads of the store (`tests/shader_metal.rs`):
    /// each must lie within what is written.
    #[test]
    fn the_shader_reads_nothing_past_the_store() {
        let mut canvas = Canvas::new();
        let rect = PixelRect::new(8.0, 8.0, 40.0, 40.0);
        let shadow = CanvasShadow {
            rect,
            radii: [6.0; 4],
            color: LinearColor::BLACK,
            offset: [0.0, 2.0],
            blur: 8.0,
            spread: 1.0,
            covered: true,
            clip: None,
        };
        canvas.draw_window(&CanvasWindow {
            rect,
            radii: [6.0; 4],
            background: LinearColor::WHITE,
            shadows: &[shadow],
            bounds: PixelRect::new(0.0, 0.0, 64.0, 64.0),
        });
        canvas.draw_shadow(&shadow);
        canvas.draw_box(&CanvasBox {
            rect,
            radii: [0.0; 4],
            fill: LinearColor::WHITE,
            border_width: 1.0,
            border: LinearColor::BLACK,
            clip: None,
        });
        canvas.draw_gradient(&CanvasGradient {
            rect,
            radii: [0.0; 4],
            corners: [LinearColor::WHITE; 4],
            clip: None,
        });
        for (index, kind) in [(0, ImageKind::Coverage), (1, ImageKind::Color)] {
            canvas.draw_image(&ImageQuad {
                rect,
                image: ImageId(index),
                part: ImagePart::WHOLE,
                kind,
                color: LinearColor::WHITE,
                clip: None,
            });
        }
        // Whole, then cut by a store that holds fewer items than it draws.
        for max_items in [MAX_CANVAS_ITEMS, 3] {
            let drawn = canvas.drawn(max_items, 2);
            let store = drawn.store(true);
            let words: Vec<[u32; 4]> = store
                .as_chunks::<16>()
                .0
                .iter()
                .map(|word| {
                    let values = word.as_chunks::<4>().0;
                    std::array::from_fn(|at| u32::from_le_bytes(values[at]))
                })
                .collect();
            let frame = drawn.frame([64, 64], true);
            let transforms = u32::from_le_bytes(frame[12..16].try_into().expect("a word"));
            let item_words = (ITEM_SIZE / WORD_SIZE) as u32;
            for batch in &drawn.batches {
                for item in batch.items.clone() {
                    // Its last word is its kind, which names its transform.
                    let last = item * item_words + item_words - 1;
                    assert!(last < transforms, "item {item} of {max_items}");
                    let transform = transforms + words[last as usize][1] * 2;
                    assert!((transform as usize + 1) < words.len(), "item {item}");
                }
            }
        }
    }
}
