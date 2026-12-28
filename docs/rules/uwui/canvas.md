# The canvas and its display list

Concerns: `crates/uwui-render`, `crates/uwui/src/display.rs`, `crates/uwui/src/paint.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What draws an interface once its [tree](tree.md) is laid out. The *display list*, which the crate `uwui` gives, says what a
frame shows: boxes, their shadows, texts and parts of images, each cut to a rectangle, its *clip*. The crate `uwui-render` turns
it into a *canvas*, whose *items* the GPU draws over a *target*, a window's image or a texture; each letter of a text is an
[image](text.md) there.

## The display list

- **It is data alone:** it knows no GPU, borrows nothing and may be sent to another thread, so that a frame built on one is
  drawn on another. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **Its order is kept:** each item lies over those before it, and nothing reorders them. One draw takes each run of items that
  read one image; items that read none join any run. ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))
- **Its coordinates are the screen's pixels:** an interface is laid out at the screen's scale.
  ([ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **What a frame sends is bounded by what shows,** whatever the tree holds: one item for each box, shadow, gradient, image and
  letter that shows, or a few for a shadow drawn around its box. What a clip hides whole is left out, a shadow judged with its
  blur, a text with the letters that pass its box.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md),
  [U1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#u1--two-faults-of-uwui-settled-before-the-prototype))
- **An image is named by a key** that the program chooses as it builds the list. As it draws the list, it gives the image of
  each key: a texture, or what a view drew. ([ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **Each item names a transform and a layer,** though only the identity and the root exist. They keep a place for what games
  ask, which then changes neither the list nor the shader: do not remove them as unused.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))

## The canvas

- **There is one canvas, uwui's.** The engine draws its editor's, dev overlay's and games' interfaces with it, over its views,
  never with a second implementation. Only the half that [calls wgpu](../engine/gpu-layer.md) is the engine's, for now.
  ([ADR-0180](../../adr/0180-one-canvas-and-the-frameworks-foundations.md),
  [ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **One shader reads each item by its number, from a storage buffer,** in both of its stages, each field only when the item's
  kind needs it. Items handed from the first stage to the second were measured slower, for the many small ones of a text. uwui
  has no second way for WebGL2 and OpenGL ES, which lack such buffers. ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **What varies in size lives in the items' buffer,** named there by its number: the transforms, later a path's segments and a
  gradient's many colours. No binding, attribute or value between the stages grows with it.
  ([ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))
- **Shapes and clips are computed for each pixel,** so that an edge between two pixels covers one in part. A clip sets no
  *scissor*, the GPU's own cut, which would take a draw for each. ([ADR-0137](../../adr/0137-the-canvas.md))
- **A box may take a colour at each corner** in place of its fill, mixed across it as the interface [blends](colour.md).
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))
- **A shadow takes neither a pass nor an image of its own:** a formula approximates the blurred box. It lies under the box that
  casts it, and shows through one that is not opaque, unlike CSS's. Under an opaque box, it is drawn around the box alone: the
  same image for less. ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## The target

- **The canvas draws over what its target holds,** but for the window of the next rule, and never reads it. A host draws its
  views first, the interface after. ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md),
  [ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **A window whose [frame](frame-bar.md) uwui draws comes first in its list.** The target is cleared with the window's colour,
  so the host clears nothing itself. The window's shadow replaces what the margins around it hold, and every later item is kept
  within its rounded corners. A host that draws views into a window's image before the interface gives that window no frame of
  uwui's: the clear would erase them.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **What a target must allow:** being drawn into, one sample a pixel, and 8 bits a channel. One encoded in sRGB must also allow
  a view of it without the encoding, through which the canvas draws. Targets of 16-bit floats serve tests alone today.
  ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))

## Not built yet

This is the drawing of uwui's [Stage 2](stages.md). Stages 4 and 5, which come before it, take what their program, Pluto, asks:
gradients of several colours and a fade at the edge of what scrolls, then the blur behind an element
([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).

- **A transform for each item.** The shape is computed in the item's own space, its edge still one pixel wide; a clip stays in
  the target's pixels. ([ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))
- **A group slanted, or cut by a shape,** is placed after the layout: moving it lays out and draws nothing again. A widget reads
  the pointer in its own coordinates; outside the shape there is no press. A mask that only fades stops nothing. Screen readers,
  and [layers](layers.md) beside the group, get the straight box around it. uwui's first stage leaves its types room for this.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **Each [graphics interface](gpu.md) gives three things more** for it: a group turned about its middle, a group cut by a shape,
  and letters that say whose fonts they are of.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **A group drawn apart** has an image of its own, in the canvas's format. While nothing in it changes, it keeps that image and
  costs nothing. ([ADR-0171](../../adr/0171-effects-of-the-interface.md),
  [ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))
- **To blur what lies behind an element,** the canvas draws into an image of its own, then onto the target, since a window's
  image cannot be read everywhere. The pass ends before such elements, once for all those that do not lie over one another. The
  region behind each is halved twice, three times at 3840 × 2160, blurred across and down, and drawn back as its fill.
  ([ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))
- **The engine's cooked images** come from its cache of assets, behind the same keys, with the first program that draws one in
  an interface: the editor, or a game's screens. ([ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **How a path is drawn,** lines and curves, stays open.
  ([ADR-0243](../../adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md))

## See also

- [How uwui reaches the GPU](gpu.md): who submits, how the shader is compiled
- [The tree of elements](tree.md): what a frame does again, boxes on whole pixels
- [Motion and effects at their lowest cost](motion.md)
