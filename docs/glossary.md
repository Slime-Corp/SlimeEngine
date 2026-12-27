# Glossary

Terms that this project defines, or uses with a narrower meaning than usual. Standard Rust and
game-development vocabulary is not repeated here. Entries are in alphabetical order.

**Action (game).** Something that the player can do, named by the game, such as `forward` or `look`
(`slime_sim::Action`): an *input* is its value. The game's table says which keys and mouse buttons
give it (`slime_app::Controls`, [ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).

**Action (interface).** What a person or an agent does to an interface: a button pressed, an
*intent* of navigation, or a *declared action* to run (`uwui::action::Action`). A person's
input becomes actions; an agent sends them; the program reads them from a queue and does what they
ask ([ADR-0142](adr/0142-input-and-focus.md)). Each carries its *origin*.

**Adapter.** A GPU as wgpu sees it, through one graphics API: a discrete or integrated GPU, or a
software driver such as lavapipe or WARP. The engine opens one adapter's *device* to use it.

**Adoption (entity).** A game taking an entity out of the scene that spawned it, with its
descendants whose identities are under its own, and giving it a key of its own
(`slime_world::World::adopt`), so that it outlives the scene, as a companion who follows the hero
from one level to the next; its *former identity* is kept, and saves keep it, so that references
written before find it ([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md),
[ADR-0125](adr/0125-saves-per-scene.md)).

**ADR (Architecture Decision Record).** A short document in [`docs/adr/`](adr/README.md) that
records one decision: its context, the decision, the alternatives rejected and the consequences.

**Agent bench.** A fixed set of tasks given to the same agents, with the same words, in the
engine or in uwui and in their rivals, each with its own tools for agents; it measures success, the
tries, the tokens and the time, each figure with its models, their versions and its date, at each
release. The engine's tasks: a system of a game written, a level built from a brief, a bug fixed
from a crash report, a scene brought within its budget, against Unreal, Unity and Godot
([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)). uwui's: a screen from a mock-up,
a feature added, a bug fixed, a port to the web, against other frameworks
([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)). Not built yet.

**Alpha mask.** Not drawing the fragments of a surface whose alpha falls below a cutoff, so that
a texture can cut shapes out of it: glTF's `MASK` alpha mode (`slime_render::AlphaMode`).

**Ambient light.** A constant light that reached every surface from every direction, the stand-in
for the light of the surroundings until the *environment* replaced it
([ADR-0039](adr/0039-image-based-lighting-computed-on-the-cpu.md)).

**Anti-aliasing.** Smoothing the steps that an edge makes across the pixels: without it, a nearly
horizontal edge steps by a whole pixel at long intervals. The renderer uses *multisample
anti-aliasing* ([ADR-0056](adr/0056-stage-3d-anti-aliasing-and-spot-light-shadows.md)), or none, as
each *view* chooses ([ADR-0127](adr/0127-the-settings-of-a-view.md)).

**Application.** A desktop program built on the engine's UI framework that is neither a game nor
the editor, kept outside this repository: the framework's third client, which Stage 6d gives a
shell to run in ([ADR-0170](adr/0170-applications-on-the-ui-framework.md)).

**Application time.** The sum of the deltas of all frames so far (`FrameTime::elapsed`). It
falls behind wall-clock time when a frame delta is limited, for example after a pause.

**Asset cache.** The GPU objects of the meshes that a game draws, with their materials and
textures, kept by *asset ID* outside the *world* (`slime_render::AssetCache`): the world names
assets by ID and holds no GPU object. It loads what *requests* ask for in batches, in the
background, each whole, keeps what their *request handles* hold, drops what is *releasable* past
its budgets, and loads again what changed in new *cooked data*; when its *device* is lost, the game
makes a new cache with the new renderer and the requests of the old one
([ADR-0084](adr/0084-what-the-world-draws.md),
[ADR-0120](adr/0120-a-frame-that-owns-what-it-draws.md), [ADR-0128](adr/0128-asset-requests.md)).

**Asset ID.** The identity of an *asset*: a random 128-bit UUID kept in the *metadata file* beside
its source, so that it stays the same when the file is moved or renamed. A *sub-asset*'s ID is
derived from its file's ([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Asset kind.** What an *asset* is, a texture, a mesh, a theme, by a name that the *manifest* writes
(`slime_assets::AssetKind`): bare for the engine's, after the crate's name for another's. An
*importer* makes its assets, and the crate that uses them reads them
([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).

**Asset request.** Asking the *asset cache* for assets, with a priority (*now*, *soon* or *later*),
which returns a request handle: while a request handle lives, its assets stay in memory or keep
loading; once none does, a load not done is cancelled and a loaded asset is *releasable*, dropped
least recently held first once the cache passes its kind's budget
(`slime_render::AssetCache::request`,
[ADR-0113](adr/0113-asset-requests-residency-and-priorities.md),
[ADR-0128](adr/0128-asset-requests.md)).

**Asset.** Data that a game loads rather than builds in code: a texture, a mesh, a material, a
scene. Each comes from a *source asset* and reaches the game as *cooked data*
([ADR-0069](adr/0069-the-asset-pipeline.md)).

**At rest.** A program with nothing to do: no input, no animation, no load, no request. At rest,
the editor and applications draw no frame and have no *own wake-up*; a game paused or hidden draws
nothing ([ADR-0175](adr/0175-the-quality-bar.md)).

**Attachment (bone).** A component that hangs an entity on a bone of another entity's skeleton,
naming the entity and the bone; saves and scene files hold it as any reference
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md)). Decided, not built yet.

**Backdrop (interface).** The fill that a *layer*'s root lays over the whole window below it,
behind its own box: a modal layer's, which the editor's look gives its theme's scrim, dims what takes
no input while it is open, and so does the *prompt*'s *person's root* (`PaintStyle::backdrop`,
[ADR-0157](adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md)).

**Base (save).** What a *world* held when the game *settled* it, which its *saves* compare it
with: the world keeps a copy of each value at its first change after its entity was settled, and
the identity of each entity settled that the run destroys, so that a save costs what changed
([ADR-0125](adr/0125-saves-per-scene.md)).

**Behaviour (uwui).** Code that measures, draws or takes input for one *element*, a field's text or a
knob, through one public trait: the program gives its description at each build, the tree keeps its
state. Decided, not built yet ([ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)).

**Binary encoding (documents).** The engine's own encoding of a *document* in bytes, without its
types: its keys and texts once each, then its values, each a tag and what it holds. A reader reads it
as it reads the text, and its errors name the byte (`slime_serialize::encode`,
[ADR-0094](adr/0094-the-binary-encoding-of-documents.md)).

**Bind group.** A set of GPU resources that a pipeline's shaders read together, bound at one
`@group` index: uniform and storage buffers, textures, render and depth targets, and samplers
(`slime_gfx::BindGroup`). Its
*bind group layout* says which bindings it has and what each holds (`slime_gfx::BindGroupLayout`,
[ADR-0026](adr/0026-resource-binding-and-depth.md)).

**Binding (layout).** What the view's code gives an element that a *layout (screen)* names, by
its name: a value, a handler or a slot's view. A layout's change applies the bindings again to
the elements made anew; one whose element is gone, or now of another kind, waits unused, with a
note ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). Not a
*bind group*'s bindings, nor the prototypes' closures that a signal runs again.

**Blank window.** A program that shows an empty window and draws nothing in it, measured on each
machine and each screen beside the programs on uwui and their rivals: what any window already costs,
its driver's memory, a start, power and the GPU's floor. A program's *own cost* is what it adds
above it ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)). uwui's is
`uwui-desktop`'s example `blank`: the desktop host's platform layer and its half that reaches the
GPU, drawing an empty list, again at each input, so that input to present has a floor too: above it, a
program's own cost is what an application adds to the host. A comparison with rivals needs another,
which holds nothing of uwui's and is not written yet ([`debt.md`](debt.md);
[ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)).

**Blending.** Laying a color over what a *render target* holds by its alpha, rather than replacing
it, as a pipeline of the GPU layer may (`slime_gfx::Blend`): glass, smoke, the soft edges of icons
and lines. A material blends with the alpha mode `Blend`, which only *unlit materials* draw before
Stage 9a sorts transparent surfaces by their depth
([ADR-0129](adr/0129-drawing-for-the-editor.md)).

**Blind test (by people).** People comparing captures without knowing which is which: of the
engine and of Unreal on the same scenes, or of the engine and of games, at the end of each stage
that touches rendering; stylised scenes, menus, faces and sound are judged so too. The owner and
relatives first, the community after 0.14
([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)). Not an *image test*, which a
program checks.

**Block (world).** Sixteen values of a component's storage side by side, whose summary, the latest
tick at which one of them changed, lets a reader of what changed skip those that did not
(`World::changed`, [ADR-0119](adr/0119-the-worlds-ticks-blocks-and-log.md)).

