# uwui-render

uwui's renderer: its *canvas*, which draws boxes, shadows, gradients and images over a target, and
its display lists drawn through it, the glyphs of their texts kept in an atlas
([ADR-0137](../../docs/adr/0137-the-canvas.md),
[ADR-0139](../../docs/adr/0139-text-drawn-and-the-display-list.md)). It draws with wgpu, or with
Vulkan, Direct3D 12 or Metal itself ("Features", below). With wgpu, its host gives it a device, its
queue and an encoder that it records its passes into and that the host submits, as egui-wgpu takes
them
([ADR-0244](../../docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)). The engine
lends it its device from `slime-app`'s bridge, `InterfaceRenderer`, through `slime-gfx`'s guarded
door.

## Features

wgpu is to leave uwui, one graphics interface of a system's after another
([ADR-0400](../../docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)). Until
then, a feature brings each path, and they can be built together:

- `wgpu`, on by default: the canvas and the display lists.
- `vulkan`, off by default: the module `vulkan`, which draws both with Vulkan itself. The crate then
  builds without wgpu, by `--no-default-features --features vulkan`.
- `d3d12`, off by default: the module `d3d12`, which draws both with Direct3D 12 itself, on Windows,
  with wgpu in the build too or without it.
- `metal`, off by default: the module `metal`, which does so with Metal itself, on macOS 15 or later.
- `gles`: wgpu's GL backend, for the tests alone.

On another system than theirs, `d3d12` and `metal` bring nothing: alone there, the crate holds the
canvas and nothing that draws it. A shader replaced while the program runs is wgpu's alone.

What a canvas is and how its items become bytes, runs of one image and a frame's values is written
once, in `src/canvas.rs`, which knows no GPU. `src/canvas/on_wgpu.rs` draws it with wgpu,
`src/vulkan.rs` with Vulkan, `src/d3d12.rs` with Direct3D 12 and `src/metal.rs` with Metal. The last
three keep what a draw reads until the GPU has finished its frame, by one rule, in
`src/canvas/slots.rs`.

A display list becomes a canvas, and its glyphs find their places in the atlas, once too, in
`src/display_list.rs` and `src/atlas.rs`, which know no GPU either. What an interface adds is small:
it makes the texture of an atlas's page, writes regions of it before a draw reads them, and draws the
canvas with images. The first lines of `src/display_list.rs` say in which order. With wgpu, that is
`src/display_list/on_wgpu.rs`, whose queue writes at once. With the others, `display_list.rs` and
`atlas.rs`, in `src/vulkan`, `src/d3d12` and `src/metal`, record the copies into the host's commands.
An interface that records so counts on no frame before its own, since a host may drop one:
`src/atlas/recorded.rs` holds that rule, for all of them.

