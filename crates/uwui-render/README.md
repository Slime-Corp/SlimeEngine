# uwui-render

uwui's renderer: its *canvas*, which draws boxes, shadows, gradients and images over a target, and
its display lists drawn through it, the glyphs of their texts kept in an atlas
([ADR-0137](../../docs/adr/0137-the-canvas.md),
[ADR-0139](../../docs/adr/0139-text-drawn-and-the-display-list.md)). It draws with the graphics
interface of the system itself
([ADR-0400](../../docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)): Vulkan,
Direct3D 12 on Windows, Metal on macOS, the browser's WebGPU on the web. It opens no device and no
window: its host does, lends it the device, and submits what it records.

## Features

Each interface has a feature and a module of the same name, which draws the canvas and the display
lists. A program turns on the one of its system. None is on by default, and they can be built
together:

- `vulkan`, with Vulkan;
- `d3d12`, with Direct3D 12, on Windows;
- `metal`, with Metal, on macOS 15 or later;
- `webgpu`, with the browser's WebGPU, in a build for the web, `wasm32-unknown-unknown`.

On another system than theirs, `d3d12`, `metal` and `webgpu` bring nothing. Without a feature that
draws, the crate holds the canvas, as data, and nothing that draws it.

One more is not for you: `parts` opens the module `parts` to the engine alone, whose bridge,
`InterfaceRenderer` in `slime-app`, draws canvases and display lists with the graphics library of
the engine's own. It is no stable contract, `scripts/check.sh` keeps it to that crate, and it goes
once the engine draws with Vulkan and Direct3D 12 itself.

What a canvas is and how its items become bytes, runs of one image and a frame's values is written
once, in `src/canvas.rs`, which knows no GPU. `src/vulkan.rs` draws it with Vulkan, `src/d3d12.rs` with
Direct3D 12, `src/metal.rs` with Metal and `src/webgpu.rs` with WebGPU. They keep what a draw reads
until its frame is finished, by one rule, in `src/canvas/slots.rs`.

In a browser, Rust decides what is drawn and when memory is used again, and a small module of
JavaScript, `src/webgpu/gpu.js`, makes the calls to WebGPU: each canvas crosses to it in one call, as
numbers and bytes. wasm-bindgen's tool puts that module beside the program.

A display list becomes a canvas, and its glyphs find their places in the atlas, once too, in
`src/display_list.rs` and `src/atlas.rs`, which know no GPU either. What an interface adds is small:
it makes the texture of an atlas's page, writes regions of it before a draw reads them, and draws the
canvas with images. The first lines of `src/display_list.rs` say in which order.

- With Vulkan, Direct3D 12 and Metal, `display_list.rs` and `atlas.rs`, in `src/vulkan`, `src/d3d12`
  and `src/metal`, record the copies into the host's commands. An interface that records so counts on
  no frame before its own, since a host may drop one, and keeps the texture of a page let go while a
  frame may read it: `src/atlas/recorded.rs` holds both rules, for all of them.
- With WebGPU, `src/webgpu/display_list.rs` writes through the device's queue, at once. Draws
  recorded and not submitted yet would show what is written so: when a glyph takes the room of one
  that they may read, its page goes on in a copy, and they keep the page as it was.

All draw with one shader, `src/canvas.wgsl`, and no program holds a compiler of shaders: the
browser's WebGPU takes the WGSL as it is, and the others carry it compiled. For Vulkan, `build.rs`
turns it into SPIR-V, the form that Vulkan reads. For Direct3D 12 and Metal, the repository keeps it
compiled ("The shaders kept compiled", below).

## Role