**Block compression (BC).** GPU texture formats that store each block of 4 × 4 texels in a fixed
number of bytes, which the GPU decodes as it samples: BC7, one byte per texel, for colour and other
data, and BC5, two channels, for normal maps. Cooked textures are compressed in them
([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Bloom chain.** The levels of the *bloom*, each half the size of the one before: the scene's light
filtered down into them, then averaged back up into a blurred copy that the tone-mapping pass
mixes in.

**Bloom.** The light a lens or the eye scatters around where it lands, which the renderer adds by
spreading a share of each pixel's exposed light, its strength (`Scene::bloom`), into a halo that
falls with the square of the distance; energy-conserving: the light is taken from where it lands,
so that a uniform image is unchanged ([ADR-0040](adr/0040-bloom.md)).

**BRDF (bidirectional reflectance distribution function).** How much of the light arriving at a
surface from one direction it reflects towards another: what the *metallic-roughness model*
computes.

**BRDF table (scale and bias).** The table, by n·v and roughness, of the two numbers A and B such
that a surface reflecting f0 at normal incidence reflects f0 A + B of a uniform *environment*
(single scattering): the second factor of the *split sum*. The renderer computes it on the CPU once
per process, 32 × 32 ([ADR-0039](adr/0039-image-based-lighting-computed-on-the-cpu.md)).

**Build for shipping.** A game built without its default features, `--no-default-features`, so
without `slime-app`'s `development` feature and the dev *overlay*: it holds neither the
*development channel* nor the overlay. It is built in the profile `shipping`, release's optimised
across the game's crates ([ADR-0221](adr/0221-compiling-within-its-budgets.md)). The checks build
*Hunna Wood* without its default features, in debug builds, and fail if it holds either
([ADR-0122](adr/0122-the-development-channel.md),
[ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)).

**Calibration ratio.** A benchmark's median on the *reference pair* over its median on the
*measuring machine*, the same commit, build and settings, the GPU's clock at `profile_peak`
([ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md)), for the GPU's time, the CPU's time or a
compiling step apart. A figure taken on the measuring machine is checked against its budget once
multiplied by it, never by less than 1 ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).

**Camera-relative rendering.** Drawing in world space moved so that the camera's eye is at the
origin: the renderer subtracts the eye from every position, all `f64`s, on the CPU, so that the
GPU's 32-bit floats hold small numbers near the camera, as precise 10 000 km from the world's
origin as at it ([ADR-0048](adr/0048-rendering-relative-to-the-camera.md),
[ADR-0079](adr/0079-the-engines-own-world.md)).

**Candela (cd).** The unit of luminous intensity, lumens per steradian: the strength of a point or
spot light (`intensity`). A surface facing such a light d metres away receives intensity / d² *lux*.

**Canvas.** What uwui draws in two dimensions, after the *views*, into any target: boxes with
rounded corners and borders, their shadows, boxes filled with a gradient between their corners'
colors ([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)), and images, each clipped,
in the order given (`uwui_render::canvas::Canvas`, drawn by the `CanvasRenderer` of each graphics
interface, and by the engine through `slime_app::InterfaceRenderer`). Into an sRGB target, its
colors mix as their *sRGB encoding*'s values do, as design tools mix them
([ADR-0137](adr/0137-the-canvas.md)). The engine's UI framework draws its *display list* through it,
glyphs as images of the *glyph atlas* ([ADR-0132](adr/0132-the-engines-ui-framework.md)).

**Carrier (agents).** The code that owns a connection of uwui's *core for agents*: it gives the
core's session the bytes that came, and sends the bytes that the session gives back. On the
desktop, it is `uwui-channel`'s listener and client, on a Unix socket or a named pipe of the user's
own, with a *token*, which the engine's `slime-channel` uses
([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
[ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
For uwui's *MCP* library, the carrier is what takes its requests to a program, a request at a
time: `uwui_mcp::Carrier`, which an MCP server's own type is, `slime-mcp`'s over the engine's
([ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)).

**Cascade (cascaded shadow maps).** One of the *shadow maps* that together hold the shadows of a
directional light: what the camera sees up to the light's shadow distance is split along its axis
into slices, and each slice gets its own map, as many texels across for less ground near the camera,
so that shadows there are finer. The renderer draws four, each twice as deep as the one before, in
the tiles of one *shadow atlas* ([ADR-0064](adr/0064-cascaded-shadow-maps.md)), and shades a point
with the finest cascade that holds it, which fades into the next across a band at its edge
([ADR-0065](adr/0065-reading-the-cascades.md)).

**Cause (interface).** Who made a change of an interface: the person, the program itself or an agent,
carried through *signals*, layers and tasks, where *origin* names who did one action. Decided, not
built yet ([ADR-0403](adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md)).

**Channel for agents.** uwui's link between a running program and the tools that drive it,
`uwui-channel`, renamed `uwui-agent-channel` as it leaves: the program's listener at a Unix socket or a named pipe of the user's own, and the
tool's client, carrying the session of uwui's *core for agents*. The *development channel* is it,
with the engine's *families*
([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Checkpoint (plan).** A check of a stage so far that the *owner* makes by hand between two of its
*milestones*, whose findings adjust the plan: Stage 6c has two, the owner trying the editor after
Play, then building a part of the game's zone again by hand as the stage's exit asks
([`docs/stage-6c.md`](stage-6c.md), [ADR-0155](adr/0155-the-editors-design.md)).

**Checks (the).** The automated checks of the *definition of done*, which `scripts/check.sh` runs
and the six Linux CI jobs run unchanged, one for each of its parts, `lint`, `headless`,
`windowed`, `game`, `gles` and `web` ([ADR-0123](adr/0123-the-linux-checks-in-two-jobs.md),
[ADR-0155](adr/0155-the-editors-design.md),
[ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md)): formatting, clippy (for Windows too), the
build, the tests on lavapipe, rustdoc, the dependency rules, the source assets and their cooking,
the samples without a display server and, with the sample game, in a headless Yuna compositor, and
the links between documents ([`CONTRIBUTING.md`](../CONTRIBUTING.md#checks)).

**Class (element).** A name that the code building an *element* gives it, by which the rules of a
*style sheet* select it (`Element::class`); an element holds any number
([ADR-0141](adr/0141-style-sheets-and-themes.md)).

**Client of the engine.** A crate or program built on the engine's public API only, which no engine
crate depends on: the examples, the games, such as *Hunna Wood*, the editor (`slime-editor`), the
dev *overlay* (`slime-devui`), and the benchmarks (`slime-benches`).

**Cluster (text).** The characters that one or more *glyphs* draw together, and that a caret
never splits: a letter and its marks, a conjunct of Devanagari, a ligature, an emoji sequence
([ADR-0136](adr/0136-the-interfaces-text.md)).

**Color well.** A widget of the engine's interface that shows a color, and opens, as it is pressed,
a *picker* below it: a square of saturation and value, strips of hue and alpha, the color's channels
and its hexadecimal code (`uwui::tree::Kind::ColorWell`,
[ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)).

**Command.** A change of the world asked for outside a *fixed step*, by the editor, the dev
*overlay*, a tool, a load, a *presentation* or the *simulation*'s own update, queued by the *host*,
up to a bound, and applied between two steps, before the image of its frame, *game time* paused or
not ([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)). A
game's own is a variant of its enum of commands (`slime_sim::GameCommand`), as a restart; the engine's is a
value that names its entities by their *persistent identities* (`slime_world::Command`,
[ADR-0109](adr/0109-stable-references-and-undo.md),
[ADR-0134](adr/0134-the-editors-core.md)): a property set, an entity created, a prefab placed, an
entity deleted, a parent and a *rank* given, a component attached or detached, and what a deletion
took out restored. Applying one gives back the command that undoes it, which the editor's history
keeps; it is written as text, which the editor's *journal* holds.

**Command (interface).** A name, such as `page.close`, that a *shortcut* or an element of a
*layout (screen)* gives: that of a *declared action*, or, for a button of the mouse, of a *gesture
(interface)* ([ADR-0142](adr/0142-input-and-focus.md),
[ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). Not a *command*
of the world.

**Comparison sampler.** A sampler that compares a reference depth with the depths stored in a
*depth target* instead of reading them: each pixel read gives 1 where the comparison holds and 0
where it does not, and linear filtering blends the four nearest results
(`slime_gfx::ComparisonSampler`, [ADR-0033](adr/0033-gpu-layer-for-multi-pass-rendering.md)).
Shadow maps are read this way. See *percentage-closer filtering*.

**Composed widget (uwui).** A *widget* made by a function that puts *elements* together, with signals of its
own, and no *behaviour*: a dock, a palette of commands ([ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)).

**Component ID.** The number by which a *world* knows a *component* type, given in the order types
are first attached. It stays in the process: files name types through *reflection*
([ADR-0082](adr/0082-the-worlds-storage-and-handles.md)).

**Component.** A piece of data that an *entity* holds, such as its transform, a light or a collider:
an entity holds at most one component of each type, and the *world* stores components by type
([ADR-0079](adr/0079-the-engines-own-world.md)). Every component type has *reflection*
([ADR-0085](adr/0085-reflection.md)), and clones
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md)).

**Content area (interface).** The part of a target that the program's roots fill: the *window's
rect*, less the bar of the *window's frame* where uwui draws one (`uwui::tree::Ui::set_window_frame`,
[ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md),
[ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).

**Control (face).** One movement of a face, named after the muscle that makes it, such as raising the
inner brow: a value that each character maps to its own bones, shapes or textures. The engine names 61;
an *intent (face)* drives several. Decided, not built yet ([ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md)).

**Cooked data.** Files in the engine's own formats that a game loads without parsing or converting
anything, made from *source assets* by *cooking*. They are never committed: the cooker keeps them
in a cache under `target/` ([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Cooking.** Turning *source assets* into *cooked data*: importing them, computing what a game would
otherwise compute as it loads them (mipmaps, tangents) and compressing textures. The engine's
program `slime-cook` cooks, before the game runs ([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Core for agents.** uwui's session through which an agent, or any tool, reads and drives a
program: messages in JSON-RPC 2.0, a first message that names the agent, and *families* of
requests, each at its version; it holds no connection, which its *carrier* owns. The engine's
*development channel* speaks it (`uwui-agent`, [ADR-0218](adr/0218-one-core-for-agents-in-uwui.md),
[ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)).

**Counter (benchmark).** A figure that a benchmark's scenario gives the same on every machine and
at every run: draw calls, items, elements, elements visited, the bytes of a save, allocations. CI
checks that each equals the one that `benches/counters.txt` records
([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)), and measures no time.

**Creation bench.** Fixed tasks done in the engine and in Unreal by the same person and agents:
a square kilometre of dense forest with a village, a character imported and animated, a lit
interior, a short cutscene, a quest with its dialogue. It measures the human time, the agents'
tokens and the machine's waits, imports, cooking, shaders and light, the quality judged in a *blind
test* ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)). Not built yet.

**Crash report.** A text file that uwui's desktop host writes when a panic ends a run, in the
application's crash directory under the user's state directory: the panic's message, where it came
and its backtrace, the application's and the host's versions, the system, the GPU and its driver,
the home directory written `~`. Nothing leaves the machine
([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)).
The engine writes none yet ([ADR-0176](adr/0176-fuzzing-and-crash-reports.md)).

**Cube texture (cube map).** Six square images on the faces of a cube, which shaders read by
direction: the face is the axis along which the direction is longest
(`Gpu::create_cube_texture`).

**Culling.** Not drawing the triangles that face one way, usually the back faces of closed
meshes, which their front faces hide anyway (`slime_gfx::CullMode`). A triangle faces the front
when its vertices wind counter-clockwise on screen. The renderer chooses it per draw, from the
material's double-sidedness and from whether the instance is *mirrored* (ADR-0035). Not to be
confused with *frustum culling*.

**Cursor (of a list).** The opaque text that a *page* of a long list gives as `next` while more
may follow, and that a tool gives back as `cursor` for the rest; the editor's journal and the log
give `end`, a cursor at their end, from which what is written later is read. It is bound to the process and to
the page's maker, and stale once another took the place of either (`uwui_agent::page`,
[ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)). Not the pointer's cursor.

**Cursor held.** The cursor that a window keeps, hidden, where it was while the *raw motion* of the
mouse turns what a program turns with it, a camera (`Window::set_cursor_held`,
[ADR-0157](adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md)).

**Debug group.** A named section of the commands of a render pass, shown by GPU capture tools such
as RenderDoc (`RenderPass::debug_group`).

**Declaration (style).** One *leaf* of a `Style` that a rule of a style sheet, or an element's
own style, sets, with its value: `LayoutStyleDeclaration::Padding(SidesDeclaration::Top(12.0))`. A
leaf is a field that holds no struct of its own declarations, or an element of an array: a style
has 66. A rule is a list of declarations, which the cascade applies in order to a style; a derive
of uwui's generates them from the style's types
([ADR-0229](adr/0229-styles-typed-as-declarations.md),
[ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).

**Declared action.** An action that a program declares once, by a name such as `file.save`, a label,
its parameters and what it asks of who runs it, for its menus, its *shortcuts*, its palette and
agents (`uwui::declaration`, [ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)),
who list and run them by the *family* `actions`
([ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).

**Definition of done.** The conditions a milestone must meet before it is reported as finished,
listed in [`AGENTS.md`](../AGENTS.md#definition-of-done).

**Depth bias.** An offset that a pipeline adds to the depth of what it draws before the depth
test: a constant part, and a part proportional to how steeply the triangle's depth changes from
pixel to pixel (`slime_gfx::DepthBias`). A *shadow map* is drawn with one, so that a surface does
not shadow itself where its depth and the stored one differ only by rounding, which would cover
it with dark specks (*shadow acne*).

**Depth target.** A texture holding, for each pixel, the depth of what was drawn there, with
which a render pass keeps the nearest surface whatever the order the surfaces are drawn in: the
*depth test* (`slime_gfx::DepthTarget`, `slime_gfx::DepthState`). Later passes can sample it, as
a *shadow map* is read. Depths are reversed (*reversed depth*).

**Depth-only pass.** A render pass without a *render target*, which writes depth only into a
*depth target*, with pipelines that have no fragment stage (`Gpu::render_depth`): how a *shadow
map* is drawn.

**Description (family).** A *family*'s messages, and those of the *core for agents*, in a file kept
with their code, `families/interface.txt`: one line for each message, value and field, read from
their types' JSON Schema, prose dropped. Its test fails while it does not show the messages as they
are (`uwui_agent::description`, [ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).

**Development channel.** The link between a running game and the tools that drive it: the *MCP*
server, tests, and from Stage 6c the editor. It speaks uwui's *core for agents*, the engine's
*families* on it, carried by uwui's channel for agents. A game started with a *token* in its
environment listens at a socket or a pipe of the user's own; through it, a tool pauses, steps and reads the game, changes
its world, plays it with keys, captures its image or one of its views, reads and changes its views'
settings, reads its *reports*, picks the entity at a pixel, reads and uses its interface element by
element ([ADR-0143](adr/0143-what-agents-see-of-the-interface.md)), and saves and loads its run
(`slime-channel`, `uwui-channel`,
[ADR-0110](adr/0110-how-the-editor-runs-a-games-code.md),
[ADR-0122](adr/0122-the-development-channel.md)). The *editor's program* listens the same way, and
answers the editor's requests ([ADR-0135](adr/0135-the-editors-program.md)). A *build for
shipping* has none.

**Device (GPU).** The engine's connection to an adapter: it creates GPU resources, and its
*queue* receives the work to execute (`slime_gfx::Gpu`). It is *lost* when the driver crashes or
is reset, the GPU is removed, or it runs out of memory: its objects can then no longer be used,
and the run stops ([ADR-0022](adr/0022-losing-the-gpu-device.md)), unless the application chose to
go on with a new device, for which it creates its objects again
([ADR-0075](adr/0075-recovering-from-a-lost-gpu-device.md)).

**Display list.** What an interface of the engine's UI framework draws in a frame, as data that the
framework owns and hands over: boxes, shadows, texts laid out and parts of images, each with its
clip, those that it hides whole left out (`uwui::display::DisplayList`). `uwui-render` turns it into a *canvas*,
its texts' glyphs read from the *glyph atlas* ([ADR-0132](adr/0132-the-engines-ui-framework.md),
[ADR-0139](adr/0139-text-drawn-and-the-display-list.md)).

**Dithering.** Adding a little noise to values before they are rounded to the steps of an output,
so that the rounding keeps their average and a slow gradient shows an even grain instead of bands
one step apart. The renderer dithers 8-bit outputs by up to one step
([ADR-0051](adr/0051-dithering-8-bit-outputs.md)).

**Docking (editor).** Arranging an editor's panels inside its window, in splits of any number of
children, each with its share of the space, *stacks of tabs*, and panels that float over the
window; a panel closed keeps its place, hidden, to come back there. The arrangement, the panels'
layout, is kept per user and per project in a *layout file*, outside the repository
([ADR-0155](adr/0155-the-editors-design.md)). `uwui`'s dock builds it, and the editor's panels
lie in its regions, which the user resizes and rearranges
([ADR-0172](adr/0172-regions-of-tabs.md),
[ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).

**Document (serialization).** A file that holds one *value* of a registered type, or several at
their places as a *save* does, written by the engine's writer and read through the types'
descriptions: a TOML table of its fields, the versions of its types past 1 under `$versions`, and
the conventions of `slime_serialize::format` for what TOML lacks; or the same in the *binary
encoding* ([ADR-0086](adr/0086-serialization.md)).

**Door (agents).** What a program decides of each hello of uwui's *core for agents*
(`uwui_agent::Door`): a hello that gives the *carrier*'s *token* is welcomed, and one that gives a
*grant* where the door asks; one of an agent that the person refused in this run is refused; any
other waits while the *prompt* asks the person, or is refused by a door that asks no one, as a
program that a tool started has
([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Double-sided material.** A material whose back faces are drawn too, shaded with their normals
reversed (glTF).

**Drawings (view).** What a client, an editor or a tool, draws into a *view* besides the scene, at
two points of its frame (`slime_render::Drawings`): in the scene, lines and instances hidden by
what is in front of them, as a grid or the icons of lights; over the image, lines over everything,
as the box of what is selected ([ADR-0115](adr/0115-what-the-gpu-layer-gives-the-editor.md),
[ADR-0129](adr/0129-drawing-for-the-editor.md)).

**Drawn just in time (frame).** A frame of uwui's desktop host that starts as late as its measured
work allows before the compositor takes its image, at the signal plus the period less its work and
a margin, or at once when that time has passed: an input that comes before it reaches that image
while frames run, and frames stay in step with the display. On Windows, only where
`UWUI_JUST_IN_TIME` asks it, and once enough *prompt images* are known
([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md),
[ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md),
[ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).

**Drag and drop (interface).** An element made draggable, pressed and moved past a few pixels, is
carried onto another made a *target of drops*, which a release over it gives the element, and where
in the target, from its top to its bottom; Escape gives it up. Agents drop through the same action
([ADR-0168](adr/0168-rearranging-the-hierarchy.md)). Not the editor's drop of what is selected on
what lies below it, `edit.drop`.

**Driven (component).** A component that the game, an animation or physics computes again, so
that its value of the moment does not matter: saves, the overrides of a *prefab* and a level
written back leave it as its author wrote it. An entity marks which of its components are driven
with the `Driven` component, which lists their types (`slime_world::Driven`,
[ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md),
[ADR-0124](adr/0124-driven-components-keys-and-created-entities-in-levels.md)).

**Driver.** The loop that decides when frames run and what time each one represents. `run` has a
headless driver (frames back to back, simulated time) and a windowed driver, called back by the
windowing library's event loop, which measures real time, asks for frames at a limited rate and
runs them on *redraw requests*. All drivers run frames the same way
([ADR-0010](adr/0010-main-loop-ownership.md)). Not to be confused with a GPU driver.

**DXC.** Microsoft's DirectX Shader Compiler, `dxcompiler.dll`, which wgpu uses on Direct3D 12 when
it lies beside the program: the engine's Windows programs ship it, and its code draws about twice as
fast as *FXC*'s ([ADR-0066](adr/0066-shipping-dxc-beside-the-programs.md)).

**Dynamic offset.** The start of the range of a *uniform buffer* that a *bind group* binds, given
each time the group is bound (`RenderPass::set_bind_group`) rather than when the group is created,
as a multiple of `Gpu::uniform_offset_alignment`. One buffer and one group then serve many draws,
one range each: the views of the tiles that the renderer's shadow passes draw
(`slime_render::Renderer`). The instances' values are in a *storage buffer* instead
([ADR-0117](adr/0117-frustum-culling-and-instancing.md)).

**Editor's program.** The editor's process, `slime_editor::run`: an application of the engine whose
*simulation* is the editor's core and whose *presentation* is its window, or none with
`--headless`, which opens a level, keeps its *journal*, and answers a person through its window
and the tools and agents that edit the level through the *development channel* alike; a game's
editor package calls it with the game's types, the `editor` example with the engine's
([ADR-0135](adr/0135-the-editors-program.md),
[ADR-0156](adr/0156-the-editors-window-and-its-operations.md)).

**Element (interface).** A part of an interface of the engine's UI framework, in its tree: a box, a
label, an image, a button, a box that scrolls or a list, with its typed style
(`uwui::tree::Element`). It lasts from one frame to the next, named among its siblings by its
*key* ([ADR-0140](adr/0140-the-tree-of-elements.md)).

**Element's contract (uwui).** What an element promises and is promised, whoever writes it, uwui, a
theme or a program: measured, laid out, drawn, given input and focus, read by screen readers and
agents. Five ADRs hold it, [ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md) first; uwui's stages build it.

**Emission.** The light a surface gives off, added to the light it reflects: glTF's emissive
factor, its strength (`KHR_materials_emissive_strength`) and its texture, in *nits*.

**Engine-owned type.** A type of an engine crate that holds an object of a third-party library and
exposes only what the engine needs, so that the library's types never appear in a public API: the
GPU objects of `slime_gfx` hold wgpu's, `slime_platform::Window` holds winit's
([ADR-0011](adr/0011-windowing-with-winit.md), [ADR-0016](adr/0016-gpu-layer-with-wgpu.md),
[ADR-0017](adr/0017-gpu-resource-types.md)).

**Entity.** One thing in a *world*: a handle, made of an index and a generation, to which
*components* are attached, with a parent and children in the world's hierarchy. Handles are never
written to files: files and saves name an entity by its *persistent identity*
([ADR-0079](adr/0079-the-engines-own-world.md)).

**EntityRef.** A reference to an entity by its *persistent identity*, which finds the entity's
handle when the entity is loaded, and waits for it otherwise: files and saves write it, whatever
scene its target belongs to
([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md)). Decided, not built yet.

**Environment.** The surroundings of a scene as the renderer draws and reflects them: a *sky* drawn
on the CPU into a *cube texture* and its *prefiltered levels* (`slime_render::Environment`,
[ADR-0039](adr/0039-image-based-lighting-computed-on-the-cpu.md)).

**Event (core for agents).** A notification of JSON-RPC's, which nothing answers. A *family*'s
event, `family/name`, is one that a program sends a tool unasked, which the family declares and
the welcome lists: it tells a state, its current value once the tool
subscribed, then each change, a newer value replacing one not yet written. The engine's one event
is `play/time`, how game time stands ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).

**Example.** A runnable program in the `examples/` directory that demonstrates one feature.

**Exposure value (EV100).** A photographer's measure of an *exposure*, in stops, at the
sensitivity ISO 100: log2(N² / t) for an aperture N and a shutter time t in seconds; one more is
one stop darker. About 15 for direct sunlight, 7 for a lit room. Its exposure is
1 / (1.2 × 2^EV100), the convention of Frostbite and Filament; the `scene` example's slider moves in
it.

**Exposure.** What the scene's light is multiplied by before it is written into the *HDR* target,
then tone mapped (`slime_render::Scene::exposure`): a linear factor; 1 leaves it as it is, 2 is one
photographic stop brighter. The scene pass applies it (*pre-exposure*,
[ADR-0037](adr/0037-lights-in-physical-units-and-pre-exposure.md)).

**Eye and lock (editor).** The two buttons at the end of a row of the editor's *hierarchy* whose
entity has a *persistent identity*, which hide or show, lock or unlock it and the entities below it. What is hidden is not drawn
nor picked, and a drop passes through it; what is locked is drawn but not picked. They are the
user's, kept in memory by persistent identity while the level is open, never written to it nor
undone ([ADR-0169](adr/0169-the-eye-and-the-lock.md)). Not the world's `Hidden` component, which is
the level's.

**Facade (uwui's).** The one crate that an application on uwui in the core's look names: it holds
the call that starts the application, chooses the host for the platform, and stands above uwui's
core, its renderer, its components and the core's look. Another look is a crate beside it. The
engine and libraries of components depend on the core, never on it. Decided, built in uwui's first
stage as `uwui-app` ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
[ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)).

**Face (font).** One font of a font file, at one point of its variations, a variable font's
weight among them: what draws a run of *glyphs* ([ADR-0136](adr/0136-the-interfaces-text.md)).

**Family (agents).** A named group of requests and events of the *core for agents*, `play` for
`play/pause`, versioned on its own: a tool and a program that speak another version of one refuse
that family alone. The engine's are `play`, `world` and `editing` (`slime-channel`,
[ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)); uwui's
are `interface` and `actions`, the *declared actions*, which `uwui` answers with its feature `agents`
and the engine's channel carries
([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md),
[ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).
In uwui's *MCP* library, a family's tools come together as a `uwui_mcp::Family`, with its paragraph
of the server's instructions; a server's own tools, which send no request of the core, are none
([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)).

**Fast group.** What runs a whole number of times within one *fixed step*, a car's tyres for instance:
it reads the world as the step finds it, and gives back its forces at the end. Decided, not built yet
([ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md)).

**Field (interface).** An element that the user types in: of text, one line or several, or of a
number, which a drag changes too. It keeps what the user types, its selection and its undo, and the
program reads it as actions, *changed* at each edit and *committed* by Enter, as the focus leaves
it or as the program removes it, once the user changed it (`Element::text_field`,
`Element::number_field`, [ADR-0145](adr/0145-text-edited.md)). A field of a *secret*, as a password,
draws a mask, one `•` for each character, and gives its text to the program alone
(`Element::secret_field`,
[ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)).

**Filtered importance sampling.** Reading each sample of a Monte Carlo integral of a texture from
a blurred level of it whose texels cover the solid angle the sample stands for, which removes the
noise of sharp features with few samples (Křivánek and Colbert); the *prefiltered levels* are
computed so.

**Fingerprint (scene).** The FNV-1a hash of what a scene was resolved from: a glTF scene's cooked
bytes, or a scene file's *binary encoding* and its *prefabs*' fingerprints. A *save* names each
scene that its world spawned with its fingerprint, and loading reports the scenes whose fingerprint
changed since ([ADR-0087](adr/0087-the-worlds-documents.md),
[ADR-0091](adr/0091-scene-documents-and-placements.md),
[ADR-0095](adr/0095-cooked-scene-files.md)).

**Firefly.** A tiny, very bright pixel, such as a highlight smaller than a pixel, whose *bloom*
blinks as its coverage of the pixel changes from frame to frame. The renderer does not filter them
(ADR-0040).

**First useful frame.** The frame by which a program's start is timed: for the editor and
applications, the first image presented, its window, panels and menus drawn, the level's meshes
possibly still loading ([ADR-0189](adr/0189-first-measures-of-time.md)). A *level opened* is timed
until its viewports draw it whole.

**Fixed step.** A duration of time, constant for a run, in which code that must not depend on
the frame rate advances (`slime_sim::time::FixedStep`). A frame runs zero or more fixed steps.

**Floor (of limits).** The least that the engine needs of a GPU adapter's limits, such as how many
textures a shader reads or how large a buffer is: WebGPU's default limits. A device opens with
every limit that its adapter offers, and an adapter below the floor is refused, the limit named
(`slime_gfx::GfxError::BelowFloor`, [ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md)).

**Focus (interface).** The element that the keys reach first, a button or a *field*, which Tab moves
in the order of the tree and the arrows to the nearest element on screen, within its scope: the top
*modal root*, or the root that holds it ([ADR-0142](adr/0142-input-and-focus.md)).

**Font stack.** The font families that a text's style names, in order of preference: a character
takes the first font that has it. Without the system's fonts, a character that no font of the
stack has is missing; with them, the system's fallback finds a font, which is named for the
characters of that writing system from then on ([ADR-0136](adr/0136-the-interfaces-text.md)).

**Forced colours.** A system's setting for people who need their own colours, Windows' contrast
themes and the web's `forced-colors`: the system gives a few colours by their *roles*, text and its
background, selected text, disabled text, links, a button's face and its text, and every colour of
an interface gives way to them, its shapes kept. Not the *roles* of screen readers. Decided for
uwui, built in its Stage 1
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)).

**Former identity.** What an entity was called before: before a game *adopted* it, which the world
keeps and saves write ([ADR-0125](adr/0125-saves-per-scene.md)); or before it was renamed, or moved
into a *prefab* or out of one, which its *scene file* says under `former`. Saves, overrides and
references that named it so find it ([ADR-0362](adr/0362-levels-of-several-files.md)).

**Frame callback.** A Wayland compositor's signal that a window can show a new image, sent in step
with the display while the window shows, and seldom or never while it is hidden. On Wayland, a
frame waits for it ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).

**Frame contract.** What the world gives the renderer at each frame, and how: a frame that owns
what it draws, built by `slime-world-render`, drawn in one or more *views*, each object naming a
material of some *kind* ([ADR-0111](adr/0111-the-frame-contract.md)). The frame that owns what it
draws, the kinds, the views and their settings are built.

**Frame scheduler (frame limiter).** The part of the windowed driver that schedules frames and
waits between them, so that the engine asks for at most `AppConfig::max_frame_rate` frames per
second on average. With the default *present mode*, it paces the frames
([ADR-0021](adr/0021-frame-pacing.md), which calls it the timer, or the schedule), except while
the window *holds its frames*, or the GPU has more than one image left to finish
([ADR-0344](adr/0344-images-that-never-queue-up.md)).

**Frame.** One iteration of the main loop. Its *delta* is the time it represents: the time since
the previous frame, limited to a maximum (`slime_sim::time::FrameClock`).

**Frame's time (interface).** The time at which a frame of uwui is expected to show, which its
motion reads, one for each window that presents. Its *source* says how the host knows it: given by
the platform, predicted from past presentations, asked of the platform, ready under a variable
refresh, on the display's grid, or simulated in tests. `slime-app` gives the frame's start until
M6c.Q2f ([ADR-0227](adr/0227-the-time-that-motion-reads.md),
[ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)).

**Frames on demand.** A program's loop that runs a frame only when something asks for one, an event
of the window, a request of the *development channel*, the interface while it moves or once its
next frame is due, the program or another thread through a waker, rather than at the scheduled
rate: an idle editor runs none (`AppConfig::on_demand`,
[ADR-0156](adr/0156-the-editors-window-and-its-operations.md)). A program with a window turns
them on or off while it runs (`Context::set_on_demand`), as a game does while it is paused
([ADR-0185](adr/0185-rest-checked-in-ci.md)).

**Frustum culling.** Leaving out of a pass the *instances* that it cannot show: those whose box,
the smallest box around their mesh, lies outside the volume that the pass's camera or light covers,
its *frustum*. The scene pass does it for the camera's view, the shadow passes for each *cascade*
and each spot light (`slime_render::Renderer`,
[ADR-0117](adr/0117-frustum-culling-and-instancing.md)): an instance that the camera does not see
may still cast a shadow into its view.

**Fullscreen triangle.** One triangle larger than the target, which covers every pixel of it,
built by the vertex shader from the vertex index without a vertex buffer: how a pass that
processes a whole image, such as tone mapping, draws.

**Furnace test.** A white object inside a uniform *environment* must reflect exactly its radiance,
and disappear into it: any loss or gain of light shows.

**FXC.** The older shader compiler of Direct3D, part of Windows, which wgpu uses on Direct3D 12 when
*DXC* is not beside the program, with a warning in the log: its code is slower
([ADR-0066](adr/0066-shipping-dxc-beside-the-programs.md)).

**Game time.** The time of a game's *simulation*, apart from *real time*: it advances at a
speed, 1 by default, less to slow the game down, more to hasten it, and not at all while it is
paused, when the *host* runs one fixed step at a time on demand; its fixed steps keep their
duration at every speed (`slime_sim::time::GameTime`, [ADR-0107](adr/0107-the-execution-model.md)).
The frame's real time times the speed is what it advances by.

**Gesture (interface).** What a button of the mouse does in a program while it is held, `orbit`, by the
name that a table of *shortcuts* binds the button to (`uwui::tree::Ui::set_gestures`): the program
reads the button itself, and nothing runs it as a *declared action*.

**Gizmo.** The *handles* that an editor draws over a selection to move, turn or scale it with the
mouse ([ADR-0115](adr/0115-what-the-gpu-layer-gives-the-editor.md)); the editor's code calls where
they stand, their *pivot*, their axes and their size, a gizmo (`handles.rs`).

**Handles (editor).** The arrows, squares, rings and cubes that the editor draws over the image of
its viewport, about the selection's *pivot*, which a drag of the left button moves along an axis or
in a plane, turns about an axis or scales, each drag one step of the history through an *open step*
([ADR-0161](adr/0161-the-open-step-and-the-handles.md)). Not the world's entity handles, nor the
asset cache's *request handles*.

**glTF.** The Khronos Group's format for 3D scenes: meshes, materials, textures and a node
hierarchy, as a JSON file with binary buffers, or as one GLB file with everything embedded. The
cooker, `slime-cook`, imports both ([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Glyph atlas.** Textures that hold each *glyph*'s image once, for every text that draws it, in
pages of coverage for letters and of colors for emoji (`uwui_render::UiRenderer`, and `uwui_render::vulkan::UiRenderer`): a glyph is
rasterized the first time a draw asks for it, and the glyphs that no draw asked for the longest
leave first once the atlas holds its budget
([ADR-0139](adr/0139-text-drawn-and-the-display-list.md)).

**Glyph key.** What names a *glyph*'s image: its *face*, its index there, its size, the *subpixel
position* of its origin, and its representation, coverage or color. Equal keys share one image
([ADR-0136](adr/0136-the-interfaces-text.md)).

**Glyph.** A shape that a font draws: a letter, a form that a letter takes when it joins its
neighbours, a ligature of several, a mark, an emoji. *Shaping* turns text into glyphs.

**GPU time.** How long the GPU took to run a render pass, measured by timestamps written at its
start and its end (`slime_gfx::GpuTimer`) and read back a few frames later; `None` on adapters
without timestamp queries. A `GpuTimer` times the passes of one *submission*, each apart. Each
*view*'s statistics report one per kind of pass (`scene_gpu_time`, `tone_mapping_gpu_time`, the
bloom's passes summed) with the CPU time of its part of the call (`slime_render::RenderStats`,
`View::stats`).

**Grant (agents).** The credential of 128 bits that the person gives an agent by *Always allow
this agent* on the *prompt*: the welcome gives it the tool, which gives it as its hello's secret in
a later run to be welcomed without a prompt, from the executable and under the names that it was
given to; the program keeps its hash by BLAKE3 with the *level (agents)* that it gives back
(`uwui_channel::Grants`), the tool the grant itself (`uwui_channel::Keys`)
([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
[ADR-0333](adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
[ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).

**Graphics API.** The interface between programs and GPU drivers: Vulkan (the engine's choice on
Linux) and Direct3D 12 (on Windows). wgpu translates the engine's calls into one of them.

**Guard (world).** What reaching a *component* to change it gives (`slime_world::Mut`): it reads
as the value, and its first write stamps the value with the world's *tick*, so that readers learn
that it changed; reaching a value without writing it changes nothing
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md)).

**Guarded door.** The one method through which `slime-gfx` lends its wgpu device, its queue, an
encoder and the wgpu objects behind its targets and textures to code that draws with wgpu itself,
`slime-app`'s bridge to uwui (`Gpu::with_wgpu`): it runs that code under the engine's policy, a lost
device and memory that runs out as errors, any other error of wgpu a panic, and submits what it
recorded ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).

**Guarded element.** An element of a program on uwui that asks something of the person alone, such
as keeping what an agent proposes (`Element::guarded`): no agent acts on it, on what it holds
nor on the layers opened from them, and it takes no press in the half second after it showed, moved, asked for another answer, its window
took the focus, what covered it moved or went, or a menu or a dialog closed, nor one begun before. A
*person's root* is apart from the program's interface; a guarded element is part of it ([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).

**Half-precision float.** A 16-bit floating-point number (IEEE 754 binary16): 11 significant bits,
values up to ±65 504. The channels of `Rgba16Float` render targets, which the engine converts to
`f32` by hand when it reads them back (`Gpu::read_float_render_target`).

**Hardware tier.** A class of computers that the engine runs on, from handheld PCs and modest
computers at high frame rates to high-end ones: a game picks the lowest it supports, and each
technique of the renderer belongs to a tier ([ADR-0098](adr/0098-the-games-the-engine-aims-at.md)).
Three are named, handheld, modest and high, each by a reference machine and budgets, which the
[quality bar](ROADMAP.md#4-quality-bar) holds; an enthusiast tier comes with ray tracing
([ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md),
[ADR-0138](adr/0138-the-high-tier-at-3840-2160.md)); a *minimal* tier, below the handheld one,
holds 2D and light games ([ADR-0208](adr/0208-the-engines-promises-and-systems.md)).

**Headless.** Running the engine without a window, renderer or audio output. It is a normal
configuration, used by automated tests and, later, by dedicated servers.

**Held row (interface).** A row of a list that stays in the tree though it no longer shows, or though its entry
left the data, because a person is busy in it. Decided, not built yet ([ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)).

**Hierarchy (editor).** The editor's panel that shows the level's entities as a tree, each parent's
children below it, indented, folded or not as the user chose, which selects, searches and renames
them, and rearranges them by drags and by Alt and the arrows; the editor flattens the world's tree
into rows and builds only those that show ([ADR-0167](adr/0167-the-hierarchy.md),
[ADR-0168](adr/0168-rearranging-the-hierarchy.md)). Not the world's hierarchy of parents and children itself,
which `World::set_parent` keeps.

**High dynamic range (HDR).** Colors not limited to 0 to 1, such as the light a scene reflects
before it is mapped to the display's range by *tone mapping*. The engine draws them into
`Rgba16Float` render targets: the renderer draws the scene into one per *view*, at the size of the
rectangle it draws into times its *render scale*, which its tone-mapping pass reads.

**Hold (game time).** What a game sets while it is not ready to be played, a zone that loads: held
and not paused, game time stands still, without touching the pause that the player and the tools
set; steps asked for while paused run all the same (`Context::hold`,
[ADR-0122](adr/0122-the-development-channel.md)).

**Holds its frames (window).** A window whose redraw asked for has not come, on Wayland until the
*frame callback*, whose size is zero, as a minimized window's on Windows, that the system says is
covered whole, on X11 and macOS, or whose surface is given up. Meanwhile the loop wakes on no
schedule of its own, but to make the surface again, and runs a frame only for what asks from
outside, an event, a wake or the development channel
([ADR-0187](adr/0187-a-hidden-window-at-rest.md), [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).

**Host.** What runs a game's *simulation*: it owns the world, *game time* and *real time*, the
input, the *commands* queued and the decision to stop (`slime_sim::Host`), and runs the *phases* of
a frame that change the world. What drives it says when a frame runs: the game's program
(`slime_app::run`), which adds the *presentation* and which the editor starts as its child process
and drives through the *development channel*, a test, and one day a dedicated server
([ADR-0107](adr/0107-the-execution-model.md),
[ADR-0110](adr/0110-how-the-editor-runs-a-games-code.md)).

**Host (uwui).** What embeds *uwui* and calls it, owning the loop: it gives uwui its surface, its
input, the system's keyboard, the lifecycle, the clipboard and the bridge to accessibility, and
draws when uwui asks for a frame. uwui's desktop host (`uwui-desktop`), a Kotlin program on
Android, a web page and the engine's own loop are hosts ([ADR-0181](adr/0181-uwuis-scope.md)). It talks to uwui
through three channels: *events* that it gives and that answer at once, *questions* that uwui
answers from its live state, and *outputs* that it reads after each event and frame; and it gives
uwui one *waker*. Each time it wakes it runs a *step*: the events that came, then a frame or a wake
([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
[ADR-0249](adr/0249-the-hosts-api-its-items-and-their-table.md)).

**Host's core (uwui's desktop host).** What uwui's desktop host holds that is no platform's: the
pacing of frames and the rest, the events' times anchored, the wakes and the termination signals,
and the application's run, every time given to it, tested without a window; each platform's layer
drives it
([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)).

**Host's clock (interface).** The one clock in which a *host* gives uwui every time, of frames,
of input and of what waits, in whole nanoseconds (`uwui::time::Instant`): one that counts the time
the machine spends suspended, so that what waits ten minutes ends ten minutes later, sleep or not.
`slime-app` reads `CLOCK_BOOTTIME` on Linux and the performance counter on Windows
([ADR-0227](adr/0227-the-time-that-motion-reads.md),
[ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)).

**Hot reload.** Replacing, in a running game, the *cooked data* or the shaders that changed on
disk, without restarting the game. `slime-cook watch` cooks again the sources that change, and a
game started with `--watch` loads its scenes again when their cooked data changes, keeping what did
not change ([ADR-0076](adr/0076-hot-reload-of-cooked-data.md)), and the renderer's shaders when
their files change ([ADR-0077](adr/0077-hot-reload-of-shaders.md)). A game on a *world* carries its
run into the world spawned anew from the scenes that changed (`World::carry`,
[ADR-0093](adr/0093-saves-and-hot-reload-with-placements.md)).

**Illuminance.** The light a surface facing a light receives from it, in *lux*, which the *BRDF*
turns into the light the surface reflects: a `DirectionalLight`'s `illuminance`, and what a point
or spot light gives at a distance (ADR-0035, ADR-0037).

**Image part (camera).** The part of a camera's image that a *view* draws, as fractions of the
whole image's width and height (`slime_render::ImagePart`): the whole image's projection is moved
and scaled so that the part fills the view, and parts drawn side by side make the whole image, for
a split screen of one camera or a magnifier. Its shadows are those of the whole image
([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).

**Image test.** A test that renders offscreen and compares the result with a *reference image*,
pixel by pixel, within a tolerance that absorbs how drivers round colors and filter textures
([ADR-0018](adr/0018-reference-image-tests.md), amended by
[ADR-0028](adr/0028-image-tests-tolerate-a-few-pixels.md),
[ADR-0030](adr/0030-image-tests-strict-on-the-reference-driver.md) and
[ADR-0054](adr/0054-image-tests-allow-0-2-percent-on-other-drivers.md)).

**Image-based lighting (IBL).** Lighting surfaces with the light of their whole surroundings, read
from images of it, here an *environment*, rather than from *punctual lights* alone.

**Imported target.** A target of the *render graph* that outlives the frame and that the graph
does not create: the output, which may be a window's image that changes every frame, and the
*shadow atlases*, the sun's cascades' and the spot lights'. It holds what it held before the frame,
so a pass may sample it without an earlier pass drawing into it ([ADR-0041](adr/0041-render-graph.md)).

**Importer.** What cooks the source files of some extensions, glTF files or images, into assets of
the *kinds* it makes, at a version of its own (`slime_cook::Importer`). A cooker holds the
engine's, and those that a game or another crate adds (`slime_cook::Cooker`,
[ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).

**Index buffer.** A buffer of indices into a vertex buffer, so that the triangles of a mesh share
vertices (`slime_gfx::IndexBuffer`).

**Input (as data).** The values of a game's *actions* (`slime_sim::Input`), never keys, which the
*host* keeps, from the window's events, a server's or a test's script. Each *fixed step* reads those
of its own span of time, each change with its place in the step, and is told when none came
([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).

**Input method (IME).** The system's means of typing what a keyboard has no keys for, Chinese,
Japanese or Korean: the keys compose a text, shown in a field under a line, which the user then
commits (`slime_input::Ime`, [ADR-0145](adr/0145-text-edited.md)); the *clause* is the part of it
that the method is converting, under a thicker line. What it composes is kept as typed when the focus leaves
([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)).

**Input to present.** The time from a person's input reaching the window, a key, a button, the
pointer, its raw motion, the wheel or the *input method*, to the end of the present of the next image, measured
inside the program; the compositor and the display add more. A trace holds each interval. An
input is *at rest* when no frame runs as it comes, *in motion* when frames run; in motion, its
budget is the next image ([ADR-0189](adr/0189-first-measures-of-time.md),
[ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)).

**Input to shown.** The time from the same input to when its image showed, as the platform tells it
(Wayland's `wp_presentation`, DXGI's statistics on Windows): what *input to present* leaves out of the compositor's time, measured
beside it where the platform tells it ([ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)).

**Instance (render).** One thing the renderer draws: a *mesh*, a *material* and a transform from
the mesh's space to world space (`slime_render::Instance`). A render *scene* is a flat list of
them, built for each frame.

**Instancing.** Drawing with one draw call the *instances* that share a mesh and a material, each
reading its own values, its transform among them, from a storage buffer by its index
([ADR-0115](adr/0115-what-the-gpu-layer-gives-the-editor.md)). Each pass of the renderer draws so
the instances of one pipeline, material and mesh that it keeps (`slime_render::Renderer`,
[ADR-0117](adr/0117-frustum-culling-and-instancing.md)).

**Intent (face).** What a face expresses, whatever the character: joy, a mouth of speech, blinking. It
drives the *controls (face)*. Decided, not built yet ([ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md)).

**Intent (navigation).** What a key, and later a gamepad, means to an interface whatever the
program: next, previous, up, down, left, right, accept, cancel (`uwui::action::Intent`). The
interface moves the *focus* for the first six ([ADR-0142](adr/0142-input-and-focus.md)).

**Interface component.** In uwui, an element with a behaviour of its own, a button, a switch, a
list to choose from: the *widgets* of today. Its behaviour, focus, keys and *role* are uwui's; its
*parts* are its theme's ([ADR-0222](adr/0222-what-a-theme-is.md)). Not a *component* of a world.

**Interface's executor.** In uwui, what runs the interface's tasks on its thread, within a frame or
a *wake*: each task owned by the scope that started it and cancelled with it, its timers on its
root's clock, whose next deadline the host waits for. Other threads change *signals* through a
channel that a task receives ([ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md),
[ADR-0227](adr/0227-the-time-that-motion-reads.md)).

**Interpolation factor.** The fraction of a fixed step accumulated but not yet run
(`FixedStep::alpha`), between 0 and 1. Used to draw a state between the last two fixed steps:
`World::interpolated_transform` draws what moved during the last one there
([ADR-0084](adr/0084-what-the-world-draws.md)). Games read it from
`GameTime::alpha`.

**Irradiance.** The light that reaches a surface from every direction of its hemisphere, each
weighted by the cosine of its incidence, in *lux*: a matte surface of albedo c reflects
c × irradiance / π. The roughest of the *prefiltered levels* holds the irradiance divided by π.

**Journal (editor).** The editor's *steps*, as text, written to a file as they are made, undone and
done again, each with its *signature*, each *command* naming entities by their *persistent
identities*, after the text of each file of the level as it was when the journal started: an editor
that crashed is recovered from it, with its history, and a test or an agent replays an editing session
([ADR-0109](adr/0109-stable-references-and-undo.md), [ADR-0134](adr/0134-the-editors-core.md)).
The *editor's program* keeps one per level's file, and recovers by itself, as it starts, a journal
that holds steps that the level's file does not, which a crash or a stop without writing leaves
([ADR-0135](adr/0135-the-editors-program.md)).

**Kept copy (family).** A *family*'s *description* as it stood when its version was raised,
`families/interface.3.txt`, never edited after: what its test holds the family to until the version
is raised again (`uwui_agent::description`, [ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).

**Kept signal.** In uwui, a *signal* named by its author in its scope, whose value a reload keeps:
written through `serde` by its scope's path and its name, then read into its type as the new code
has it. A signal not named starts again at each reload
([ADR-0210](adr/0210-signals-named-for-a-reload.md)).

**Key (element).** What names an *element* among its siblings, a name or a number, given by the code
that builds it (`uwui::tree::Key`); the keys from below its *root* down to it, after the root's
number, make its *path (element)*, which names it for agents, tests and saved layouts
([ADR-0140](adr/0140-the-tree-of-elements.md)).

**Kind (material).** A way of lighting a surface that the renderer knows by registration: its
shaders, its parameters described by reflection, and the passes it draws in. The physically based
material is the first kind, an *unlit material* the second; games register theirs from Stage 9a
([ADR-0111](adr/0111-the-frame-contract.md),
[ADR-0115](adr/0115-what-the-gpu-layer-gives-the-editor.md),
[ADR-0129](adr/0129-drawing-for-the-editor.md); `Material::kind`,
`Renderer::describe_materials`).

**Kind of a point.** What a point of a window is for its platform: the interface's, a part of the
*window's frame*, its caption, a button or an edge, or neither, which the host lets through
(`uwui::tree::Ui::point_kind`, [ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)).

**Kit (prefabs).** The *prefabs* that a level is built from, one per variant of a piece of terrain,
a tree, a rock or a prop, each with its collider, placed and arranged in the editor rather than
scattered by a script ([ADR-0155](adr/0155-the-editors-design.md)). *Hunna Wood*'s zone moves onto
one at Stage 6c.

**KTX2.** The Khronos Group's file format for GPU textures, which holds every mipmap level of a
texture in its GPU format: the format of cooked textures
([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Label (GPU object).** The name given to a GPU object when it is created, required by every
creation method of `slime_gfx::Gpu`. Error messages and GPU capture tools show it.

**lavapipe.** Mesa's Vulkan driver that renders on the CPU. The checks and CI use it on Linux, so
that GPU tests give the same results on every machine, including machines without a GPU. It is
the *reference driver* of the image tests.

**Layer (interface).** A root of an interface that the interface places over the others, beside an
element, at a point or floating, kept within the window, and that may close as the user leaves it,
a press outside it or Escape: a menu, a list to choose from's options, a tooltip, a floating panel,
a dialog (`Ui::open_layer`, [ADR-0150](adr/0150-layers.md)). Not a *layer* of a scene.

**Layer (scene).** A part of a level that holds a condition on the state of a game's story, such
as "after the quest X", and exists only while it holds; the editor shows or hides each layer
([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md)). Decided for Stage 9b, not built
yet.

**Layout (document).** How a *save* or a *scene file* lays out its sections and keys, which a
reader reads before their values (`slime_world::outline` reads a scene file's); its `layout` key
gives the version of that layout: `layout = 5` for the saves that hold each entity's differences
from its *base*, the earliest layout of saves read, each later one read through its upgrade from
the one before ([ADR-0288](adr/0288-saves-migrated-from-their-layout-5-on.md)), and 1 for scene
files
([ADR-0091](adr/0091-scene-documents-and-placements.md),
[ADR-0093](adr/0093-saves-and-hot-reload-with-placements.md),
[ADR-0101](adr/0101-saves-and-identities-that-never-mislead.md),
[ADR-0125](adr/0125-saves-per-scene.md)).

**Layout file (editor).** A document of KDL that holds the layout of an editor's panels (*docking*),
after the version of its format, and the default layout that it was made from, by its name and
version, such as `editor 1`: the file of the user's state directory that keeps a program's layout,
`<program's name>.layout.kdl`, and a default, the editor's own or the one that a game's editor
package gives. A layout kept against another default is set aside; one of a later format is left as
it is ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md),
[ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).

**Layout (screen).** In uwui, a screen's structure written as data in a file, in KDL 2.0: a tree
of *elements* by their kinds, each with an optional name, its classes, literal texts and the
*command (interface)* that a press runs, and *slots* that code fills. Code binds a named element by its name;
the name keys it among its siblings, so that its state stays when a sibling comes before it, not
when an ancestor changes. A layout holds no expression and no style. A theme's *parts*
are written the same way. Decided, not built yet
([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). Not a *layout
file (editor)*, which holds docks.

**Layout (zone).** In *Hunna Wood*, what decides how the game plays in its zone: the size of its
ground, its colliders, where the hero starts and the places of the key, the door, the campfire and
the terrace. A save gives the numbers of the layout of the zone that it was made on, and one of
another layout, a number further from the zone's than a small tolerance, is not resumed; *hot
reload* starts the run again when the layout changes
([ADR-0088](adr/0088-saving-and-resuming-a-run.md),
[ADR-0101](adr/0101-saves-and-identities-that-never-mislead.md)).

**Leading profile.** One of the three profiles of games that each stage is planned and checked
against: the realistic open world, stylised action and the 2D game; for the other profiles, an ADR
checks only that its design does not block them, read against their *minutes of play*
([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md)).

**Leaf (reflection).** A part of a *value* that holds no other parts, which an edit sets whole: a
number, a boolean, a text, an option, a reference to an asset or an entity, an empty list, or an
enum whose variant holds no data (`slime_reflect::Registry::leaves`).

**Leaf card.** A quad textured with leaves, whose texture's alpha cuts them out (an *alpha mask*):
many of them make the foliage of a tree for a fraction of the triangles that modelled leaves
would take.

**Level (agents).** What an agent's session may ask of a program, each level holding those before
it: *look*, every request that changes nothing; *act*, what a person could do in the program's
window; *everything*, which only the tool that started the program has, as a command by any
name. The person chooses *look* or *act* on the *prompt*, and changes it at the *mark*; the program
refuses a request past it (`uwui_agent::Level`,
[ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
[ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).

**Levels of life (characters).** How fully a game's characters live, each level lighter than the
one before: *visible*, drawn in the crowd; *alive*, near the player, each with a schedule,
perception and a memory of the player's acts; *simulated out of sight*, lighter still. Their
figures come at Stage 10a ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)).

**Line (drawings).** A segment between two points of the world that a client draws into a view, as a
band that faces the camera, a width in the output's pixels wide, its edges smoothed over a pixel
(`slime_render::Line`, [ADR-0129](adr/0129-drawing-for-the-editor.md)).

**Linear color.** A color whose values are proportional to the light they stand for, so that
light adds and multiplies them as they are: twice the value is twice the light. Displays and
image files store colors *sRGB-encoded* instead. Every color of the engine's API is linear, a
`slime_color::LinearColor` ([ADR-0045](adr/0045-one-linear-color-type.md)).

**Live value.** A cell of uwui's tree that any thread writes without a lock, keeping its latest
value, the highest since it was last read, or a short ring of its history, and that an element
reads as it is drawn: a meter or a playhead moves without the application's code, styles or layout
([ADR-0205](adr/0205-signals-change-uwuis-interface.md)).

**Log (world).** The entities that left a component's storage, per storage, and those destroyed,
for the world, each with its *tick* (`World::removed`, `World::destroyed`); past a limit, a log
forgets its older half, and a reader older than what it holds is told to read the whole world
again ([ADR-0119](adr/0119-the-worlds-ticks-blocks-and-log.md)).

**Logical key.** What a key means with the current keyboard layout and modifiers
(`slime_platform::Key`): on a French AZERTY keyboard, the first letter key of the top row gives
the logical key `"a"`. Suits shortcuts and text. See also *physical key*.

**Logical pixel.** A pixel of the window as the user sees it; the *scale factor*
(`Window::scale_factor`, `Event::ScaleFactorChanged`) says how many *physical pixels*, the
display's, it covers. The sizes of `WindowConfig` are logical; `Window::inner_size`,
`Event::CursorMoved` and render targets are physical.

**Look (an application's).** The theme at the bottom of a root's stack: its values, rules and parts,
with its fonts and icons, and its sets of values for light, dark and high contrast. uwui gives one,
sober; every other is its program's, as Material 3 Expressive is Opium's. Each root names its look
when it is made, or names none, and it may be replaced while the root runs. Decided, built in uwui's
Stage 1 ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
[ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)).

**Look (the editor's).** The fonts and the style made for the interfaces of the engine's editor and
of its dev overlay. Its next one, *Carbon*, is decided and drawn, not built
([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)). Today's: Geist and Geist Mono, a style sheet, and *themes* stacked, a base of scales, one
of colors, dark, light or high contrast, and a compact one (`uwui::look`, built with
`uwui`'s feature `editor-look`; [ADR-0148](adr/0148-widgets.md),
[ADR-0149](adr/0149-the-looks-foundations.md)).

**Look file.** A game's file that chooses its look: each effect after the frame, and the curve of
*tone mapping*. Nothing in the engine is on by default: a new game starts neutral, its curve Khronos
PBR Neutral written in its look file, or from one of several looks very unlike each other
([ADR-0215](adr/0215-the-engine-measured-against-the-market.md),
[ADR-0216](adr/0216-light-geometry-and-the-gpus-floor.md)). Not built yet: the renderer's curve of
tones is fixed today.

**Lux (lx).** The unit of *illuminance*, lumens per square metre: the strength of a directional
light (`illuminance`); about 100 000 for direct sunlight, 400 at sunrise.

**Manifest (assets).** The list of what was cooked for a game: each *asset*'s ID, kind, cooked file
and size, and the IDs it needs to load ([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Mark (agents).** What a program shows while an agent is attached: a *person's root* that names
each agent, numbered where two give one name, with its *level (agents)*, *Look* or *Act*, which the
person changes there, *Detach*, which holds for the rest of the run, and *Forget this agent* for one
*granted*; the tool that drives the program for the person, let in by the *pass* for it, is not
named; it stands on each window, in no agent's capture (`uwui::agents::consent::Mark`,
`uwui_channel::Listener::attached`,
[ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
[ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).

**Mark (performance).** A moment of a *performance (character)* that its gestures hang on, at a distance
in seconds: a word, a contact, a pause. A voice recorded again more slowly moves its marks, and the
gestures with them. Decided, not built yet ([ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md)).

**Marquee (editor).** A rectangle that the user drags over the *viewport* with the left button, which
selects what is drawn inside it, the outermost *placement* of each, as the GPU's *picking* finds it:
what is hidden or locked is not selected ([ADR-0159](adr/0159-picking-and-the-selection.md),
[ADR-0169](adr/0169-the-eye-and-the-lock.md)).

**Mask order.** The order in which an element's style is made, field by field: its kind's base, the
selected rules in the order of their files, then its *own style*'s base, for each field unless the
last rule that set it names a state, then its own states that hold
([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).

**Material.** How a surface looks, with glTF's *metallic-roughness model*: a base color,
metallic and roughness, normal, occlusion and emissive textures each read with a *sampler*, an
alpha mode and double-sidedness (`slime_render::Material`, from `MaterialData`;
[ADR-0035](adr/0035-physically-based-materials.md)). Its values can change while a game runs,
but not its textures, its sidedness or the kind of its alpha mode (`Material::set_values`, or
`Material::set_parameters` through reflection). It is of a *kind*, the physically based one; an
*unlit material* is of the other.

**MCP (Model Context Protocol).** An open protocol through which coding agents, such as Claude
Code and Codex, call the tools of other programs. The engine's own server, `slime-mcp`, lets them
drive a running game through its *development channel*, and edit a level through the editor's
program ([ADR-0099](adr/0099-ai-agents-drive-the-engine.md),
[ADR-0122](adr/0122-the-development-channel.md), [ADR-0135](adr/0135-the-editors-program.md)). It
stands on uwui's MCP library, `uwui-mcp`, which gathers a server's tools by *families*, and gives
the interface's to any program on uwui
([ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)).

**Meaning (interface).** What an interface's tree says to whoever reads it without seeing it, an
agent or a screen reader: each element that a person reads or uses, its *role*, its name, a
field's value, its states, the actions it takes now, where it shows and its *path*; made when asked
(`Ui::meaning`, [ADR-0143](adr/0143-what-agents-see-of-the-interface.md)). What changed in it since
it was last taken is given to each *reader of meaning*, element by element, each marked as its
meaning changes and named by a number that the interface never gives again
(`Ui::take_meaning_changes`, [ADR-0146](adr/0146-screen-readers.md)).

**Reader of meaning.** One reader of what a target's part of an interface means, a screen
reader's window, or the *waits on elements* of one target, which follows its own changes: the interface keeps its
marks apart from every other reader's (`Ui::add_meaning_reader`,
[ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)).
A *reader for waits*, which the waits on elements of a target share, takes every element marked
for its meaning but those whose bounds or path alone changed, no modal root's whole changes, and
every element removed or moved away
([ADR-0312](adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md)).

**Measuring machine.** The machine whose figures check the budgets, the owner's desktop, an RX
9070 XT and a Ryzen 7 7800X3D since 2026-12-18, through its *calibration ratios* ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).

**Menu bar.** The row of an interface's menus, *File*, *View*, whose items open them below; the
keys move along it and between its menus, and F10 or Alt alone reaches it (`Element::menu_bar`,
[ADR-0150](adr/0150-layers.md)).

**Mesh.** Triangles given as vertices (a position, a normal, texture coordinates and a *tangent*
each) and indices, uploaded to the GPU into a *page* (`slime_render::Mesh`, from `MeshData`).

**Metadata file.** The file `<file>.meta` committed beside a *source asset*, which holds its *asset
ID*, a *document* of a `Metadata` value ([ADR-0069](adr/0069-the-asset-pipeline.md),
[ADR-0086](adr/0086-serialization.md)).

**Metallic-roughness model.** glTF's physically based material: a dielectric's diffuse color
under a specular layer, or a metal's reflection tinted by its color, blended by *metallic*, with
highlights as wide as the *roughness* (glTF 2.0, Appendix B; ADR-0035).

**MikkTSpace.** The common way of computing a mesh's *tangents* from its normals and texture
coordinates, which glTF's *normal textures* assume; the cooker computes them so
(`bevy_mikktspace`, [ADR-0069](adr/0069-the-asset-pipeline.md)).

**Milestone.** A small, verifiable step of a stage, listed with its goal, its done criteria and
how to test it in its stage's plan, which [`docs/PLAN.md`](PLAN.md) links to. Milestones are
numbered `M<stage>.<n>`, for example M1.3; those of a *pass*, `P<n>`.

**Minute of play.** One minute of a kind of game, written as what the engine must do in it: what
runs and how often, what the player presses, what is saved, replayed, drawn and heard. The contracts
of Stage 7 are read against one for each profile of the roadmap, all in
[`minutes-of-play.md`](minutes-of-play.md) ([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md)).

**Mipmaps.** Copies of a texture at half, a quarter, ... of its size, down to one pixel: the
*levels of detail* among which a *sampler* chooses by the size the texture is drawn at, so that a
minified texture does not alias. The engine computes them on the CPU when the texture is created
(`Gpu::create_texture`), in linear light for the sRGB formats, or takes them from the caller
(`Gpu::create_texture_with_levels`, `Gpu::create_cube_texture`); linear filtering blends two levels.

**Mirror (source assets).** The copies of the sample game's downloaded *source assets*, attached to
the releases of a GitHub repository of their own, from which `scripts/fetch-assets.sh` fetches
them ([ADR-0070](adr/0070-the-sample-games-source-assets.md)).

**Mirrored instance.** An instance whose transform has a negative determinant, such as a scale of
−1 along one axis: it turns front faces clockwise on screen, and the renderer culls its other
faces so that it keeps its front ones, as glTF does (ADR-0035).

**Modal root.** A root of an interface, a dialog over a window, that keeps the pointer from the
roots below it and the *focus* among its elements while it is there, and gives the focus back when
it is removed (`RootSettings::modal`, [ADR-0142](adr/0142-input-and-focus.md)).

**Mode of debugging (render).** What a *view* shows in place of the lit scene, to see what the
renderer computes (`slime_render::DebugMode`): the normal each surface is shaded with, the share of
the shadowing lights' light that reaches it, or its base color, written as colors as they are,
without the exposure, the bloom or the tone curve; or the light alone, the scene drawn as it is,
every surface white ([ADR-0127](adr/0127-the-settings-of-a-view.md),
[ADR-0159](adr/0159-picking-and-the-selection.md)).

**Mode of the view (editor).** What the pointer does on the level: *Place*, today's selecting and
moving, or later drawing colliders, painting tile maps or terrain. One menu at the view's corner chooses
it, and Escape goes back to *Place*. Decided, from Stage 7 ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).

**Multiple scattering.** Light that bounces between the microfacets of a rough surface before it
leaves, which a single-scattering *BRDF* loses: a white rough metal would look grey. The renderer
gives it back in the *environment*'s light, as the Khronos glTF Sample Viewer does, not in the
lights'.

**Multisample anti-aliasing (MSAA).** *Anti-aliasing* in which the GPU tests whether a triangle
covers each pixel at several points, its *samples (multisampling)*, and shades the pixel once for
the samples it covers; the *resolve (multisampling)* averages them into one pixel. It smooths the
edges of triangles, not what a shader draws inside them.

**Named layout (editor).** An arrangement of the editor's *tiles* kept under a name for a kind of work,
as Level or Profile, which the window's bar shows once there are two. Decided, from Stage 7
([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).

**Native backend.** An implementation of `slime-gfx`'s engine-owned API on a *graphics API*
directly, Vulkan or Direct3D 12, without wgpu; planned just before the editor's port onto uwui
([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).

**Nit (cd/m²).** The unit of luminance, candelas per square metre: the light that surfaces reflect
and emit and the *sky*'s, as the renderer computes them before the *exposure*.

**Normal matrix.** The matrix by which the renderer transforms an instance's normals so that they
stay perpendicular to surfaces scaled unevenly: the cofactor matrix of the transform's 3 × 3 part,
proportional to its inverse transpose, which, unlike the inverse, stays finite for a mesh
flattened along one axis. It is negated for a *mirrored instance*, by the same test that chooses
the culling.

**Normal offset.** Looking a point up in the *shadow map* moved off its surface along its normal,
towards the light, rather than pushing the stored depths back: the renderer moves it along its
triangle's own normal by 4.5 of the map's texels times the sine of the light's incidence, which
keeps flat and curved surfaces from shadowing themselves while a shadow moves by at most 4.5 texels
([ADR-0050](adr/0050-a-shadow-region-that-follows-the-camera.md),
[ADR-0063](adr/0063-a-smoother-shadow-filter.md), [ADR-0065](adr/0065-reading-the-cascades.md)). For
a spot light's tile, whose depths run along the light's axis, the sine of the angle between the
triangle's own normal and that axis replaces the incidence's
([ADR-0062](adr/0062-looking-spot-shadows-up-off-the-triangle.md)).

**Normal texture.** A texture of normals in *tangent space*, which replace a mesh's normals to give
it detail without more triangles: red along the tangent, green up the image, blue along the
normal, each from −1 to 1 stored as 0 to 1 (glTF).

**Notification.** A short message that a program gives the interface, which stacks it at the
window's bottom end and takes it away after a time that its kind sets, information, success,
warning or error; screen readers read it as it comes (`Ui::notify`,
[ADR-0151](adr/0151-rich-widgets.md)).

**Occlusion texture.** A texture whose red channel says how much of the *environment*'s light
reaches each point of a surface, darkening creases (glTF).

**Official module.** An optional crate of the engine's, which a game adds: born in a game, and
extracted once a second game needs it, between the engine, which every game has, and what stays a
game's own ([ADR-0348](adr/0348-the-engine-its-official-modules-and-the-game.md)).

**Offscreen rendering.** Drawing into an image that no window shows, a *render target*, for
example to read it back to the CPU. Image tests render this way, without a windowing system.

**OKLCH.** A color's lightness, chroma and hue in Oklab, a space of colors in which equal steps
look equal: the interface's *themes* lighten, darken and mix their colors in it, so that a step of
lightness looks the same on blue as on yellow (`slime_color::Oklch`,
[ADR-0149](adr/0149-the-looks-foundations.md)).

**On the grid (a frame's time).** The time that a frame shows, where the host reads no time of
presentation: the platform's last signal plus whole periods of the display, the first after the
frame starts, anchored again at each signal (`uwui::time::FrameSource::OnGrid`,
[ADR-0227](adr/0227-the-time-that-motion-reads.md),
[ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)).

**Open in context.** Editing a *placement*'s prefab in place, inside the level that places it, its
changes written to the prefab's file ([ADR-0155](adr/0155-the-editors-design.md)). Decided, not
built yet.

**Open step (editor).** The *commands* of a gesture that a person makes, a handle or a slider
dragged, which the editor's core applies to the level at once but neither journals nor keeps in its
history until the gesture ends: letting go makes them one *step*, Escape undoes them. Agents' steps
wait while one is open (`Editor::gesture`, [ADR-0155](adr/0155-the-editors-design.md),
[ADR-0161](adr/0161-the-open-step-and-the-handles.md)).

**Operation (editor).** One of the actions of the editor, named in one registry with its label and
its parameters, `file.save`, which menus, shortcuts, the palette and agents run alike, by its name;
its shortcut lives in the editor's table of shortcuts. Those that make a step enter the history,
those that change the selection or the window do not. Not a world's *command*, which an operation
may make; each is a *declared action* (`slime_editor::actions`, [ADR-0155](adr/0155-the-editors-design.md),
[ADR-0156](adr/0156-the-editors-window-and-its-operations.md)).

**Origin (action).** Who did an *action*: the person, through the host's input or the program, or
an agent, by the number of its session (`uwui::action::Origin`); what follows from an action keeps
its origin ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Orthographic projection.** A camera's projection in which what is farther is as large, every
pixel seen along the camera's axis, as a map or a plan is drawn (`slime_render::Projection`): a box
as high as the camera's height, as wide as its aspect makes it, from its near plane to its far one,
beyond which nothing is seen ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)). See
*reversed depth*.

**Outermost placement.** Of an entity, the *placement* that holds it and that no placement holds,
`yard/lamp 1` for `yard/lamp 1/post/light`, or the entity itself when it belongs to none
(`World::placement_root`): what a click in the editor's *viewport* selects first, a click again
going a level deeper ([ADR-0159](adr/0159-picking-and-the-selection.md)).

**Outline (render).** A line drawn around instances over a *view*'s image, as an editor shows what
is selected: from a mask of where they are, drawn at the view's *render scale*, and the scene's
depth *resolved* into one sample, in one color where the scene shows them and another where a
surface in front hides them (`slime_render::Outline`,
[ADR-0159](adr/0159-picking-and-the-selection.md)).

**Overlay (dev).** Panels on the engine's interface, in the editor's look, floating over a
program's view, to show statistics and tooling over a running game: the frame's figures, the
settings of its views, its world panel (`slime_devui::Overlay`,
[ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)). It was drawn with egui until
Stage 6b.

**Override.** A value that a *placement* sets on its *prefab*: a value changed, a component added
or removed, an entity of the prefab removed or one added, written by the scene that places it. It
stays when the prefab later takes the same value, and one whose target the prefab no longer has is
kept and reported ([ADR-0089](adr/0089-scenes-and-prefabs.md)).

**Own cost (program).** What a program adds above the *blank window* on the same machine and
screen: memory, the start, the processor, power, a frame's time and the package's size. uwui's lead
over its rivals is measured on it
([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)).

**Own style.** What an element's code writes of its style, `Element::style(|s| ...)`: the
declarations that it set, whatever their values, for its base and for its states, with the place
of the call that wrote them ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).

**Own wake-up.** A thread of a program leaving its wait when nothing outside asked it: a timer or a
poll of the program's own, not an input, a request or a load that ends. Every thread counts, its
libraries' and its drivers' too, from the context switches that `/proc/<pid>/task/<tid>/status`
reports ([ADR-0175](adr/0175-the-quality-bar.md), [ADR-0185](adr/0185-rest-checked-in-ci.md)).

**Owner.** The person who validates the project's direction and its architecture decisions.

**Page (of a list).** The part of a long list that one answer gives, bounded by bytes of JSON
within the tool's line, by a share of the frame's time past a floor of visits, and, for a list of
items, by their count, which the editor's journal, a text, has not: it
may be short, or empty, and still give the *cursor* to the rest. Its *maker* is what the list is
read from, a world, an interface or a journal, each with a number that tells it from one that took
its place (`uwui_agent::page`, [ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).

**Page (meshes).** A vertex buffer and an index buffer that hold the vertices and indices of many
*meshes*, each in a range of its own, so that draws of different meshes bind no other buffer: a
renderer and its loads place their meshes in its pages (`slime_render::Mesh`,
[ADR-0117](adr/0117-frustum-culling-and-instancing.md)).

**Palette of commands.** A layer that the interface opens over a window, a field and a list, which
finds every *declared action* without a parameter by the letters typed, in their order, and runs
the chosen one as a shortcut does (`Ui::open_palette`,
[ADR-0151](adr/0151-rich-widgets.md)).

**Pane (editor).** A part of the editor's window that holds a *viewport (editor)*: its surface, its
camera and how the user moves it, what its buttons pick, its settings. Two panes show the level
side by side; the View menu changes the one last pressed in
([ADR-0160](adr/0160-two-viewports-and-blenders-way.md)). Not a *pane (interface)*.

**Pane (interface).** An element of an interface marked as one of the places of its root that F6
moves the focus between, to its first element that takes the focus (`Element::pane`,
[ADR-0172](adr/0172-regions-of-tabs.md)): each *stack of tabs* of a dock is one.

**Part (interface component).** One of the pieces that draw an *interface component*, a switch's
track and its thumb, named, in a tree that a *theme* gives for each component it chooses, as data in
its files. Parts are drawn alone: the component keeps its behaviour, focus, keys and *role*, and a
component without parts in its theme takes the core's ([ADR-0222](adr/0222-what-a-theme-is.md)).
Decided, not built yet.

**Part (level).** Another file that holds a level's entities, named in the level's file, `[parts.<ID>]`,
so that several people change one level at once. It is storage alone: no file is in an entity's
*persistent identity*, a part is of one level, and what several share is a *prefab*
([ADR-0362](adr/0362-levels-of-several-files.md)). The editor opens it whole and writes the
files that changed ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).

**Part (save).** What a *save* holds of one region, one person or the story's facts, read, checked and put
back alone; the parts of a save are of one same step. Decided, not built yet
([ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).

**Partial value.** A *value* that leaves some of its fields out, those of its structs and variants
at any depth, its tuples, lists and options whole: what changed of a value, as a save holds it. An
*upgrade* brings it forward, told that it is partial ([ADR-0086](adr/0086-serialization.md)).

**Pass (agents).** A secret drawn from a program's *token (development channel)*, which lets in
whom it says and leads to neither the token nor another pass: an agent at a *level (agents)*, by its
names and its client's, or the tool that drives the program for the person, as the editor the game
that it plays
(`uwui_channel::Token::for_agent`, `Token::for_the_person`, [ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)).

**Pass (plan).** Milestones between two stages that fix or decide rather than add a stage's
features, such as the audit pass and the foundations pass before Stage 6
([ADR-0097](adr/0097-an-audit-pass-and-a-foundations-pass-before-stage-6.md)), not a render
pass.

**Path (element).** What names an element of an interface from one frame to the next: the number of
its root, then the keys from its root down to it, written `#0/bar/open`, a number after `#`
(`Ui::path_text`, [ADR-0143](adr/0143-what-agents-see-of-the-interface.md)). Not a *property path*.

**Percentage-closer filtering (PCF).** Reading a *shadow map* by comparing a point's depth with
several stored depths around it and averaging the results, so that the edges of shadows are soft
instead of blocky. A *comparison sampler* with linear filtering does it over 2 × 2 pixels in the
GPU; the renderer makes nine such comparisons over 5 × 5 texels, placed and weighed as Castaño
proposed, so that a shadow's edge fades smoothly over about six texels
([ADR-0063](adr/0063-a-smoother-shadow-filter.md)).

**Persistence (save).** What becomes of what the run changed of a scene's entity when the scene is
*unloaded*, as the component `slime_world::Persistence` says it, on the scene's root for its scene
or on an entity for itself: *persistent*, kept and applied again when the scene is spawned again, a
door broken open; *reset*, forgotten, the scene spawned again giving the entity as its file does, an
enemy that comes back. What is never saved is *Unsaved* or *driven*
([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md),
[ADR-0125](adr/0125-saves-per-scene.md)).

**Persistent identity.** How files and saves name an *entity*: the key that a scene was spawned
under, then the path of the IDs local to each file through the *placements* that placed it, such as
`zone/door` or `zone/lamp 3/light`, where an imported glTF node's ID is its name, or its index,
`#12`, when it has no name of its own; for an entity created outside a scene, a key that the game
chose, one part, as a scene's key, `camera` (`World::spawn_keyed`), or `created/<number>`, its rank
in the world's count of what it created so, which loading a save gives, for what the run created,
the numbers that follow the count of the world it is loaded into; and for an entity of a
*placement* made while a world runs, its root's followed by its path in the prefab,
`created/7/light` ([ADR-0079](adr/0079-the-engines-own-world.md),
[ADR-0087](adr/0087-the-worlds-documents.md),
[ADR-0091](adr/0091-scene-documents-and-placements.md),
[ADR-0092](adr/0092-a-world-written-back-as-a-scene.md),
[ADR-0101](adr/0101-saves-and-identities-that-never-mislead.md)). *Commands* name the entities
that they change by it (`slime_world::Command`); an entity's handle being a cache of it in the
editor is decided, not built yet ([ADR-0109](adr/0109-stable-references-and-undo.md)).

**Person's root.** A root of an interface that is the person's alone (`RootSettings::person`): it
stands above the program's roots, no agent lists, finds, waits on, captures or acts on it, by an
element or through the focus, and its elements take no action in the half second after its first
frame or its window's focus, a modal one's buttons disabled meanwhile; in the mark, what
takes a right away does not wait for the focus. The person's actions on it
are its host's (`Ui::take_person_actions`), never the program's, and the host draws it in a list
of its own, `Ui::person_frame`, after an agent's captures read the image
([ADR-0336](adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)). The
*prompt* and the *mark* are person's roots ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Performance (character).** How a character acts a line or a moment: its voice, face, gaze, hands
and body, in tracks of values, choices and events that one format holds, for realistic and stylised
characters alike ([ADR-0347](adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md)), one file a scene ([ADR-0370](adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md)). Speed and cost are said by other words.

**Peter-panning.** A shadow that starts a little away from the object that casts it, because the
*depth bias* pushes the stored depths back, or the *normal offset* moves the point looked up: in
the renderer, by up to 4.5 of the shadow map's texels.

**Phase (frame).** One of the parts of a frame, in their order: input; *fixed steps*, where the
*simulation* changes the world; update, where the *presentation*'s menus and the simulation read it
and send *commands*; the commands, then tools' requests; transforms; extraction, where the
presentation reads the world; render and present, where it draws without it
([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).

**Physical key.** The position of a key on the keyboard, whatever the layout
(`slime_platform::KeyCode`), named after the character it produces on a US keyboard: the first
letter key of the top row is `KeyQ` on every layout, whether it is labelled Q (QWERTY) or A
(AZERTY). Suits movement keys. See also *logical key*.

**Physical pixel.** A pixel of the display. See *logical pixel*.

**Picking.** Finding which object is under the mouse: by the GPU, from an image of an area of a
*view* where each pixel holds the number that its client gave the instance drawn nearest there,
read back a frame or more later without holding up a frame (`View::pick`); or by the CPU, a ray
against the boxes of the meshes that a world places, then their triangles, without a GPU
(`slime_world_render::Picker`). The bridge from the world numbers each instance with its entity's
handle ([ADR-0115](adr/0115-what-the-gpu-layer-gives-the-editor.md),
[ADR-0130](adr/0130-picking.md)).

**Platform layer.** The lower half of uwui's desktop host, `uwui-windowing`: it runs the
platform's loop, gives the host above it windows, a person's input with its times and the
platform's signal of frames, and takes its requests through its type `Layer`, which is no *layer*
of the interface, knowing neither uwui's interface nor the GPU
([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md),
[ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).

**Play (editor).** The editor running the game's program on the level as the editor holds it,
steps not written included, as private copies of the scenes that the game reads in place of their
cooked files, the user's files left alone; paused, stepped and stopped from a toolbar, its log in a
console ([ADR-0164](adr/0164-play.md)). The steps made while it runs are sent to the game as the
texts of the commands that they applied ([ADR-0165](adr/0165-editing-while-playing.md)). Play
builds the game with cargo as it starts it, and again as its code changes while it runs, the game
then starting again on a save of its run ([ADR-0166](adr/0166-building-the-game-again.md)). Its
*time to control* runs from the request to play to the first time that the game tells it no longer
holds its time (`play/time`), which [ADR-0110](adr/0110-how-the-editor-runs-a-games-code.md) bounds on the game's
largest level.

**Pivot (handles).** The point about which the editor's *handles* stand, turn and scale: the middle
of the origins of the outermost entities selected, those without an ancestor in the selection
([ADR-0161](adr/0161-the-open-step-and-the-handles.md)).

**Placement.** A *prefab* placed in a scene, under an ID of that scene, with its *overrides*, or
while a world runs, under `created/<number>`; the entities of a placement are named through it, as
`zone/lantern 3/light`. Not an *instance (render)* ([ADR-0089](adr/0089-scenes-and-prefabs.md)).

**Pointer (input).** What moves over a window and presses in it: the mouse, pointer 0, or a finger
or a stylus, each named from its touch until it leaves (`slime_input::Pointer`). An interface
follows one pointer at a time on each target: the *primary* finger or stylus, the first to come
while none is followed, else the mouse
([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)).

**Pose (skeleton).** Where each bone of a skeleton is at a moment: one component of flat arrays,
never saved, rather than an entity per bone
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md)). Decided, not built yet.

**Pre-exposure.** Multiplying the scene's light by the *exposure* in the scene pass, before the
*HDR* target is written, so that light in physical units fits *half precision*
([ADR-0037](adr/0037-lights-in-physical-units-and-pre-exposure.md)); the target holds that light
divided by 64, so that up to 64 × 65 504 keeps its energy for the *bloom*
([ADR-0040](adr/0040-bloom.md)).

**Prefab.** A scene placed many times, each *placement* keeping values of its own, its *overrides*,
such as a lantern placed along a path: a role that any scene plays, not a kind of file. Stage 5b
brought them ([ADR-0078](adr/0078-stage-5-in-two-halves.md),
[ADR-0089](adr/0089-scenes-and-prefabs.md)).

**Prefiltered levels.** The levels of an *environment*'s *cube texture* past the first: the sky
averaged under the reflection lobe of a growing roughness, so that one lookup gives what a rough
surface reflects ([ADR-0039](adr/0039-image-based-lighting-computed-on-the-cpu.md)).

**Premultiplied (color).** A color whose red, green and blue are already multiplied by its alpha, as
the GPU's premultiplied blending lays it over a target: a shape that covers a pixel in part
multiplies its color and its alpha alike, and an image whose texels are so before they are filtered
mixes without the dark fringes that a transparent texel's color leaves otherwise. The *canvas*'s
colors are ([ADR-0137](adr/0137-the-canvas.md)).

**Present (an image).** Hand a drawn image to the window, which shows it at one of the display's
next refreshes, as the *present mode* says.

**Present (drawing).** The moment at which an image is made, later than the last *fixed step*: what the
player drives is drawn there, moved on from that step for the image alone, the rest between the last two
steps. Decided, not built yet
([ADR-0367](adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md)).

**Present mode.** How a window shows the images presented to it (`slime_gfx::PresentMode`). With
*Mailbox*, the engine's default, each image replaces the one waiting to be shown and presenting
never waits; with *FIFO*, every image is shown in order, one per refresh, and presenting waits
while earlier images are still to be shown ([ADR-0021](adr/0021-frame-pacing.md)).

**Presentation.** The part of a game that shows it: the camera, the drawing, the dev overlay, later
sound (`slime_app::Presentation`). It reads the world, and nothing of the *simulation* but the
world, without writing it, and asks for changes as *commands*
([ADR-0107](adr/0107-the-execution-model.md),
[ADR-0121](adr/0121-a-game-as-a-simulation-and-a-presentation.md)).

**Primary modifier.** In a chord, `Primary`: the platform's own modifier of shortcuts, Ctrl on
Linux and Windows, ⌘ on macOS, while `Ctrl` names the Control key everywhere. The platform is a
value, `uwui::shortcuts::Platform`, the one the program is built for until a host or a test sets
another (`Ui::set_platform`, [ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).

**Priority (assets).** How urgently a *request* wants its assets, one of three classes
(`slime_render::Priority`): *now*, what a view draws and lacks; *soon*, what a game fetches ahead;
*later*, what is fetched far ahead and the editor's thumbnails. The loads' tasks and their copies to
the GPU go class by class, then in the order the loads started
([ADR-0113](adr/0113-asset-requests-residency-and-priorities.md)).

**Prompt (agents).** The *person's root*, modal on its target, by which a program asks the person
whether an agent may drive it, naming the agent and its client as they name themselves and the
executable as the system does: *Refuse*, which refuses that agent for the rest of the run, *Allow
this time*, or *Always allow this agent*, which gives a *grant*, in that order, at the *level
(agents)* chosen there, *Look* unless the person takes *Act* (`uwui::agents::consent::Prompt`,
[ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
[ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).

**Prompt image.** An image of uwui's desktop host whose frame started at the display's signal and was
ready half a period or more before the refresh that it aimed at: no frame drawn sooner would have
shown it sooner, so that it teaches how many refreshes the compositor itself takes, which a frame
drawn just in time is judged against on Windows
([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).

**Proposal (editor).** A step that an agent asks the person to keep: tried on a copy of the level's
world, shown in the viewports, it changes nothing of the level until the person keeps it, whole; it
is then a step that the agent made
([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).

**Property path.** Where a part of a reflected *value* is, as fields joined by `.` and indices in
brackets: `color.r`, `ids[2]` (`slime_reflect::Path`). A field of an enum is one of the variant
the value holds; an option that holds a value is gone through, to the value.

**Punctual light.** A light without size, from one direction or one point, as glTF's
`KHR_lights_punctual` defines it (`slime_render::Light`): a directional light, whose strength is an
*illuminance*; a point light, whose strength is an intensity in *candelas*, shining in every
direction; and a spot light, a point light in a cone, full within its inner angle and dark beyond
its outer one. A point or spot light's optional range is the distance at which its light reaches
zero, smoothly.

**Quality bar.** What the engine, its editor and its games are weighed against: references,
hardware tiers, and budgets, each with its figure, what measures it and where it is checked; section
4 of [`ROADMAP.md`](ROADMAP.md#4-quality-bar) ([ADR-0175](adr/0175-the-quality-bar.md)).

**Query (world).** What a game asks a *world* for: the entities that hold every *component* of
some types, with those components, `&T` to read one and `&mut T` to change it through a *guard*
(`slime_world::Query`, `slime_world::QueryMut`,
[ADR-0082](adr/0082-the-worlds-storage-and-handles.md)).

**Radar.** The project's reading, on a fixed schedule, of what changed outside it: Rust, the
dependencies, the platforms and the techniques of the stage. Each change gets a verdict, adopt now,
adopt at a named milestone, wait or not for this project, recorded in `docs/radar/`
([ADR-0323](adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md)).

**Rank (hierarchy).** An entity's place among its parent's children, the first at 0: what a
*command* that creates or moves an entity gives, and what a deletion records, so that undoing it
puts each entity back where it was (`World::set_parent_at`, `World::rank`).

**Raw motion.** The mouse's own motion, before the system's acceleration, which no edge of the
screen stops, reported while the window holds the cursor alone (`Event::RawMotion`, *cursor held*).

**Readback.** A copy of a *render target*'s texels to the CPU. `Gpu::read_render_target` waits
for the GPU to finish what was submitted before; `Gpu::read_render_target_later` starts the copy
and returns at once, its texels given once wgpu has seen the copy done, a frame or more later
([ADR-0130](adr/0130-picking.md)).

**Real time.** The frames' deltas, limited after a pause, whose sum is *application time*: the
camera and the dev overlay run on it whatever the *game time*
([ADR-0107](adr/0107-the-execution-model.md)). uwui's interface reads the host's clock instead,
uncapped ([ADR-0227](adr/0227-the-time-that-motion-reads.md)).

**Record (save of a level).** The file that the editor writes beside a level of several files before it
writes them, `zone.scene.writing`: what each held and what it is to hold. It is there only while a
save is under way; one that a crash cut is ended from it as the level opens, or given up, the record
then kept as `zone.scene.writing.discarded`
([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).

**Recording (inputs).** A run of a game kept as what it started from and what came at each step, its
inputs first, to be run again to the same bits on the version that made it. Decided, not built yet
([ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).

**Redraw request.** A notice from the windowing system that the window should be drawn now:
either the engine asked for it (`Window::request_redraw`), or the system did on its own, for
example during a resize. The windowed driver runs a frame for each one
([ADR-0020](adr/0020-rendering-in-the-main-loop.md)).

**Reference driver.** The driver that rendered the *reference images* and is held to the strict
tolerance of the *image tests*: lavapipe, recognized by its adapter name
([ADR-0030](adr/0030-image-tests-strict-on-the-reference-driver.md)).

**Reference image.** A PNG file stored in the repository that an *image test* compares its render
with. The references are rendered with lavapipe and rendered again only on purpose: after a
deliberate change of what the test draws, or after an update of lavapipe that changes them
([ADR-0030](adr/0030-image-tests-strict-on-the-reference-driver.md)).

**Reference pair.** The RX 6900 XT and the Ryzen 7 5800X, which the budgets are stated against
and the *calibration ratios* are measured from ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).

**Reflection.** What lets the engine describe the values of a type that it did not know when it was
compiled: list their properties, read and change them by name, write them to files. A type gets it
from `#[derive(Reflect)]`, under a *stable name*, and is registered in a *type registry*
([ADR-0080](adr/0080-reflection-and-serialization.md), [ADR-0085](adr/0085-reflection.md)).

**Releasable (asset).** An asset that an *asset cache* holds and no *request handle* holds any
more: kept while its kind's budget has room, so that what leaves the screen for a moment does not
load again, and dropped, least recently held first, once it has none
([ADR-0113](adr/0113-asset-requests-residency-and-priorities.md)).

**Render graph.** The renderer's description of a frame as passes, each declaring the targets it
draws into and the ones it samples (`crates/slime-render/src/graph.rs`, private): it orders the
passes by those targets, creates the *transient targets*, records the passes, four to a
*submission*, and gives each one's *GPU time* ([ADR-0041](adr/0041-render-graph.md)). It is built
again when the frame's *shape* changes.

**Render scale.** The size of a *view*'s targets against that of the rectangle it draws into,
from 0.25 to 2 (`slime_render::ViewSettings::render_scale`): below 1 it draws fewer pixels, which
the tone mapping stretches over the rectangle; above 1, more, which it averages
([ADR-0127](adr/0127-the-settings-of-a-view.md)).

**Render target.** An image the GPU draws into (`slime_gfx::RenderTarget`): an offscreen image,
which can be read back to the CPU and sampled by later passes, or the image of a window for one
frame, which can be neither.

**Renaming (commands).** The new identities that pasted *commands* create what they copied under,
one of the level for each entity that a command creates, which the identities that they name
afterwards follow, references included (`slime_world::Renaming`, `Command::read_renamed`,
[ADR-0162](adr/0162-creating-copying-and-arranging.md)).

**Report (development channel).** A named value that a game gives the tools that drive it, described
by *reflection*: its *asset cache*'s requests and memory, its views' statistics
(`slime_app::Presentation::reports`, [ADR-0128](adr/0128-asset-requests.md)).

**Request (assets).** Assets asked of an *asset cache* together, at a *priority*, which arrive
together (`slime_render::Request`); it holds each through a *request handle*
([ADR-0113](adr/0113-asset-requests-residency-and-priorities.md)).

**Request handle.** A hold on one asset of a *request* (`slime_render::AssetHandle`): while it
lives, the cache keeps the asset, or keeps loading it; its last handle dropped stops the asset's
load, or makes the asset *releasable*. It says what became of the asset, and stays valid through new
*cooked data* and a lost *device* ([ADR-0128](adr/0128-asset-requests.md)).

**Request in flight (core for agents).** A request that a tool sent and whose answer it has not
read: a connection may have several, answered in any order by their numbers; the program frees
its place once it takes the answer to write it, and answers it once even when the tool cancels it ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)).

**Resolve (multisampling).** Averaging the *samples (multisampling)* of each pixel of a multisampled
*render target* into an ordinary one, which later passes can read. The renderer weighs each sample
by its brightness, so that the edges of bright surfaces are smooth too
([ADR-0060](adr/0060-resolving-the-samples-weighed-by-their-brightness.md)). Its depth is resolved
for an *outline* by taking the farthest of the samples
([ADR-0159](adr/0159-picking-and-the-selection.md)).

**Resolved scene.** A scene resolved into what it spawns (`slime_world::ResolvedScene`): its
entities, each with its parent, its components and its path from the scene's root, the *prefabs*
that it places resolved with it and their *overrides* applied. A *scene library* resolves scene
files, and `ResolvedScene::from_cooked` a glTF scene alone; a world spawns it under a key, as often
as it needs ([ADR-0091](adr/0091-scene-documents-and-placements.md)).

**Reversed depth (reversed-Z).** Depth that runs from 1 at the near plane to 0 infinitely far,
the far plane being at infinity ([ADR-0047](adr/0047-reversed-depth-with-an-infinite-far-plane.md)),
or, for an *orthographic projection*, linearly to 0 at its far plane.
A perspective projection crowds far distances near one end of the depth range; reversed, that end
is 0, where floating-point depths are finest, so that 32-bit depths keep a precision relative to
the distance, at any distance. Passes clear *depth targets* to 0, a depth test keeps the greater
depth, and a *depth bias* is negative.

**Revision (interface).** A number that the code building a panel of an interface reads and moves
when what the panel shows changes: `Ui::build` runs the builder only when it moved
([ADR-0140](adr/0140-the-tree-of-elements.md)).

**Role (interface).** What an element is to whoever reads the interface without seeing it, named as
AccessKit names roles: `Button`, `Label`, `List`, `ListItem`, `Dialog`; given by its kind, or by its
builder (`uwui::tree::Role`, [ADR-0143](adr/0143-what-agents-see-of-the-interface.md)).

**Role (theme).** A colour that uwui's core declares and every look gives, which its components'
defaults read, with a fallback taken when the themes lack it: a *token (theme)* that every
interface declares (`uwui::theme::ACCENT` and the others,
[ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md),
[ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)). Not the *role (interface)* of
screen readers. The *forced colours*' roles will be among them. The editor's look calls the
colours of its own palette that its sheet names, surfaces, borders and texts, by their uses, not
roles.

**Root (interface).** An area that an interface lays its *elements* out on: it fills its *target*,
or lies within it for a *layer*, at the size and scale that the target's host gives, in the direction of its lines
(`uwui::tree::RootSettings`); a root laid out from right to left is mirrored
([ADR-0140](adr/0140-the-tree-of-elements.md),
[ADR-0268](adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md)).
A root over another takes the pointer where it acts, a press, the wheel or a drop, and lets it through elsewhere.

**Root's clock (interface).** The time and the *speed* that the host gives a *root* at each frame:
the host's clock at speed 1 by default, a game's time paused or slowed. The application's motion
and its tasks' timers follow it; hover, press, focus and uwui's own timings stay on the host's
clock. What runs during a game's pause is a root of its own
([ADR-0227](adr/0227-the-time-that-motion-reads.md)).

**Run of text (screen readers).** A piece of one line of a field's text, of one direction and of a
bounded count of characters, through which a screen reader reads the text and follows its caret:
each character's length, place and width, and where its words start (`uwui::tree::TextRun`,
[ADR-0146](adr/0146-screen-readers.md)). Not a run of *glyphs*.

**Run.** Several things. The running of a game by `slime_app::run`, from its `start` methods to its
`stop` methods; and, in a game, a play from a new game on, which R starts again, a *save* holds and
a resume goes on with. A third, a run as a value: a *host*, with its world and its count of steps,
of which one process holds several that never meet; decided, not built yet, its physics and its seed
([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).

**Sample (multisampling).** One of the points of a pixel at which *multisample anti-aliasing*
tests coverage and depth; not the *sample* of a stage.

**Sample game.** The game in `games/` that every stage grows from Stage 3c on, as its *sample*:
*Nightwatch*, then *Hunna Wood* from Stage 4a ([ADR-0067](adr/0067-hunna-wood-replaces-nightwatch.md)). *Hunna Wood* leaves the
repository after uwui's move, at Stage 6e's first milestone, and the *test games* take its place
([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md)).

**Sample.** What demonstrates the exit criterion of a stage: an example up to Stage 3b, the *sample
game* from Stage 3c. Every stage ends with one.

**Sampler.** How shaders read a texture: nearest or linear filtering, and what lies beyond its
edges (repeat, mirror or clamp) (`slime_gfx::Sampler`).

**Save (game).** What a run changed of a *world* since the game *settled* it, its *base*, written to
a file: the scenes spawned under keys and the *placements*, by their assets, entities removed and
created, components added, removed and changed, parents changed, entities named by their
*persistent identities*, and what the world keeps of the scenes that it *unloaded*; it begins with
what the game says of it, such as what it was made on, which can be read alone. Loading applies it
to a *start world* made from the scenes as they are now, spawning the scenes that it lacks, so that
a game update that changes a scene reaches the saves made before; what the run created takes the
numbers that follow that world's count. It costs what changed
([ADR-0079](adr/0079-the-engines-own-world.md),
[ADR-0087](adr/0087-the-worlds-documents.md), [ADR-0088](adr/0088-saving-and-resuming-a-run.md),
[ADR-0093](adr/0093-saves-and-hot-reload-with-placements.md),
[ADR-0101](adr/0101-saves-and-identities-that-never-mislead.md),
[ADR-0125](adr/0125-saves-per-scene.md)).

**Scene (cooked).** A glTF file's node hierarchy as the cooker makes it
(`slime_assets::CookedScene`): each node's name, parent, transform, meshes, light, `extras` and
*typed properties*, which a *resolved scene* turns into *entities* with *persistent identities*,
spawned under a key or placed in a *scene file* as a *prefab*. A *save* names the scenes that its
world spawned ([ADR-0069](adr/0069-the-asset-pipeline.md),
[ADR-0083](adr/0083-transforms-and-the-hierarchy.md), [ADR-0095](adr/0095-cooked-scene-files.md)).

**Scene (render).** What the renderer draws in one frame: *punctual lights*, an *environment*, an
*exposure*, a *bloom* strength and *instances* (`slime_render::Scene`), which it owns, drawn
through one or more *views*, each with its own camera. Not a scene
graph: the renderer keeps no scene between frames; `slime-world-render` builds one from the *world*
at each frame ([ADR-0084](adr/0084-what-the-world-draws.md)).

**Scene file.** A scene written as TOML, with the extension `.scene`: its entities under IDs of the
file, their parents and components, the *prefabs* that it places with their *overrides*, and the
assets that it uses, by short names, and for a level of several files its *parts*; the rustdoc of
`slime_world::SceneLibrary` lays out its keys.
Written by hand, or from a world, its placements kept as placements
(`slime_world::World::write_scene`). The cooker checks its layout and cooks it into its *binary
encoding*; a *scene library* reads it and resolves it
([ADR-0089](adr/0089-scenes-and-prefabs.md), [ADR-0362](adr/0362-levels-of-several-files.md),
[ADR-0092](adr/0092-a-world-written-back-as-a-scene.md),
[ADR-0095](adr/0095-cooked-scene-files.md)).

**Scene library.** The scenes that a game has, by their asset IDs (`slime_world::SceneLibrary`):
glTF scenes and *scene files*, read from cooked data when first resolved, or given one by one; each
resolved once into a *resolved scene*, the prefabs that it places with it, then shared, and read
again when new cooked data changes it ([ADR-0091](adr/0091-scene-documents-and-placements.md),
[ADR-0095](adr/0095-cooked-scene-files.md)).

**Screen reader's tree.** What one window gives screen readers, translated from the part of an
interface that its *target* draws: AccessKit's tree, whole when a screen reader asks for it, then
what changed after each frame, below the window's node, which the host makes; a screen reader's
requests go back through it to the interface (`uwui_accesskit::ScreenReaderTree`,
[ADR-0262](adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md)). AccessKit's
*adapter* serves it to the system: AT-SPI on Linux, UI Automation on Windows.

**Seat (interface).** One person before a screen, as their host's devices make them: a focus, a pointer, modal
windows and a text under way of their own. Decided, not built yet ([ADR-0404](adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md)).

**Secret (uwui).** A text that nobody but the person may see, a password or a key: a type that prints a mask, shares its
one text when cloned and wipes it from memory. Decided, not built yet ([ADR-0403](adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md)).

**Series (of compositors).** The five compositors without a screen in which the editor and *Hunna
Wood* are checked, Yuna, and the reference of each family: sway, KWin, Mutter, and X11 through
Xvfb ([ADR-0195](adr/0195-a-series-of-headless-compositors.md),
[ADR-0337](adr/0337-yuna-in-westons-place.md)). What each gives and what the
engine does there is in [`compositors.md`](compositors.md).

**Session's marker.** A file that uwui's desktop host writes as a program starts, holds by a
file's lock while it runs, and removes at a clean end: found at the next start with no run holding
it, it tells that the run ended otherwise, a panic, an abort, a power cut, and counts a crash
beside the hours of use
([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
[ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)).

**Set aside.** Kept but not applied, and reported: an *override*, a reference or a part of a *save*
whose target the *prefab* or the world no longer has (`slime_world::SetAside`,
[ADR-0089](adr/0089-scenes-and-prefabs.md)). In *Hunna Wood*, a save that is not resumed is set
aside too: renamed beside the save's file, so that the next save does not write over it
([ADR-0088](adr/0088-saving-and-resuming-a-run.md)).

**Settle (world).** Make what a *world* holds the *base* of its *saves*
(`slime_world::World::settle`): a game settles its world once it made the start of a run, and again
once it prepared a scene that it spawned while the run goes on, so that what it adds to the scene as
it spawns it is not saved ([ADR-0125](adr/0125-saves-per-scene.md)).

**Shadow acne.** Speckles of shadow that a surface casts on itself where its depth and the one
stored in the *shadow map* differ only by rounding or by the map's texels; a *depth bias* and a
*normal offset* remove them.

**Shadow atlas.** One *depth target* split into square tiles, each a *shadow map*: of one spot light
([ADR-0058](adr/0058-shadows-for-every-spot-light-in-one-atlas.md)), or of one *cascade* of the
directional light ([ADR-0064](adr/0064-cascaded-shadow-maps.md)), each in an atlas of its own.

**Shadow map.** A *depth target* drawn from a light's point of view by a *depth-only pass*: a
point is in shadow where something nearer to the light is stored at its place in the map. The
renderer draws, for each *view*, one for each *cascade* of the first directional light that casts
shadows, through an orthographic projection that covers the cascade's slice of what that view's
camera sees, its
texels on a grid fixed in the world ([ADR-0038](adr/0038-shadow-mapping.md),
[ADR-0050](adr/0050-a-shadow-region-that-follows-the-camera.md)), and, once per frame, one for each
spot light that casts shadows, in perspective.

**Shape (of a frame).** What decides a *view*'s passes and targets: the size of its targets, its
anti-aliasing, whether the sun's and the spot lights' shadow passes, the sky and the bloom run,
whether its rectangle covers its whole output, and whether anything is drawn after the sky or over
the image. The *render graph* is built again, and its GPU times start over, when it changes
([ADR-0041](adr/0041-render-graph.md)).

**Shaping.** Turning a run of text into the *glyphs* that draw it and their positions: the forms
that a script's letters take beside each other, ligatures, marks placed on their letters. parley
shapes the engine's text ([ADR-0136](adr/0136-the-interfaces-text.md)).

**Sheet of shortcuts.** A layer that the interface opens over a window, which lists the chords of
the tables of shortcuts by scope, each with the label of what it runs (`Ui::open_shortcut_sheet`,
[ADR-0151](adr/0151-rich-widgets.md)).

**Shortcut.** A chord, modifiers and a key named by its meaning, `Primary+Z`, that names a *declared
action* in a scope, `global` or the class of an element around the *focus*, read from a table of shortcuts,
a document of KDL in a `.keys.kdl` file, cooked as its text (`uwui::shortcuts::Shortcuts`,
[ADR-0142](adr/0142-input-and-focus.md),
[ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). A menu shows it as
its platform writes it, `Ctrl+Shift+Z` on Linux and Windows, `⇧⌘Z` on macOS (`Ui::command_chord`). A chord may name a button of the mouse in place of a
key, `Shift+MiddleButton`: it runs no command of its own, and the program reads what it names, as
the editor reads what each button does over its viewport (`Ui::button_command`,
[ADR-0160](adr/0160-two-viewports-and-blenders-way.md)).

**Signal.** In uwui, a value whose readers are tracked: a closure that reads it, given where an
element takes a value, runs again when it changes, and changes that part of its element alone
([ADR-0205](adr/0205-signals-change-uwuis-interface.md)).

**Signature (editor).** Who made a *step*, undid it or did it again, the person or an agent, and
when (`slime_editor::Signature`): the history and the *journal* keep it, and an author that is not
known is said so, never taken for the person
([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)).

**Simulated time.** Frame deltas supplied as a constant duration instead of being measured, so
that a run gives the same results on every machine. Headless runs use it.

**Simulation.** The part of a game that holds its rules (`slime_sim::Simulation`): it changes the
world on *game time*, from *input* given as data, without a GPU or a window, and asks its *host* to
stop rather than ending the process ([ADR-0107](adr/0107-the-execution-model.md)).

**Skeleton (crate).** At Stage 0, a crate that existed with its documentation and inherited the
workspace policies, but held no code yet; no crate is one today.

**Sky pass.** The render pass that draws the *environment* and the *sun's disc* where no surface
was drawn, after the scene pass.

**Sky.** The procedural daytime sky from which the renderer computes an *environment*
(`slime_render::Sky`): a gradient from the zenith to the horizon, a haze into the ground below,
and an optional sun, whose glow, the light the sky scatters around it, it holds. The sun's disc is
drawn by the *sky pass*, not held.

**Slot (parts and layouts).** A place in an *interface component*'s *parts* where the
application's content goes, a button's label or a switch's icon, which the parts put where they like
([ADR-0222](adr/0222-what-a-theme-is.md)); and a named place in a *layout (screen)* that the view's
code fills with a view
([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). Decided, not
built yet. Not a *slot (element)*.

**Slot (element).** An *element* whose children its own builder gives, by its own *revision*, kept as
they are when its parent is built again (`Children::add_slot`): a panel
([ADR-0140](adr/0140-the-tree-of-elements.md)).

**Solid frame (interface).** A *window's frame* without margins, shadow or rounded corners, resized
by a band of four logical pixels of the window's own: under the user's less transparency, on the
lowest tier, and where the platform cannot show what lies behind the window
(`uwui::host::WindowFrame::solid`, [ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).

**Snapping (editor).** The editor's *handles* moving what they drag by steps: the *pivot* onto the
world's grid of a quarter of a metre in the world's axes, by quarters of a metre in the selection's,
turns by fifteen degrees, scales by tenths, while *Edit* > *Snap* is ticked; the user's, never the level's, and never undone
([ADR-0161](adr/0161-the-open-step-and-the-handles.md)).

**Source asset.** A file that people make or download and that an *importer* cooks: a glTF scene, a
PNG or JPEG image, a document of the interface, a *scene file*, or a file of a kind that a game adds.
Its *metadata file* is committed beside it; the file itself
is committed too, or fetched from the *mirror* ([ADR-0069](adr/0069-the-asset-pipeline.md),
[ADR-0070](adr/0070-the-sample-games-source-assets.md)).

**Spiral of death.** A fixed-step loop that falls further behind at each frame because running
the overdue steps takes longer than the time they cover. `FixedStep` avoids it by limiting the
steps per frame and dropping the rest.

**Split sum.** Karis's approximation of what a surface reflects of its *environment*: a
*prefiltered level* read along the reflection, times a Fresnel term from the *BRDF table*.

**Splitter.** A border between two children of a box of an interface, one element, which the
pointer drags and the arrows move, and agents and screen readers read as a splitter: the program
reads the share of the two that the user gives the first, and lays them out by it
(`Element::splitter`, [ADR-0172](adr/0172-regions-of-tabs.md)).

**sRGB encoding.** The transfer function of the sRGB standard (IEC 61966-2-1), which spends more
of a byte's 256 values on dark colors than on bright ones, as the eye distinguishes them: the
values of displays, image files, color pickers and web colors. A *linear color* of 0.216 is
encoded as 128 out of 255. The GPU decodes the texels of sRGB textures and encodes what it writes
into sRGB targets; `LinearColor::from_srgb8` decodes bytes on the CPU. Seen through a view of
its format without the encoding (`TextureFormat::without_srgb`), an sRGB target stores what is
written as it is, so that the *canvas* mixes encoded values.

**Stable name.** The name a reflected type is known by in a *type registry*, in files and in saves:
bare for the engine's types (`Transform`), `<crate>::<Type>` for a game's (`hunnawood::Collider`),
never a module path, so that moving a type breaks nothing; a former name stays as an alias
([ADR-0080](adr/0080-reflection-and-serialization.md)).

**Stack of tabs.** A region of a dock (*docking*): panels one over another, a bar of tabs above
them, one for each panel, the chosen panel shown below it ([ADR-0172](adr/0172-regions-of-tabs.md)).

**Stage.** A step of [`docs/ROADMAP.md`](ROADMAP.md), ordered by dependency, with a goal and an exit
criterion. Stages are numbered from 0; a stage may be split (Stage 3a and 3b), and a stage added
later takes a letter (Stage 3c), so that the numbers cited elsewhere stay right.

**Staging buffer.** A buffer in memory that the CPU writes and the GPU reads, from which a copy
brings bytes into a texture or a buffer that the GPU alone reads fast. The *uploader* keeps them
from one upload to the next.

**Start, warm and cold.** A program's start, from its process's launch to its *first useful frame*,
its exit apart.
*Warm*: after runs that filled the system's caches with its files and libraries. *Cold*: after the
system dropped them, as after a reboot ([ADR-0189](adr/0189-first-measures-of-time.md)).

**Start world.** The *world* as a game makes it at the start of a run, from the scenes it spawns and
as it prepares them, then *settles*: the *base* of its *saves*, and the world that a save is loaded
into (`slime_world::World::load`, [ADR-0125](adr/0125-saves-per-scene.md)).

**Step (editor).** What the editor undoes and redoes as one: a label and the *commands* made
together, applied in their order, the whole step made or none of it, with what was selected before
and after it (`slime_editor::Editor`, [ADR-0134](adr/0134-the-editors-core.md)).

**Storage buffer.** A buffer that shaders read as an array they index, `var<storage, read>` in WGSL
(`slime_gfx::StorageBuffer`): the renderer's instances find their values in one by their number
([ADR-0117](adr/0117-frustum-culling-and-instancing.md)). See *uniform buffer*, which holds the
values that a whole draw reads.

**Store (canvas).** Where the *canvas*'s renderer keeps a frame's items, then the transforms that
they name, for its shader to read by their index: a *storage buffer*; or, for the engine's bridge
alone, where the device does not let both stages of a pipeline read one, a texture of `Rgba32Uint`,
a word of four 32-bit values a texel, as on WebGL2 and OpenGL ES
([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)).

**Stretch.** How much an entity's own meshes and shapes are scaled along its own axes, which its
children do not inherit: a wall longer than it is tall. Children inherit a uniform scale only, so
that none is ever sheared (`slime_world::Transform`,
[ADR-0083](adr/0083-transforms-and-the-hierarchy.md)).

**Strict and lenient reading.** How a *document* is read: strictly for a source, which people write,
where a field that its type does not have is an error; leniently for a save, which an earlier
version of a program may have written, where such a field is left out with a warning
([ADR-0080](adr/0080-reflection-and-serialization.md)).

**Structure counter.** The latest *tick* at which a world's entities were spawned or destroyed, or
changed parent (`World::structure`), so that a list of the entities is made again only then
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md)); a rename moves the tick of the names
instead (`World::names`), after which a list reads again the names that changed
([ADR-0167](adr/0167-the-hierarchy.md)).

**Style sheet.** A document of rules that style an interface's *elements*: each selects elements by
kind, *classes*, *key*, states and ancestor, and sets a part of their style, its fields given or
named by a *theme*; the rules apply in the order of the file, under an element's *own style* in
the *mask order* (`uwui::theme::StyleSheet`, [ADR-0141](adr/0141-style-sheets-and-themes.md),
[ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)). A document of KDL, cooked as its text
from a `.style.kdl` file.

**Sub-asset.** An *asset* inside a source file, such as a mesh, a material or a scene of a glTF
file, whose ID is derived from the file's ID, its kind and its name
([ADR-0069](adr/0069-the-asset-pipeline.md)).

**Subscription (core for agents).** A tool's request to be sent an *event (core for agents)*,
`subscribe`, until it asks `unsubscribe`. It starts, *armed*, as the program's carrier takes its
answer to write it, so that its first value follows the answer; it ends, *disarmed*, as the
carrier takes the answer to `unsubscribe`, after which none of it comes. Its *cell*, in the
carrier, holds the value not yet written and the last written ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).

**Submission.** Recorded GPU work handed to the GPU at once (`slime_gfx::Gpu::submit`, or the single
pass of `Gpu::render`): one call into the driver, and a unit of synchronization on the GPU. Each
costs CPU time, so the renderer records its passes sixteen to a submission, a whole frame of the
samples in one ([ADR-0158](adr/0158-the-viewport.md)).

**Subpixel position.** One of the positions between two pixels at which a *glyph*'s origin is
rasterized, across the line, so that glyphs are spaced as their advances say rather than rounded
to whole pixels ([ADR-0136](adr/0136-the-interfaces-text.md)).

**Sun's disc.** The disc of the sun's apparent size, 0.533°, that the *sky pass* draws, whose
radiance gives a surface facing it the sun's illuminance; it lights nothing, the scene's
directional light carrying the sun's light.

**Surface (interface).** An element of an interface that shows an image that the program draws, an
editor's *viewport*, and gives the program the pointer over it (`uwui::tree::Kind::Surface`,
[ADR-0158](adr/0158-the-viewport.md)). Not the GPU's *surface*.

**Surface.** The link between the GPU and a window: the images the window shows. Each frame, the
engine *acquires* one, the application draws into it, and the engine *presents* it
(`slime_gfx::Surface`). The graphics API can report it *lost*: it is then created again, and given
up, which stops the run, when that fails or when it is lost again each time
([ADR-0025](adr/0025-giving-up-a-lost-surface.md)).

**Surface (matter).** What a triangle of a shape is made of, wet stone or thick glass: a name whose row
in one table of the game says its friction, the sound of a step on it, what it muffles. Decided, not
built yet ([ADR-0371](adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md)).

**System (simulation).** A function of a game or of the engine that a step runs, in the order in which the
game writes them, and that says by its signature what it reads and writes of the world. Decided, not built
yet ([ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md)).

**Tangent.** A direction in a surface, along which the texture's u coordinate grows. With the
normal and the *handedness* w (±1, −1 where the texture is mirrored on the surface), it gives the
bitangent, cross(normal, tangent) × w, and with it the *tangent space* in which *normal textures*
are stored (`MeshData::tangents`, glTF's convention).

**Target (uwui).** Where a root of *uwui* draws: a window, a region of the *host*'s image, or a
texture. Every event and output of the host's API names its target
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)), and each
target keeps its own input: its pointer, its focus, its modal roots, its layers. The *active
target* is the one of the last key or button, or of the window's focus, which serves what names no element
(`Ui::active_target`,
[ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)).
Each target draws its own frames, at its own time, and asks for one when it changes
([ADR-0258](adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md)).
Its host gives its size, its image's pixels and its scale, which every root on it fills
(`Ui::set_target_size`,
[ADR-0268](adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md)).
A host removes a target as its window closes, its roots with it, its number refused from then on
(`Ui::remove_target`,
[ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).

**Task pool.** Threads that run small pieces of work, *tasks*, as they come, each on the first
thread free. The engine has one, `slime-tasks`, the machine's logical cores but one, whose tasks
have one of two priorities: a *frame* task, work that the frame being made waits for, such as the
sky's environment, which a free thread takes first; a *background* task, work that no frame waits
for, such as a load or the cooker's encoding, which never holds every thread
([ADR-0107](adr/0107-the-execution-model.md),
[ADR-0118](adr/0118-the-task-pool-and-the-copies-to-the-gpu.md)).

**Termination signal.** A request from outside the process to stop it: SIGINT (Ctrl+C in a
terminal), SIGTERM (a service manager or `kill`) or SIGHUP (the terminal closing). The first one
stops a run cleanly; a second one, half a second or more later, ends the process at once
([ADR-0012](adr/0012-clean-shutdown-on-termination-signals.md)).

**Test game.** A small game in `games/`, one per *leading profile*, which grows only by what the
stage in progress needs, and which every stage ends with grown and run: `games/open-world`, a
realistic slice of an open world, from *Hunna Wood*'s zone and assets without its identity;
`games/stylised`, stylised action; `games/metroidvania`, a game in 2D, which gives a free demo, then
the first game sold, its content in a private repository. A competitive shooter, `games/arena`,
joins them with the network. Their code is under MIT-0. None exists yet: `games/open-world` takes
*Hunna Wood*'s place at Stage 6e's first milestone ([ADR-0346](adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md)).

**Test kit (themes).** What renders each theme's *interface components* in each state, density
and direction, and checks their contracts: the *parts* that each needs, the *tokens (theme)* given,
literal colours flagged ([ADR-0222](adr/0222-what-a-theme-is.md),
[ADR-0223](adr/0223-styles-written-in-code-through-tokens.md)). Decided, built in uwui's first
stage.

**Test of signature.** A check that the engine imposes no look: judges shown the engine's looks
among other engines' games guess which share an engine, and must recognise the engine's no more
often than chance. It closes each stage that touches rendering; applications on uwui take one too
([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)).

**Test world.** A world made to measure density, apart from any game: a large world mixing a city's
district and a forest, each at the density of the best rival measured, made mostly with the tools of
procedural generation and crossed fast without a hitch on every tier; and a sparse world at the
scale of a planet, to show that no limit of area holds. They come at Stage 10a
([ADR-0217](adr/0217-worlds-by-density-generated-and-destroyed.md)).

**Tester agents.** Agents that play the *test games* end to end through the MCP server at the end
of each stage, and report what blocks, crashes or misses a budget
([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)). Not built yet: games get input
actions that they can drive at Stage 7
([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).

**Texture role.** What a cooked texture is used for: colors, data or normals, which sets how the
cooker averages its levels and compresses it ([ADR-0071](adr/0071-cooked-textures.md)).

**Theme (interface).** A document of KDL of named values, each in the group of its kind,
`color`, `length`, `duration`, `number` or `text`, that the rules of a *style sheet* give as
`"$name"`: another theme restyles an interface, its rules unchanged, as a dark theme and a light
one share one style sheet (`uwui::theme::Theme`, [ADR-0141](adr/0141-style-sheets-and-themes.md),
[ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). Cooked from a
`.theme.kdl` file, as its text. A theme is to hold
rules and each component's *parts* too ([ADR-0222](adr/0222-what-a-theme-is.md)), the parts built in
Rust ([ADR-0357](adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md));
decided, not built yet.

**Threat model.** What the files that the engine reads from outside its program may hold, damaged,
edited or made by a buggy tool, and what the engine promises about them: no panic, hang, exhausted
memory or lost progress ([ADR-0096](adr/0096-the-files-the-engine-reads.md)).

**Tick (world).** A number that grows by one at each operation that may change a world
(`slime_world::Tick`). Each value of a component holds the tick at which it was added and the one
at which it last changed, and a reader asks what changed since the tick at which it last read
([ADR-0108](adr/0108-what-the-world-knows-of-its-changes.md),
[ADR-0119](adr/0119-the-worlds-ticks-blocks-and-log.md)).

**Tile (editor).** A region of the editor's dock (*docking*) as its look draws it, a *stack of tabs* on
a rounded panel, which closes and opens whole ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)). Decided, not built: today a panel
closes alone.

**Timestamp query.** A GPU feature that writes the GPU's clock at a point of its command stream;
two of them, around a render pass, give its *GPU time* (`slime_gfx::GpuTimer`). Optional: the
device asks for it only when the adapter offers it (`Gpu::can_time`,
[ADR-0031](adr/0031-dev-overlay-with-egui.md)).

**Token (development channel).** The secret, 128 random bits, that whoever starts a game gives it in
its environment, never on its command line, and which lets a connection to its *development
channel* in without asking the person, at the widest *level (agents)* (`slime_channel::Token`,
[ADR-0122](adr/0122-the-development-channel.md)). *Passes (agents)* are drawn from it.

**Token (theme).** A name of a theme's value in uwui's code, of one of four kinds, a colour, a
length, a duration or a number, `Token<Color>`, with a fallback, which an element's own style gives
in place of a literal; each crate lists its tokens, a program declares the lists to its interface,
which reads each token once, in its kind, when it takes its themes (`uwui::theme::Token`,
[ADR-0223](adr/0223-styles-written-in-code-through-tokens.md),
[ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)).

**Tone mapping.** Mapping the *HDR* colors of a scene to the range a display shows, 0 to 1, with a
curve that compresses highlights instead of clipping them. The renderer's tone-mapping pass draws a
*fullscreen triangle* that applies to the exposed light Khronos PBR Neutral, the default of the
Khronos glTF Sample Viewer, which keeps hues and lowers dark and mid tones by up to 0.04, an offset
meant to balance the reflection of their surroundings that surfaces get from image-based lighting
([ADR-0034](adr/0034-hdr-rendering-and-tone-mapping.md)).

**Tooling (engine's).** Code that serves development, not what a game is made of: the dev
*overlay*, which a game keeps in its development builds and leaves out of its build for shipping,
as *Hunna Wood* does ([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)).

**Tooltip.** A short text, under a title where it has one, that shows below an element once the
pointer has rested on it, or once the keys gave it the focus, in a *layer* that the pointer passes through; screen
readers read it as the element's description (`Element::tooltip`,
[ADR-0150](adr/0150-layers.md)).

**Track (plan).** Milestones that follow one another in one part of the code, beside other tracks,
each in its own sessions: uwui's core, Windows, macOS, the runtime ([`PLAN.md`](PLAN.md)).

**Transform in the world (global transform).** Where an entity is in the world: its `Transform`
composed with its ancestors', a translation in `f64`, a rotation and a uniform scale, without its
*stretch* (`slime_world::GlobalTransform`, [ADR-0083](adr/0083-transforms-and-the-hierarchy.md)).

**Transient field.** A field of a reflected type that saves leave out, `#[reflect(transient)]`:
what a game computes again, such as a value that changes at every frame. It has a default, its
own, its struct's or its type's, which a save that leaves it out gives it
([ADR-0087](adr/0087-the-worlds-documents.md)).

**Transient target.** A target of the *render graph* that it creates for a *view*, at the size of
the view's targets divided by a power of two, and whose content lives for one frame: the renderer's
high-dynamic-range and depth targets and the bloom's levels. It is kept from frame to frame, and
reused by the graph of the next *shape* that declares it at the same size
([ADR-0041](adr/0041-render-graph.md)).

**Transition (interface).** A change of an element's style shown over a time rather than at once:
its colors and its opacity going from what they showed to what the new style gives, a section
growing or shrinking to its height, as the style's `transition` says (`uwui::style::Transition`,
[ADR-0149](adr/0149-the-looks-foundations.md)).

**Type registry.** The reflected types that a program describes, by *stable name* and alias, with
what reads and sets their *values* (`slime_reflect::Registry`). Each *world* keeps one, which holds
the types of its components ([ADR-0085](adr/0085-reflection.md)).

**Typed property.** A custom property of a glTF node named `slime:` followed by a registered type's
*stable name*, whose value is a text that holds a component's value as a scene file writes it, the
TOML that `slime-serialize` reads, such as `{ height = 2.6 }`, or a boolean or a number: set in
Blender, it gives the node that component when a world resolves the scene, at the version of its
type that the node's `slime:$versions` gives, 1 if it gives none. Other custom properties stay
untyped `extras` ([ADR-0095](adr/0095-cooked-scene-files.md)).

**Uniform buffer.** A buffer of values that a whole draw reads, such as a camera's matrices,
declared `var<uniform>` in WGSL and read through a *bind group* (`slime_gfx::UniformBuffer`).

**Unlit material.** A *material* of the second *kind*, which shows its color, times its texture, as
it is, whatever lights the scene and whatever its exposure, and casts no shadows: an editor's icons
and handles, a stylized game's surfaces (`Renderer::create_unlit_material`,
[ADR-0129](adr/0129-drawing-for-the-editor.md)).

**Unload (scene).** Destroy the entities of a scene spawned under a key and forget it, keeping what
the run changed of it, but what *resets*, until the game spawns the same scene under the key again
and *settles* it (`slime_world::World::unload_scene`); spawning another scene under the key unloads
the one before ([ADR-0125](adr/0125-saves-per-scene.md)).

**Unsaved (entity).** An entity that holds the `Unsaved` component, or whose ancestor does: saves
leave it out, with its descendants, as they do what a game makes again at each run, such as an
effect ([ADR-0087](adr/0087-the-worlds-documents.md)). A level written back as a scene file writes
the component, and leaves out only what the run created that holds it, or is under what does
([ADR-0101](adr/0101-saves-and-identities-that-never-mislead.md)).

**Upgrade.** The function that brings a value of a reflected type from one version of the type to
the next, on the value as a *document* holds it, before the type reads it; a type past version 1
names one, `#[reflect(upgrade = ...)]`, and a reader applies them in turn
([ADR-0086](adr/0086-serialization.md)). The *layout* of saves has upgrades too, each from a layout
to the next, on the save's fields as its text holds them, before the save is read
(`Document::upgrade`, [ADR-0288](adr/0288-saves-migrated-from-their-layout-5-on.md)).

**Uploader.** The one owner of the copies to the GPU of what loads bring
(`slime_gfx::Uploader`): the threads that load write textures and vertices into *staging buffers*,
and the uploader's thread submits their copies after each frame, at most a budget of bytes per
frame while frames are drawn, so that a frame does not wait for all of a load's copies ([ADR-0107](adr/0107-the-execution-model.md),
[ADR-0118](adr/0118-the-task-pool-and-the-copies-to-the-gpu.md)).

**User's layer (style).** What the user chose over every look, applied after an element's own
style and states: the size of text, which scales every text but icons, and a list's rows
([ADR-0223](adr/0223-styles-written-in-code-through-tokens.md),
[ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)). The
density and high contrast reach styles by the themes' names only: what code writes as a number
stays. A program gives it as `uwui::preferences::Preferences`, with less motion.

**uwui.** The owner's UI framework, the base of the engine's interfaces and of *applications*: a
retained tree of elements, its layout, text, input and widgets, embedded in a *host (uwui)*
that calls it ([ADR-0132](adr/0132-the-engines-ui-framework.md),
[ADR-0181](adr/0181-uwuis-scope.md)). Its crates, all named `uwui` or `uwui-…`
([ADR-0179](adr/0179-the-framework-named-uwui.md)), move to a repository of their own at Stage 6d:
[ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md) lists them.

**Value (reflection).** A reflected value as plain data, without its Rust type: booleans, integers,
floats of either width, text, structs, enums, options, lists, references to assets and entities
(`slime_reflect::Value`). What passes between reflection, files, saves and editors.

**View (render).** A camera's image drawn into a render target, or into a rectangle of one, which
the game holds from frame to frame (`slime_render::View`): its targets at the size it draws, its
buffers, its part of the render graph and its statistics. A frame draws one or more, each with its
own camera; what they share, the pipelines, the meshes, the spot lights' shadows and the sun's
cascades' atlas, the renderer makes once ([ADR-0111](adr/0111-the-frame-contract.md),
[ADR-0126](adr/0126-views-apart-from-the-renderer.md)). Each draws as its *view settings* say, and
makes its targets at a new size once that size has held still for a moment, its image stretched
until then ([ADR-0127](adr/0127-the-settings-of-a-view.md)).

**View settings.** How a *view* draws, which it keeps from frame to frame
(`slime_render::ViewSettings`): its *render scale*, its *anti-aliasing*, a *mode of debugging*, and
whether it draws the shadows, the sky and the bloom. Described by reflection, through which the dev
overlay and a tool driving a game read and change them
([ADR-0127](adr/0127-the-settings-of-a-view.md)).

**Viewport (editor).** The part of the editor's window that shows a *view* of the level being
edited, drawn into a target of its own, which the interface's *canvas* shows through a *surface
(interface)*, and drawn again only when what it shows changes; the user flies through it and picks
in it. The window shows one or two, each in a *pane (editor)*
([ADR-0155](adr/0155-the-editors-design.md), [ADR-0158](adr/0158-the-viewport.md),
[ADR-0160](adr/0160-two-viewports-and-blenders-way.md)).

**Visual target.** A reference image that a game sets for its look, on its target *hardware tier*
at its frame rate: the gap between the game's image and its targets is the measured problem by
which a rendering technique enters the engine ([ADR-0098](adr/0098-the-games-the-engine-aims-at.md)).

**Wait on elements.** A condition on a target's elements, a role, a text that the name holds,
states that hold or not, present or absent, that uwui keeps across frames until it holds: checked
after each of the target's frames on the elements that changed alone, each wait keeping the
elements that it matched, so that one removed ends a wait for its absence (`uwui::agents::Waits`,
[ADR-0312](adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md)).
Its *seen* elements are those that an answer before gave, which `interface/wait`'s `after` names:
a presence waits for another one, and an absence for none to match once one did, so that each
change is seen once ([ADR-0314](adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)).

**Waiting text (interface).** A text that the program gives a field in which a person types: kept apart until they
commit theirs, which drops it, or give up, which shows it. Decided, not built yet ([ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)).

**Wake (interface's host).** The host leaving its wait, for a task's timer or a task woken, without
a frame: it runs the interface's tasks and the bindings that they change, and styles, lays out and draws nothing, so
that a hidden window's timers end ([ADR-0227](adr/0227-the-time-that-motion-reads.md)). It
comes with uwui's executor: until then, each wake of the host's waker asks for a frame
([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)).

**WARP.** Microsoft's software driver for Direct3D 12, part of Windows. wgpu uses it on Windows
machines without a GPU, such as the CI runners.

**Widget.** An element of the interface that a person uses, a check box, a slider, a section that
folds, a bar of tabs, two panels and their handle, a list to choose from, a button that toggles, a
color well: an element kind of `uwui` that keeps its state in the tree, which the program's
value replaces only when it changes, with its own input, meaning and actions
([ADR-0148](adr/0148-widgets.md), [ADR-0150](adr/0150-layers.md),
[ADR-0151](adr/0151-rich-widgets.md), [ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)).

**Window's frame (interface).** The bar, its title and buttons, and the edges that resize a window,
which uwui draws where the platform draws none, as a root of its own below the program's, which no
modal root stops (`uwui::tree::Ui::set_window_frame`, [ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)).
It decides the window's shape: its *margins*, the whole logical pixels around the window within
the target's image that hold its shadow and the edges that resize it, and its rounded corners; a
*solid frame* has neither (`uwui::tree::Ui::window_shape`, [ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).
Where the platform keeps a frame of its own around uwui's bar, Windows', the bar alone is uwui's
(`uwui::host::WindowFrame::platform_frame`, [ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)).

**Window's rect (interface).** The part of a target that the window covers: the whole target, less
the *margins* of its *window's frame*. Every root but the frame's lies within it, and everything but
the frame's shadow is drawn within it and its rounded corners ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)).

**World panel.** The panel of the dev *overlay* that lists a *world*'s *entities* by name and
edits the *components* of the one selected through *reflection*, returning each change as a
*command*, which a *presentation* sends to its *host* (`slime_devui::WorldPanel`,
[ADR-0081](adr/0081-stage-5a-the-world.md),
[ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)); tooling, as the rest of the
overlay.

**World.** The *entities* of a game, their *components* and their hierarchy, kept by the engine
(`slime_world::World`); `slime-world-render` draws what it holds, and it saves what changed.
A game, a test or an editor holds as many worlds as it needs
([ADR-0079](adr/0079-the-engines-own-world.md)).