All draw with one shader, `src/canvas.wgsl`. Of the programs that draw without wgpu, none holds a
compiler of shaders: they carry it compiled. For Vulkan, `build.rs` turns it into SPIR-V, the form
that Vulkan reads. For Direct3D 12 and Metal, the repository keeps it compiled ("The shaders kept
compiled", below).

## Role

- Holds the canvas (`canvas`): what an interface draws in a frame, as data alone, boxes with
  rounded corners and borders, their shadows, boxes filled with a gradient between their corners'
  colors, and parts of images, each clipped, in their order; and what draws it over a target of
  one format, after the views, in a pass of its own recorded into its host's encoder, the pass
  timed where the device has timestamps. A shadow under an opaque box is drawn around the box
  alone, in up to eight items that never overlap. A window drawn first, as uwui's frame draws one,
  clears the target with its color, writes its shadows in its margins alone, and keeps every item
  after it within its rounded corners
  ([ADR-0328](../../docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).
  One shader, `canvas.wgsl`, in two pipelines, one whose items lie over the target and one whose
  items replace what it holds, a window's margins, read each
  item by its index, each field when the item's kind needs it, from the *store*: a storage buffer
  where the device lets both stages read one, else a texture of `Rgba32Uint`, as on WebGL2 and
  OpenGL ES, read by `read_buffer.wgsl` or `read_texture.wgsl`, appended to the shader
  ([ADR-0243](../../docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)).
  Into an sRGB target, its colors mix as their sRGB values do, as design tools mix them, through a
  view of the target without its encoding, which the target must allow; into `Rgba8Unorm` or
  `Bgra8Unorm`, they are written encoded the same way.
- Turns a `uwui::display::DisplayList`, data that knows no GPU, into a canvas, and draws it: its
  window first, if it has one, or the window that it is kept within, as the list of the person's
  roots over a window drawn already
  ([ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)), then boxes, shadows, gradients and images as they are, each text's
  glyphs as images of the atlas.
- Keeps the glyphs' atlas: textures, pages of coverage for the glyphs of letters and pages of
  colors for emoji, in which etagere places each glyph's image, rasterized by
  `uwui::text::GlyphRasterizer` the first time a draw asks for it, then kept within a budget of
  memory, the glyphs that no draw asked for the longest leaving first.
- Gives a display list's images, which it names by keys, as the program that draws it resolves
  them: views of textures, or of targets that a view drew, which the program holds.
- With Vulkan, Direct3D 12 or Metal, records into the commands that its host lends and submits, the
  copies of new glyphs before the pass that reads them, and keeps what each draw reads until its host
  says that the GPU has finished its frame: a steady frame allocates no memory of the GPU's, copies no
  glyph, and the renderer never waits. The rustdoc of the module, `vulkan`, `d3d12` or `metal`, is the
  contract: who submits, who waits, when memory is used again, what the host keeps and how it makes a
  target; with Direct3D 12, the states of the resources too, and what a draw leaves set in the command
  list. The last two say where they differ from Vulkan's.
- With Direct3D 12, first copies what each draw reads into the card's own memory.
- With wgpu, checks what it creates in error scopes of its own: memory that runs out for its
  buffers, textures and queries is its `Error`, and so is a shader or a pipeline refused, the
  pipeline it had kept; wgpu gives the device up when memory runs out for its other objects, which
  its host reports. It sets no handler nor callback on the device, polls nothing, and keeps neither
  the device, its queue nor a view of a target from one draw to the next.

## Entry points

- `canvas::Canvas::new()` starts what an interface draws in a frame: `draw_box` adds a
  `CanvasBox`, its corners rounded and its border inside its edges, `draw_shadow` the
  `CanvasShadow` that a box casts, `draw_window` a `CanvasWindow` first, its shadows in its
  margins and what follows within it, `keep_within` keeping what follows within a window that
  another canvas drew, which draws nothing itself, `draw_gradient` a `CanvasGradient`, a box
  without a border whose corners' colors mix across it
  ([ADR-0152](../../docs/adr/0152-the-dev-overlay-on-the-engines-interface.md)), and `draw_image`
  an `ImageQuad`, a part (`ImagePart`) of the image that its `ImageId` names: the index of the
  image in the list given when the canvas is drawn. Each item has its clip, and coordinates are the
  target's pixels (`PixelRect`).
- `DrawContext { device, queue, encoder }` is what a draw records with; the host submits the
  encoder before the same renderer draws again. `Error` is what goes wrong: memory that runs out,
  a shader or a pipeline refused.
- `canvas::CanvasRenderer::new(&device, &queue, format)` makes what draws canvases into targets of
  a `wgpu::TextureFormat`, its shader, `canvas::SHADER`, compiled; `draw(&mut context, &canvas,
  &images, &target)` records a canvas over a `wgpu::Texture` with its images, each a
  `wgpu::TextureView` of colors or of coverage that a color tints (`ImageKind`), a texture's or a
  target's that a view drew, and returns its `CanvasStats`, its GPU time among them;
  `set_shader(&device, source)` replaces its shader while a program that holds it runs, keeping
  the one it had when the new one is refused; `UiRenderer` and the engine's bridge do not offer
  it. `item_store()` says where it keeps the items (`ItemStore`), and `max_items()` how many a
  canvas holds: `MAX_CANVAS_ITEMS` at most, fewer in a texture of a device whose textures are
  small.
- `UiRenderer::new(&device, &queue, format)`, or `UiRenderer::with_budget(&device, &queue,
  format, budget)`, makes a renderer of display lists into targets of `format`, with its own
  canvas's renderer, whose atlas takes at most `budget` bytes, `GLYPH_ATLAS_BUDGET` by default.
- `UiRenderer::draw(&mut context, &fonts, &list, images, &target)` records a list over a target
  of the renderer's format, `images` giving the view of each key, and returns its `UiStats`: what
  the canvas drew, the glyphs looked up, drawn, rasterized and left out, the images left out and the
  atlas's memory. `UiRenderer::draw_canvas(&mut context, &canvas, &images, &target)` records a canvas that
  a program fills itself, with the same canvas's renderer.
- `vulkan::CanvasRenderer::new(&lent, format)` makes what draws canvases with Vulkan, on a
  `vulkan::LentDevice`: the host's instance, device and queue family, as raw handles, and the
  function that finds Vulkan's others. `draw(&context, &canvas, &images, &target)` records a canvas
  into the command buffer of a `vulkan::DrawContext`, which numbers the host's frame and says the
  last one that the GPU finished; `abandon(frame)` takes back a frame that is never submitted. All
  three are `unsafe`: Vulkan checks nothing of what a host gives.
- `vulkan::UiRenderer::new(&lent, format)`, or `with_budget(&lent, format, budget)`, makes what
  draws display lists with Vulkan. `draw(&context, &fonts, &list, images, &target)` records a list
  and returns its `UiStats`, `images` giving the `vulkan::ImageView` of each key, a raw handle that
  the program holds until the frame is finished; `draw_canvas` records a canvas that a program fills
  itself, and `abandon(frame)` does as the canvas's. A host makes this one or the canvas's, not both.
- `d3d12::CanvasRenderer` and `d3d12::UiRenderer` have the same functions, on a `d3d12::LentDevice`: the
  pointer of the host's `ID3D12Device` and the frequency of its queue's timestamps. Their `DrawContext`
  holds a command list, their `Target` a resource, and their images are descriptors that the draw
  copies.
- `metal::CanvasRenderer` and `metal::UiRenderer` have them too, on a `metal::LentDevice`: the host's
  device, a pointer to Metal's object, as are the command buffer, the images and the target's texture.
  `metal::ended(commands)` says whether the GPU has ended a command buffer, then whether it failed.

## A lost device

With Vulkan, the driver tells the host, which submits, and the renderer where it asks for an object:
`Error::DeviceLost`. With Direct3D 12, each draw asks the device, and gives the same error; so it does
where the host's fence reads the end of all frames, as it does on a removed device. Metal says nothing
as a frame is recorded: the command buffer of a frame that failed says why, and `metal::ended` reads
which failures are the device's end. After any other, the renderer goes on, once its host has
abandoned the frame that failed, whose glyphs may not be in the atlas. With any interface, the host of
a lost device drops the renderer and makes another on a new one.

wgpu cannot be asked whether a device is lost, and `uwui-render` sets no callback to learn it: its
host does. On a lost device, wgpu makes invalid objects without a word, and drops the errors of the
loss. `uwui-render` uses none of wgpu's helpers that panic then (`create_buffer_init`, `poll`), and
fills the store it grows through a buffer's mapping, which an invalid buffer refuses, a texture
then copied from that buffer: a renderer made after the loss draws nothing, and none raises an
error. wgpu still raises errors of validation for what
a host makes after the loss: a host that opens its own device, rather than the engine's door,
ignores them once the device is lost, as `tests/common/mod.rs` does.

## Tests

The tests draw on a bare device that they open themselves, as a host that is not the engine does.
Those of the canvas, `tests/canvas/mod.rs`, and those of display lists, `tests/drawing/mod.rs`, run on
every interface, with the same expected values. For the canvas:

- `tests/canvas_wgpu.rs` holds them on wgpu, whose device `tests/common/mod.rs` opens, its requests
  read with a waker that does nothing, beside what wgpu's path alone has: a shader replaced, a lost
  device on which nothing is drawn, items read from a texture;
- `tests/canvas_vulkan.rs` holds them on Vulkan, whose device `tests/common/on_vulkan.rs` opens with
  ash, beside its contract's: frames in flight, a steady frame's allocations, and each call that
  Vulkan can refuse, refused in turn by functions that stand in for the driver's
  (`tests/common/refusals.rs`). Where Vulkan's validation layer, `VK_LAYER_KHRONOS_validation`, is
  installed, it checks every call, its synchronization included, and any message fails the test;
  `scripts/check.sh` names its folder to the loader by `VK_ADD_LAYER_PATH`, from the development
  shell's `SLIME_VULKAN_LAYERS`;
- `tests/canvas_d3d12.rs` holds them on Direct3D 12, on Windows, whose device
  `tests/common/on_d3d12.rs` opens, beside its contract's, as Vulkan's: `tests/common/refusals_d3d12.rs`
  is a device that refuses each call in turn; a device is removed on purpose; and a canvas is drawn into
  a buffer of a window's, as DXGI makes it. They need Direct3D's debug layer, which Windows installs with
  its optional feature "Graphics Tools", and fail without it: it checks every call, and what the shaders
  read as they run (its GPU-based validation), and any message, a warning too, fails the test;
- `tests/canvas_metal.rs` holds them on Metal, whose device `tests/common/on_metal.rs` opens with
  objc2-metal, beside its contract's, the same as Vulkan's: the calls are refused by an object that
  stands in front of Metal's (`tests/common/refusals_metal.rs`). Metal's validation layer checks
  every call and stops the program at the first that is wrong, or that sets what is set already or
  what no draw reads, of which it only warns otherwise: the tests fail where it is not on. With
  Metal's validation of shaders on too, what it reports of a frame, a read past a buffer, fails its
  test. In a virtual Mac on macOS 26, that one finds fault with every texture read:
  `MTL_SHADER_VALIDATION_TEXTURE_USAGE=0` turns that one check off, as CI does. On GitHub's Macs with
  Intel's processors, it stops the program at the first pass, without a word: it is left off there;
- `tests/canvas_both.rs` draws every kind of item with wgpu and with the system's own interface,
  Vulkan, or Metal on macOS, compares the bytes, and says how many differ: none on lavapipe. Metal's
  layer lets its warnings go there, for wgpu sets again what is set. On a Mac whose GPU is not
  Apple's, the sRGB target is left out: wgpu does not make it with the usage that its view asks, and
  Metal's layer refuses that there;
- `tests/canvas_both_d3d12.rs` compares the images with wgpu's on Direct3D 12: no byte differs on WARP,
  Windows' renderer on the processor.

For display lists, whose tests draw texts in every writing system, images, a tree of elements and a
window's frame, in atlases with room and without:

- `tests/drawing_wgpu.rs` holds them on wgpu, beside a lost device on which nothing is drawn;
- `tests/drawing/in_flight.rs` holds what the contracts of Vulkan, Direct3D 12 and Metal all say of
  the atlas: glyphs copied while frames are in flight, their room and their pages taken by others,
  every choice among three frames of those that are never submitted, a steady frame;
- `tests/drawing_vulkan.rs` holds both files on Vulkan (`tests/common/lists_on_vulkan.rs`), beside
  each call refused in turn. A driver that draws on the processor needs no barrier, and the
  validation layer does not hear every one that lacks: `tests/common/commands.rs` stands in for the
  driver's functions that record them, and a test reads what each says;
- `tests/drawing_d3d12.rs` holds both files on Direct3D 12 (`tests/common/lists_on_d3d12.rs`), beside
  each call refused in turn and a lost device, the barriers and the copies read through a command list
  that stands in for the driver's (`tests/common/commands_d3d12.rs`);
- `tests/drawing_metal.rs` holds both files on Metal (`tests/common/lists_on_metal.rs`), beside each
  call refused in turn, and a frame that failed, whose copies the stand-in loses. Metal orders the
  copies and the passes by itself: a test reads which regions are copied, and that the pass comes
  after them;
- `tests/drawing_both.rs` draws one list of every writing system, emoji and images
  (`tests/common/every_text.rs`) with wgpu and with the system's own interface, as `canvas_both.rs`,
  compares the bytes, and says how many differ: none on lavapipe;
- `tests/drawing_both_d3d12.rs` draws that same list with wgpu and with Direct3D 12, and fails if a byte
  differs.

In `src/atlas/recorded.rs`, a model of a GPU runs thousands of frames drawn, dropped and finished by
chance, and checks that each reads its own glyphs. The engine's bridge draws through the door in
`slime-app`'s tests.

```sh
cargo test -p uwui-render --features vulkan                        # wgpu, Vulkan, and the two compared
cargo test -p uwui-render --no-default-features --features vulkan  # Vulkan without wgpu
cargo test -p uwui-render --features d3d12                         # on Windows: wgpu, Direct3D 12, and the two compared
cargo test -p uwui-render --no-default-features --features d3d12   # on Windows: Direct3D 12 without wgpu

# On a Mac, under Metal's validation: Metal without wgpu, then compared with wgpu.
export MTL_DEBUG_LAYER=1 MTL_SHADER_VALIDATION=1
MTL_DEBUG_LAYER_WARNING_MODE=assert cargo test -p uwui-render --no-default-features --features metal
cargo test -p uwui-render --features metal --test canvas_both --test drawing_both
```

wgpu's device takes every limit its adapter offers, or WebGL2's when `UWUI_RENDER_LIMITS=webgl2`,
which gives no storage buffer: `scripts/check.sh` runs the tests both ways on lavapipe, and a test
compares the bytes that both stores draw. The `gles` feature, off by default and turned on by
nothing else in the workspace, gives wgpu's GL backend: `scripts/check.sh gles` runs the tests on
Mesa's OpenGL ES 3.0 on the CPU at WebGL2's limits, and compares its images with lavapipe's
([ADR-0247](../../docs/adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)).
There, two tests say that they are skipped: the pass's time, which OpenGL ES does not give, and an
sRGB target, which it cannot draw into.

The rustdoc holds the contracts: the canvas's and the atlas's figures, what is left out, the errors
and panics.

## The shaders kept compiled

Two compilers of shaders run on one system alone: Windows' own, FXC, and Apple's, with Xcode, on a
Mac. So that the crate builds without them, on any system, the repository keeps what they wrote beside
the source that they read, which naga writes from the WGSL:

- for Direct3D 12, in `src/d3d12`, `canvas.hlsl`, and its two programs in the form that every device
  reads (DXBC), `canvas.vs.dxbc` and `canvas.ps.dxbc`;
- for Metal, in `src/metal`, `canvas.metal`, and its library, `canvas.metallib`.

`tests/shaders_d3d12.rs` and `tests/shader_metal.rs` fail, on every system, once the shader changes and
the source kept is no longer what naga writes. One command for each writes the files again: the HLSL on
any system and its programs on Windows; those for Metal on a Mac.

```sh
cargo test -p uwui-render --test shaders_d3d12 -- --ignored
cargo test -p uwui-render --no-default-features --features metal --test shader_metal -- --ignored
```

CI compiles both again on its own machines, for Metal with the version of Xcode that
`.github/workflows/ci.yml` names, and fails if a byte differs; it then gives what it made as an
artifact, for who has no such machine.

## Dependencies

`uwui`, whose display list and glyphs it draws; `slime-color`, the colors of the canvas's items,
encoded into sRGB as an sRGB target mixes them; etagere, which places the glyphs in the atlas;
thiserror, which derives its errors; tracing. With its `wgpu` feature, wgpu, the workspace's version
and features, the GPU it draws with and whose textures hold the atlas. With its `vulkan` feature,
ash, the names of Vulkan's functions, and, as the crate is built alone, naga, which turns the shader
into SPIR-V. With its `d3d12` feature, on Windows, windows, the names of Direct3D 12's interfaces. With
its `metal` feature, on macOS, objc2, objc2-foundation and objc2-metal, the names of Metal's classes.
Its tests build naga too, which writes the sources that those kept for Direct3D 12 and Metal are
compared with, and, on macOS, objc2-quartz-core, the names of a window's layer.

## Must not

- Lay text out, or hold an interface's tree: `uwui` does, without a GPU.
- Depend on an engine crate besides `slime-color`, which leaves with it; `scripts/check.sh`
  checks it ([ADR-0244](../../docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).
- With wgpu, set a callback or a handler on the device it is given, poll it, submit work, or keep
  the device, its queue or a view of a target from one draw to the next.
- With Vulkan, Direct3D 12 or Metal, open the library, a device or a window, submit, wait for the GPU,
  or show a type of ash's, windows' or objc2's in its public interface: raw handles and pointers alone
  cross ([ADR-0359](../../docs/adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)).