- Holds the canvas (`canvas`): what an interface draws in a frame, as data alone, boxes with rounded
  corners and borders, their shadows, boxes filled with a gradient between their corners' colors,
  and parts of images, each clipped, in their order; and what draws it over a target of one format,
  after the views, in a pass of its own recorded into its host's commands, the pass timed where the
  device has timestamps. A shadow under an opaque box is drawn around the box alone, in up to eight
  items that never overlap. A window drawn first, as uwui's frame draws one, clears the target with
  its color, writes its shadows in its margins alone, and keeps every item after it within its
  rounded corners
  ([ADR-0328](../../docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).
  One shader, `canvas.wgsl`, in two pipelines, one whose items lie over the target and one whose
  items replace what it holds, a window's margins, read each item by its index, each field when the
  item's kind needs it, from the *store*, a storage buffer, which `read_buffer.wgsl`, appended to
  the shader, reads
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
- With WebGPU, records into the encoders that its host lends and submits, writes new glyphs through
  the device's queue, and keeps the same rule for what a draw reads; a frame is finished there once it
  is submitted. A steady frame makes no buffer, no texture and no bind group. The browser says later
  whether it refused an object, so a refusal is the error of a later draw. The rustdoc of the module
  `webgpu` is the contract; it is written for the web alone, so it is read with `--target
  wasm32-unknown-unknown`.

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
- `Error` is what goes wrong, on every interface: memory that runs out, a pipeline or another object
  refused, a device lost.
- `vulkan::CanvasRenderer::new(&lent, format)` makes what draws canvases with Vulkan, on a
  `vulkan::LentDevice`: the host's instance, device and queue family, as raw handles, and the
  function that finds Vulkan's others. `draw(&context, &canvas, &images, &target)` records a canvas
  into the command buffer of a `vulkan::DrawContext`, which numbers the host's frame and says the
  last one that the GPU finished, its images, each of colors or of coverage that a color tints
  (`ImageKind`), and returns its `CanvasStats`, its GPU time among them; `abandon(frame)` takes back a
  frame that is never submitted. All three are `unsafe`: Vulkan checks nothing of what a host gives.
- `vulkan::UiRenderer::new(&lent, format)`, or `with_budget(&lent, format, budget)`, makes what
  draws display lists with Vulkan, whose atlas takes at most `budget` bytes, `GLYPH_ATLAS_BUDGET` by
  default. `draw(&context, &fonts, &list, images, &target)` records a list and returns its
  `UiStats`: what the canvas drew, the glyphs looked up, drawn, rasterized and left out, the images
  left out and the atlas's memory. `images` gives the `vulkan::ImageView` of each key, a raw handle
  that the program holds until the frame is finished; `draw_canvas` records a canvas that a program
  fills itself, and `abandon(frame)` does as the canvas's. A host makes this one or the canvas's,
  not both.
- `d3d12::CanvasRenderer` and `d3d12::UiRenderer` have the same functions, on a `d3d12::LentDevice`: the
  pointer of the host's `ID3D12Device` and the frequency of its queue's timestamps. Their `DrawContext`
  holds a command list, their `Target` a resource, and their images are descriptors that the draw
  copies.
- `metal::CanvasRenderer` and `metal::UiRenderer` have them too, on a `metal::LentDevice`: the host's
  device, a pointer to Metal's object, as are the command buffer, the images and the target's texture.
  `metal::ended(commands)` says whether the GPU has ended a command buffer, then whether it failed.
- `webgpu::CanvasRenderer::new(&device, format)` makes what draws canvases with the browser's WebGPU,
  on the host's `GPUDevice`, which the host casts to `webgpu::Device` from whatever bindings it uses.
  `draw(&context, &canvas, &images, &target)` records a canvas into the encoder of a
  `webgpu::DrawContext`, numbered as Vulkan's, over a `webgpu::Target`: a texture, and whether it
  holds nothing to keep. `abandon(frame)` is the same.
- `webgpu::UiRenderer::new(&device, format)`, or `with_budget(&device, format, budget)`, makes what
  draws display lists with the browser's WebGPU. `draw(&context, &fonts, &list, images, &target)`
  records a list and returns its `UiStats`, `images` giving the `webgpu::TextureView` of each key;
  `draw_canvas` and `abandon(frame)` are as Vulkan's. Nothing of the module is `unsafe`.

## A lost device

With Vulkan, the driver tells the host, which submits, and the renderer where it asks for an object:
`Error::DeviceLost`. With Direct3D 12, each draw asks the device, and gives the same error; so it does
where the host's fence reads the end of all frames, as it does on a removed device. Metal says nothing
as a frame is recorded: the command buffer of a frame that failed says why, and `metal::ended` reads
which failures are the device's end. After any other, the renderer goes on, once its host has
abandoned the frame that failed, whose glyphs may not be in the atlas. With WebGPU, the browser tells
whoever asked, and every draw gives that error from then on. With any interface, the host of a lost
device drops the renderer and makes another on a new one.

## Tests

The tests draw on a bare device that they open themselves, as a host that is not the engine does.
Those of the canvas, `tests/canvas/mod.rs`, and those of display lists, `tests/drawing/mod.rs`, run
on every interface with the same expected values, and on the engine's bridge, in `slime-app`'s
tests, which hold the same files. They are async functions, for a browser gives what it draws by a
promise; a native interface has it at once, which `tests/common/shared.rs` sees to. For the canvas:

- `tests/canvas/in_flight.rs` holds what the contracts of Vulkan, Direct3D 12 and Metal all say of the
  frames: those in flight each keep their own content, the draws in flight are bounded, a frame never
  submitted takes nothing from the others;
- `tests/canvas_vulkan.rs` holds both files on Vulkan, whose device `tests/common/on_vulkan.rs` opens
  with ash, beside its own contract's: a steady frame's allocations, and each call that Vulkan can
  refuse, refused in turn by functions that stand in for the driver's
  (`tests/common/refusals.rs`). Where Vulkan's validation layer, `VK_LAYER_KHRONOS_validation`, is
  installed, it checks every call, its synchronization included, and any message fails the test;
  `scripts/check.sh` names its folder to the loader by `VK_ADD_LAYER_PATH`, from the development
  shell's `SLIME_VULKAN_LAYERS`;
- `tests/canvas_d3d12.rs` holds both files on Direct3D 12, on Windows, whose device
  `tests/common/on_d3d12.rs` opens, beside its contract's, as Vulkan's: `tests/common/refusals_d3d12.rs`
  is a device that refuses each call in turn; a device is removed on purpose; and a canvas is drawn into
  a buffer of a window's, as DXGI makes it. They need Direct3D's debug layer, which Windows installs with
  its optional feature "Graphics Tools", and fail without it: it checks every call, and what the shaders
  read as they run (its GPU-based validation), and any message, a warning too, fails the test;
- `tests/canvas_metal.rs` holds both files on Metal, whose device `tests/common/on_metal.rs` opens with
  objc2-metal, beside its contract's, the same as Vulkan's: the calls are refused by an object that
  stands in front of Metal's (`tests/common/refusals_metal.rs`). Metal's validation layer checks
  every call and stops the program at the first that is wrong, or that sets what is set already or
  what no draw reads, of which it only warns otherwise: the tests fail where it is not on. With
  Metal's validation of shaders on too, what it reports of a frame, a read past a buffer, fails its
  test. In a virtual Mac on macOS 26, that one finds fault with every texture read:
  `MTL_SHADER_VALIDATION_TEXTURE_USAGE=0` turns that one check off, as CI does. On GitHub's Macs with
  Intel's processors, it stops the program at the first pass, without a word: it is left off there;
- `tests/canvas_webgpu.rs` holds `tests/canvas/mod.rs` on the browser's WebGPU, whose device
  `tests/common/on_webgpu.rs` opens, beside its contract's: frames in flight, a steady frame that
  makes nothing, each object that the browser can refuse, refused in turn by a device that stands in
  for the browser's (`tests/common/stand_in.js`), renderers dropped that their device does not keep,
  a device lost, one that gives too little, and objects that are not what they are said to be. An
  error that the browser tells the device alone fails the test.

For display lists, whose tests draw texts in every writing system, images, a tree of elements and a
window's frame, in atlases with room and without:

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
- `tests/drawing_webgpu.rs` holds `tests/drawing/mod.rs` on the browser's WebGPU
  (`tests/common/lists_on_webgpu.rs`), beside what its own contract says of the atlas: glyphs that take
  the room of others while frames are in flight, the copies of pages that this asks and those that it
  does not, pages let go and given back, frames abandoned, a steady frame, a page refused. It counts
  the objects made and the glyphs written.

Two of the shared tests hold every interface to the same images: a scene with every kind of item
(`tests/common/scene.rs`), and a list with every writing system, emoji and images
(`tests/common/every_text.rs`), each drawn over black and in a window. The images are kept in
`tests/reference`, as lavapipe, Mesa's renderer on the processor, draws them with Vulkan. A test
says how many bytes differ. On lavapipe it fails for one. On another driver it fails when a channel is
off by more than its limit: two steps of 8 bits in a target of floats, three in a target of 8 bits,
whose colors each GPU rounds its own way as it mixes them. `tests/common/references.rs` holds the
limits, and says how the files hold floats. After a change of what is drawn, one command writes them
again, on lavapipe alone:

```sh
SLIME_UPDATE_REFERENCE_IMAGES=1 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" cargo test -p uwui-render \
    --features vulkan --test canvas_vulkan --test drawing_vulkan as_in_the_references
```

The fonts and the texts that they draw are built into the tests (`tests/common/texts.rs`), for a
browser opens no file. `gpu.js` is checked by the browser's tests alone, no compiler reading it: a
function added there is called by one of them.

In `src/atlas/recorded.rs`, a model of a GPU runs thousands of frames drawn, dropped and finished by
chance, and checks that each reads its own glyphs, from pages that live as long as it may read them.

```sh
cargo test -p uwui-render --features vulkan
cargo test -p uwui-render --features d3d12   # on Windows

# On a Mac, under Metal's validation.
MTL_DEBUG_LAYER=1 MTL_SHADER_VALIDATION=1 MTL_DEBUG_LAYER_WARNING_MODE=assert \
    cargo test -p uwui-render --features metal

# WebGPU, in a browser.
scripts/check.sh web
```

The browser's tests run in Chromium without a screen, on SwiftShader, its WebGPU on the CPU. They need
Chromium, its ChromeDriver, and the `wasm-bindgen` tool of the very version of the crate in
`Cargo.lock`: `nix develop .#web` has them, whatever browser the system has, and `scripts/check.sh
web` enters it by itself. There, one test runs by its name:

```sh
cargo test -p uwui-render --features webgpu \
    --target wasm32-unknown-unknown --test drawing_webgpu -- a_steady_frame
```

`webdriver.json`, in the crate's folder, says how the browser is started: with WebGPU, which Chromium
leaves off on Linux, on SwiftShader whatever the machine has; with the function that collects what
JavaScript no longer uses, which a test calls to see what is kept; and without its sandbox, which
needs a right that some systems keep from a browser that they did not install, since it opens these
tests alone.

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
cargo test -p uwui-render --features metal --test shader_metal -- --ignored
```

CI compiles both again on its own machines, for Metal with the version of Xcode that
`.github/workflows/ci.yml` names, and fails if a byte differs; it then gives what it made as an
artifact, for who has no such machine.

## Dependencies

`uwui`, whose display list and glyphs it draws; `slime-color`, the colors of the canvas's items,
encoded into sRGB as an sRGB target mixes them; etagere, which places the glyphs in the atlas;
thiserror, which derives its errors; tracing. With its `vulkan` feature, ash, the names of Vulkan's
functions, and, as the crate is built alone, naga, which turns the shader into SPIR-V. With its
`d3d12` feature, on Windows, windows, the names of Direct3D 12's interfaces. With its `metal`
feature, on macOS, objc2, objc2-foundation and objc2-metal, the names of Metal's classes. With its
`webgpu` feature, on the web, wasm-bindgen, which calls the crate's own JavaScript; not web-sys,
whose WebGPU changes with its versions and asks each program for an option of the compiler.

Its tests add a few more. On every system but the web, naga writes the sources that those kept for
Direct3D 12 and Metal are compared with, and png reads and writes the images of reference. On macOS,
objc2-quartz-core gives the names of a window's layer. On the web, js-sys awaits the browser's
promises, and wasm-bindgen-test runs the tests.

## Must not

- Lay text out, or hold an interface's tree: `uwui` does, without a GPU.
- Depend on an engine crate besides `slime-color`, which leaves with it; `scripts/check.sh`
  checks it ([ADR-0244](../../docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).
- With Vulkan, Direct3D 12 or Metal, open the library, a device or a window, submit, wait for the GPU,
  or show a type of ash's, windows' or objc2's in its public interface: raw handles and pointers alone
  cross ([ADR-0359](../../docs/adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)).
- With WebGPU, ask for an adapter, a device or a canvas element, submit anything but the copy of a
  page of its atlas, wait, or listen to the device's uncaptured errors, which are its host's.
