# Engine Roadmap

Direction: what the engine is for, the stages still to come, in order, and what ends each. It is an overview, not a commitment: stages will be merged,
reduced, reordered or dropped, on the owner's decision.

- What is done now, and next: [`PLAN.md`](PLAN.md). What the engine is weighed against: [`quality-bar.md`](quality-bar.md). The rules in force:
  [`rules/`](rules/README.md). The parts of the engine: [`ARCHITECTURE.md`](ARCHITECTURE.md).
- The finished stages, 0 to 6b, are in [`CHANGELOG.md`](../CHANGELOG.md) and in Git.
- Numbers such as ADR-0215 name the [records of past decisions](adr/README.md), which say why.

## Vision

A general-purpose, modular creation platform whose runtime is written in Rust, for 3D games first; its source public, under a licence of its own with a royalty above a threshold (ADR-0214).

Long-term targets, in order of reach:

1. Linear narrative games
2. Open-world games
3. Large online worlds

The project is a complete platform (runtime, asset pipeline, editor, SDK), not a renderer with extras. A native, full-featured editor is a first-class component.

Whom it is for (ADR-0207; broadened on 2026-12-30, [aims](rules/engine/aims.md)): a public engine, adopted widely in the end, judged as a whole against Unreal, Unity and Godot, and better as a whole, never on one feature alone. It is made first for a solo creator or a small team, helped by AI agents, making games of the class that large studios make; the tools of large teams come later. Until it opens, the owner's games direct it, and an outside need enters only if it is general. It is announced, and opens to contributions of code, at 0.14. It is free until a game has earned 1 M$, then takes 3 % of the revenue above, 2 % for a game on the engine's services (ADR-0214); money comes too from around it, the private layers for consoles, closed online services, a store of plugins and assets after 0.14, support and partners for studios, a hosted assistant, and the owner's games; the engine stays complete without them. Uses other than games are welcome, not aimed at. The engine and its editor send nothing over the network of their own accord.

3D comes first. 2D and stylized games are made with the same renderer, through pieces that the stages add where they are needed: an orthographic camera, sprites, transparency, unlit and custom materials, crisp sampling for pixel art. There is no separate 2D renderer (ADR-0052).

The games the engine is weighed against, as profiles (ADR-0098). The games played alone come first; the online games come after them.

- A realistic role-playing game, in the first or the third person, changed while playing (ADR-0346), in one open world without loading screens, centred on a story whose choices have consequences, with demanding combat and a horse to ride. *Hunna Wood*, the owner's game of this profile, was the sample; it leaves this repository and resumes, as a client from outside, once the engine is ready (ADR-0219).
- A space opera across several hand-made planets, played on foot in first or third person and at the controls of cars, motorbikes and spaceships, with loadings the player does not notice, a ship to walk in while it flies, and choices that destroy places.
- A linear, turn-based narrative role-playing game in anime-style 3D, toon-shaded everywhere, with menus of a strong identity.
- A hand-drawn 2D metroidvania: a large map of connected rooms and precise controls.
- A painted action role-playing game with a party, whose combat slows time while orders are given.
- A first-person photorealistic horror game in one small place that changes at each pass.
- A massively multiplayer online role-playing game told in expansions, with about 500 players in one place and few instances.
- A competitive first-person shooter on dedicated servers, at high frame rates on modest computers.
- Online co-op games hosted by a player, with physics-driven characters, vehicles and proximity voice chat.
- A fighting game, its frames replayed when an opponent's input arrives late (ADR-0207).
- A strategy game of thousands of units, one simulation run the same on every machine (ADR-0207).
- A game of survival and building, its world changed in bulk by players together, and kept (ADR-0207).
- A racing game: vehicles at high speed and fast streaming (ADR-0207).
- A stylised action role-playing game, drawn as anime, whose characters act; its party is changed during fights (ADR-0346).
- A simulation of driving, on circuits and rally stages: tyres computed finely, a wheel with force feedback, a cockpit (ADR-0346).
- Games of management and of turn-based strategy: up to a million simulated things, dense interfaces, turns undone (ADR-0346).
- A precise platformer, in 2D or 3D, whose "down" changes with the place (ADR-0346).
- A narrative whose choices branch, every branch reachable (ADR-0346).
- A game of stealth, or one whose systems all react to each other, where enemies see by the light (ADR-0346).
- A game of life and making: players create characters, build, decorate and share (ADR-0346).

Three profiles lead the stages: the realistic open world, stylised action and the 2D game. Each stage is planned and checked against them; for the others, each design is checked not to block them, read against the *minute of play* written for each in `docs/minutes-of-play.md` (ADR-0346). Each leading profile has a small *test game*, a game made only to drive and check the engine, grown only by what the stage in progress needs: `games/open-world`, a realistic slice played in the first and the third person, changed at any moment, with a car simulated finely; `games/stylised`; `games/metroidvania`, a game in 2D. The competitive shooter's, `games/arena`, comes with Stage 10b. The 2D game has a free public demo right after Stage 7, at Stage 7b, and is the first game sold on the engine, around Stage 9b, which proves the chain from the store to updates: its code public, its content private (ADR-0346).

A system lives at one of three levels: the engine; an *official module*, an optional crate born in a game and extracted when a second needs it; or the game (ADR-0348).

Open worlds are aimed at by their density, not their area: no limit of area, each game choosing its size; the engine is measured on *test worlds*, a dense city's district, a dense forest, a large world mixing both and a sparse one at the scale of a planet ([quality bar](quality-bar.md), ADR-0217).

Each style aims at the best rendering possible: realistic, anime, painted or hand-drawn. Each game sets *visual targets*, reference images on its target hardware at its frame rate, which principle 9 measures against. The engine as a whole is measured against its *rivals*, the market's best games and engines, named in the [quality bar](quality-bar.md) as benches, and leads each of them by a margin (ADR-0215). The engine runs on *hardware tiers*, from handheld PCs and modest computers at high frame rates to high-end ones: handheld, modest and high, each with a reference machine and budgets, and an enthusiast tier whose top rung is path tracing in real time (ADR-0114, ADR-0216); a game picks its minimum tier among them; a minimal tier below the handheld one holds 2D and light games (ADR-0208, ADR-0216). The owner's games aim at no mobile platform; mobile and web games for the engine's other users are in the horizon (ADR-0209).

## Principles

1. **Dependency order beats feature appeal.** A system is built when what it depends on is solid.
2. **Measure before optimising.** No custom containers or allocators without data showing the need.
3. **No abstraction without a second concrete use.**
4. **Every stage ends with its test games grown and run.** An engine that is never used to build something drifts. The sample is *Hunna Wood* until [M7.4](plan/m7.4.md); the test games of the [vision](ROADMAP.md#vision) then take its place, one per profile that leads the stages, each grown only by what its stage needs (ADR-0345, ADR-0346).
5. **Headless is a normal configuration.** The engine must run without window, renderer or audio. This is what makes CI tests and dedicated servers possible.
6. **Instrumented from day one.** Profiling spans and GPU markers are added as systems are written, not retrofitted.
7. **The engine writes its own base,** as uwui and Yuna do, but for a short list where its own would be worse; a library stays until the engine's part is at least as good ([the rule](rules/engine/independence.md), the owner, 2026-12-29).
8. **Stability is promised from 1.0:** the C ABI, and a public façade of the Rust API, under semantic versioning kept strictly, a 2.0 coming with a tool that migrates code, projects and assets; what lies behind the façade stays free to change. Before 1.0, any API may break; the user's data never does, migrated (ADR-0207).
9. **Techniques enter because they solve a measured problem,** not to match another engine's feature list. The measured problem is the gap to the rivals measured, on each line of the [quality bar](quality-bar.md) (ADR-0215); for rendering, also the gap from a game's image to its visual targets and to the reference path tracer's image ([vision](ROADMAP.md#vision), ADR-0098, ADR-0216).
10. **What a person does, an agent does.** Every operation of the editor and of a running game that a person performs is a command that an AI agent can call through the engine's MCP server, the same command, not a path of its own (ADR-0099).
11. **Finished or absent.** A feature is in a release only once it meets its bar, its budgets, tests and documentation, on the platforms it promises; before, it waits behind an option marked experimental, its state written, never presented as finished (ADR-0207).

## Open decisions

Each is decided at the stage where it becomes necessary, not earlier. uwui's own are in [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#3-open-decisions).

| Topic | Candidates | Decide at |
|---|---|---|
| A sound's codec | one of the engine's, simple and light to decode; or Opus, by its library ([the mixer and the output are the engine's](rules/engine/independence.md)) | M7.5c |
| Scripting language | Lua, C#, dedicated VM, WebAssembly, other; one sandboxed runtime for scripts and mods; *one language, two targets*, a game's Rust compiled to WebAssembly while developed and natively to ship (ADR-0208) | Stage 8 |
| Shader language beyond WGSL | Slang, generated WGSL, with the native backends in view | Stage 9b |
| Network transport | the engine's own messages over UDP; the library of cryptography beneath them, kept for good ([the rule](rules/engine/independence.md)) | Stage 10b |
| Games' interfaces | uwui's core with a layer of the engine's, confirmed by a measure; a framework of their own if it fails (ADR-0209) | The end of uwui's Stage 2 (ADR-0354) |
| The light of each tier | one architecture of dynamic light, diffuse and reflected, sharp and glossy reflections among it (ADR-0330); on each tier, the way of tracing whose image is closest to the reference path tracer at equal GPU time: rays traced by the hardware, tracing in software, probes updated over frames, probes cooked; ray tracing never required (ADR-0216) | Stage 9a, by measure on each tier |
| When rays start | ray queries on the native backends, measured on RADV, the Steam Deck and Direct3D 12 (ADR-0216, ADR-0400) | Stage 9a |
| Virtual geometry's design | the base of all geometry: clusters of triangles in a hierarchy of detail, culling on the GPU, small triangles rasterized in software, and the way of applying materials that goes with it, a visibility buffer if measured better; foliage measured apart (ADR-0216) | Stage 9a's start |
| The shader's three layers | the surface, a material's; the model of light, which a game may write; the gathering of light and its visibility, the engine's, per tier; a system of shader modules that joins them, a dependency put to the owner (ADR-0216); a surface that can carry clear coat, anisotropy, sheen, transmission and thin film, and every layer able to give its position of the previous frame, for motion vectors (ADR-0330) | Stage 7, before anything is skinned |
| A budget of pipelines per game | bounded permutations of the material graph (ADR-0208) | Stage 9b |
| The genre of the 2D game | the 2D test game's, its directory renamed if it differs (ADR-0346) | when its demo is planned, at Stage 7b |
| The module of language models in play | optional, off by default; its budgets and the facts that bind it (ADR-0217) | Stage 9b, with characters' AI |
| From a person to a character | the way from a person scanned or sculpted to a character with its skeleton and its face (ADR-0347) | Stage 9b's start |
| Versions of large sources | Git with LFS, Lore, Perforce, measured on a game's sources of terabytes; the shared cache of cooked data beside them (ADR-0209, ADR-0239) | Stage 9b |
| Learned models | in play, inference on the engine's own compute shaders on every vendor's GPU, without a vendor's kit, the upscaler and the denoiser first, then faces; in tools, capture and voice; each model's licence and training data checked; the vendors' accelerations at Stage 9c (ADR-0216, ADR-0219) | in play, Stage 9a's start; in tools, Stage 9b's start |
| Solo video capture bridge | offline multi-camera sync, calibration, marker tracking and pose models, judged by a small real-room trial on the owner's GPU; plus legal review of US patent 10885691 before live visual replay during capture ([solo capture](rules/engine/capture.md)) | Stage 9b's start |
| Communities and site | where users talk, the site's form | 0.14 |

## Stages

Stages are ordered by dependency. They overlap in practice, and carry no dates on purpose.

### Stage 6c — The editor → 0.7

**Goal.** A real editor, built as a client of the engine, on its UI framework (ADR-0155).

The window, its viewports, handles, Play, hierarchy, tabs and layouts are built, and so are the levels of several files. Left, each in its file:

1. Beside any other milestone, since they draw no new panel: [some of a level's files](plan/m6c.6a2b.md), [what the editor does not know](plan/m6c.6a3.md),
   [the merge tool of levels](plan/m6c.m.md), [the hierarchy's search](plan/m6c.q3.md), [fuzzing and crash reports](plan/m6c.q4.md).
2. After the editor's port onto uwui, in this order: [its look](plan/m6c.l.md), [the inspector](plan/m6c.5f.md), [links between files](plan/m6c.6b.md),
   [building from a kit](plan/m6c.7.md), [the exit rehearsal](plan/checkpoint-b.md), [panels dragged to dock](plan/m6c.8.md), [the audit](plan/m6c.q5.md),
   [release 0.7](plan/m6c.9.md). [The editor at the display's rate](plan/m6c.q2f.md) says at its start whether it waits for the port.

**Out of scope.** Panels in windows of their own; a highlight that follows the pointer; files dropped on Wayland, and placed where they fall, which wait for winit 0.31;
a start page or a manager of projects; the modal keys G, R and S; a wireframe of the whole scene. Named layouts and the view's modes come at Stage 7, the world updated in place
and a game's own editing tools at Stage 8, story layers at Stage 9b, cells and streaming at Stage 10a, editors of materials, animation, effects and sound at Stage 11.

**If the stage must be cut,** the exit can do without panels dragged to dock, thumbnails (a list of names serves), stamp mode, a view of the running game, "keep this value" and
the system's notice of files changed.

**Exit.** A level of the game is built, saved and reloaded entirely in the editor, with undo and redo on every operation. The editor uses no private engine API.

### Stage 6d — uwui leaves the engine

**Goal.** uwui, the owner's UI framework, left this repository for its own, decoupled from the engine and designed as a project of its own, the editor and the game working as
before (ADR-0194).

How an application is written, uwui's documents, canvas and host, its desktop host on Linux and Windows, and its core for agents are built. uwui builds and passes its tests without a file
of the engine's; its repository holds its code, which the engine takes by one exact commit since 2026-12-28. [uwui's Stage 1 is planned](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md#stage-1). [Its audit](audits/2026-12-29-stage-6d.md) closed the stage on 2026-12-29. The rest of macOS waits for uwui's 1.0
(ADR-0353). The stage has no release of its own: it is released with 0.7.

**Exit.** uwui's code is in its repository, its CI green on Linux, Windows and macOS and its builds for the web and Android; the engine depends on it, the editor's and the game's
checks and budgets unchanged; a program on uwui compiles neither the renderer, the world nor the editor; how an application is written is decided; uwui's Stage 1 is cut into
milestones (ADR-0354).

### uwui's stages

In uwui's repository, in [its roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages): writing an application; Pluto on the desktop, on Android, then on the web; the engine's editor and Yuna's first interface; a game's interface, Slatty, Opium, to its 1.0 ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)). The engine does not wait for that 1.0: Stage 7 runs beside uwui's stages, and only what draws an interface waits: the editor's and the systems' panels for the editor's port, games' interfaces for uwui's Stage 2 (ADR-0345, ADR-0354). The engine leaves wgpu for its native backends, then is ported, once Pluto runs on its three platforms (ADR-0400); then it is ported at the end of each later stage of uwui's; until then it keeps wgpu and the uwui of its move (ADR-0276, ADR-0399).

### Stage 6e — The market measured

**Goal.** Measure the rivals of the [quality bar](quality-bar.md) before the stages that are judged against them, as M6d.0 did for uwui (ADR-0220).

- *Hunna Wood* moved to a private repository of its own, as a client from outside; `games/open-world` in its place, [a game of its own](rules/engine/test-game-open-world.md); the tests, benchmarks and measures moved to it (ADR-0219; the owner, 2026-12-30)
- A tool that measures a game on PC from outside, on the owner's machine and the Steam Deck, against the [rivals](#rivals) (ADR-0215)
- The light sensor's bench, which times input to photon
- A tool of blind tests
- The rivals' editors on the same level, and their compiling
- The first figures of each, in `docs/measurements.md`, each measure on the owner's games and account after the owner's consent (ADR-0215)

The stage runs beside Stage 7: its first item, [M7.4](plan/m7.4.md), beside the first steps of physics, so that no other system is written into a game that leaves; its tools and figures before Stage 7's criteria are judged (ADR-0345). It has no release of its own.

**Exit.** `games/open-world` holds every check, benchmark and measure that *Hunna Wood* held, and they pass; *Hunna Wood* lives in its own repository; each tool above has measured its rivals, their first figures in `docs/measurements.md`.

### Stage 7 — Runtime systems → 0.8

**Goal.** What a game needs beyond rendering, built on a proper concurrency model.

Its design, its trial and its first foundations are done, and its beginning is cut; what follows is cut when each part begins (ADR-0373). Each line below names the milestones
that bring it, in [`plan/`](plan/); [`PLAN.md`](PLAN.md) gives their order. Before anything is skinned, [the shader's three layers](plan/m7.5d.md) are designed; [the surface's](plan/m7.5d1.md) come first, beside physics.

- Job system, grown from Stage 6a's task pool (ADR-0107): dependencies, loops split across threads, work stealing if a measurement asks for it **[M7.6]**
- The rule of arrival: what changes the simulation enters as a step begins, the first where it is ready, or one fixed ahead where every machine runs the whole simulation; what serves the image alone arrives when it is ready; the stage's first work in the background follows it (ADR-0217) **[M7.2b1, done]**
- A render thread, decided by measuring the CPU that rendering still costs against the frame of delay it adds (ADR-0111) **[M7.6]**
- Hooks per component type, messages read at fixed phases, and a queue of the changes that parallel systems defer, designed with physics, audio and the events of games (ADR-0108) **[M7.6]**
- Memory: frame, arena and pool allocators where measurements justify them; allocation tracking **[M7.6]**
- Visual profiler: CPU, jobs, memory, GPU, frames, from a trace stream **[M7.6, its panel M7.12]**
- Physics, [the engine's own](rules/engine/physics.md), before the rest of the stage (the owner, 2026-12-29): bodies, colliders, constraints, queries (a ray or a segment against the world, ADR-0057), character controller; designed for vehicles (wheels and suspension, motorbikes, free flight), walking inside a moving vehicle, 2D, characters driven by physics, worlds in double precision and a simulation that runs the same way twice (ADR-0098); colliders made, changed and removed while a game runs; a time and a pull for one body, slowed, held or kept in the air while the others go on (ADR-0352); a body made of several shapes, each with its surface and its mass, as a car with its doors, a boat of pieces, a giant whose parts break; joints that break (owner, 2026-12-30) **[M7.5a, M7.8]**
- A car whole, its tyres, engine and gearbox, simulated faster than its world; "down" set by the place (ADR-0350) **[M7.8]**
- Riding: a character attached to a mount or a seat, with its animations, input and camera (ADR-0098) **[M7.8 to M7.10]**
- Cameras of play: a camera that follows and stays out of walls, locks on a target, and blends from one camera to another; riding's camera among them (ADR-0331); the first and the third person of one body, changed while playing, aim taken from the input, a camera worn on the body among the first person's settings (ADR-0346) **[M7.9]**
- Audio: sources, listener, spatialization, buses, mixing, streaming; the importer of audio files, moved from Stage 4 (ADR-0068); the engine's own mixer and output, for sound placed precisely around the listener's head, reverberation per room and sounds muffled by walls (ADR-0098); music that follows the action and its beat (ADR-0208, ADR-0350); rooms, doors and windows found from the walls that physics holds, and again when one opens or falls, never placed by hand: one answer for what is heard, by a player and by the AI, for smoke and for rain (owner, 2026-12-30); loudness metering (LUFS), declarative bus ducking and per-scene mix snapshots ([solo production](rules/engine/solo-production.md#audio-mix-basics-and-procedural-sound)) **[M7.5c, M7.11]**
- The core of skeletal animation: skeletons, skinning, clips, blending, moved from Stage 9b (ADR-0097); poses that are not entities, and bones that things are attached to (ADR-0108); clips imported from FBX and BVH beside glTF's (ADR-0209, ADR-0239); springs for hair, clothes and soft parts (ADR-0350), moved by the wind (owner, 2026-12-30) **[M7.5b, M7.10]**
- The skeleton and the face's controls that a game's characters share (ADR-0370); a performance in tracks of values, choices and events, played by two unlike heads in grey (ADR-0347), reserving [four optional format hooks](rules/engine/capture.md#format-hooks-at-stage-7) for Stage 9b without capture code **[M7.10]**
- Input action mapping, on the keys and buttons held that Stage 6a keeps (ADR-0107); vibrations and haptics sent back to gamepads (ADR-0330); wheels with force feedback, flight sticks and gyroscopes; several players on one machine, each device given to a player, each player a view of a shared screen (ADR-0331); a press a little early or late forgiven (ADR-0350); the time from an input to the image that shows its effect, and to the character's move, each with its figure (owner, 2026-12-30) **[M7.7, M7.10, M7.14]**
- UI of games: text, menus, HUD, on uwui, whose Stage 2 gives it motion, transforms, masks, focus driven by gamepads and screens written in files (ADR-0354, ADR-0357); UI on surfaces in the world, screen readers, and UI documents, the games' screens as data (ADR-0098, ADR-0132); the engine's layer over uwui's core, drawn in the render graph with the game's materials, 3D within an interface, the game's time (ADR-0209); the foundations of the [quality bar](quality-bar.md)'s menus: every input answered in the frame, transitions interrupted, screens preloaded, sound on the motion (ADR-0215) **[M7.13]**
- Physics', sound's and animation's criteria ([quality bar](quality-bar.md)), their figures set by the design session (ADR-0372), measured against Unreal's on the scenes rebuilt alike (ADR-0215) **[M7.16]**
- Games get the registry of operations that the editor has, and input actions that tester agents drive (ADR-0220); agents send mouse, gamepad and text, record images in sequence and sound, and read a trace (ADR-0349) **[M7.15]**
- An image that never slows, however much happens at once: a step counts its own work, and what gives way first is written in an order, the same on every machine, so that a crowd that flees a falling wall costs no late frame (owner, 2026-12-30) **[M7.6]**
- Several saves, and checkpoints, that a game offers (ADR-0081, ADR-0350); a game suspended, or its surface lost, a normal state (ADR-0350); a budget for a save's size (owner, 2026-12-30) **[M7.6]**
- Each system with its format, its preview in the editor, its tools for agents and its check (ADR-0349); an example that runs and a short page, both checked, for the agents that use it (the owner, 2026-12-28) **[each, previews M7.12]**
- The editor's named layouts, one for each kind of work, and the view's modes, once there are two of each (ADR-0374) **[M7.12]**
- The simulation on every core in a fixed order, replayed bit for bit on every system, checked in CI by a hash of the world at each step (ADR-0366); time and random numbers from the engine, seeded (ADR-0208); the world's hour, apart from the count of steps, kept in saves, which may leap (ADR-0352) **[M7.2b2, M7.6]**
- Rewinding while a game is played in a development build: its last seconds kept, stepped frame by frame, each value read (ADR-0209), extended across Stages 7–8 with live parameter replay and a one-button repro bundle for agents ([solo production](rules/engine/solo-production.md#game-feel-repro-capture-saves-post-launch-and-official-modules)); in a shipped game, a return to a past step, exact and within a budget (ADR-0350) **[M7.6]**
- Replays that drive recorded runs through the test games at each push, finding the commit that breaks or slows one (ADR-0208); the worst moment sought by a machine, which varies the inputs until a step or an image costs the most, or a rule breaks, and keeps the run; what each place costs, shown on its map in the editor, with the piece that is the cause (owner, 2026-12-30) **[M7.2b3, M7.6, its map M7.12]**

**Exit.** The test games have an animated character in a physical level, with sound and a UI, and are profiled end to end; in `games/open-world`, a character walks believably, gets into a car and drives it, seen in the first and the third person; one performance is played by two unlike heads in grey (ADR-0346, ADR-0347); physics, sound and animation meet their criteria against Unreal's scenes; the tester agents play the test games end to end and find nothing that blocks, crashes or misses a budget (ADR-0220).

### Stage 7b — The demo in 2D

**Goal.** Players outside the project run a finished piece of a game made with the engine, before the first sale (ADR-0346).

Brought forward from Stages 9a, 9b and 11, for a 2D game alone:

- Animated images, and 2D animation as far as the demo needs it; 2D lights, and depth by layers (ADR-0350)
- Levels in 2D made in the editor: tile maps painted in layers, with their collisions and tiles that choose themselves, beside sprites placed freely (ADR-0331, ADR-0350)
- Simple particles
- Build, cook and package for Linux and Windows, updates, cooking that works outside this repository (ADR-0100, ADR-0215)
- The demo: short, finished, free, its code public under MIT-0, its content in a private repository; published on the owner's go

The stage has no release of its own: what it delivers is released with 0.9.

**Exit.** The demo is installed, updated and finished by players on machines that the project does not own; what they report is fixed, or recorded in `docs/debt.md`.

### Stage 8 — Extensibility → 0.9

**Goal.** Others can extend the engine without modifying it.

- Module activation: a game enables only what it needs
- Plugin architecture for runtime and editor
- Scripting (language decided here), bound through reflection, with reload and debugging
- The world updated in place when its scenes change while a game runs, keeping the handles that the game's code holds, moved from Stage 6 (ADR-0089, ADR-0155)
- Mods for every game that enables them: data first; code only in the sandbox that scripts share, with declared rights, limits of memory and time, a failing mod stopped alone; manifests and plugins signed; the editor as the modders' tool (ADR-0208); mods found and installed from within a game, through a store's workshop (ADR-0331); what players make in a game sent and received the same way, as data alone, read as files that may be hostile (ADR-0352)
- A game's Rust code reloaded hot, its state kept, within the budget of the [quality bar](quality-bar.md) (ADR-0208, ADR-0215)

The C ABI and the C++ SDK moved to Stage 11, derived from the API that the editor and the game will have proven (ADR-0097).

**Exit.** The test games' gameplay lives in plugins using only public API.

Stage 9 is split in two (ADR-0052): the narrative vertical slice of Stage 9b needs a production renderer first.

### Stage 9a — Production renderer → 0.10

**Goal.** Render what a shipped game shows, beyond a simple scene.

The stage is in three parts, split when it is planned, the foundations first, before any technique is chosen (ADR-0216, ADR-0220).

The foundations:

- Compute shaders and indirect draws in the GPU layer (ADR-0115); the GPU's floor raised for every tier ([open](ROADMAP.md#open-decisions)), with mesh shaders, which [every GPU supported has](rules/engine/tiers.md#not-built-yet)
- The shader in three layers, joined by a system of shader modules ([open](ROADMAP.md#open-decisions)); the editor's views and the interfaces of games drawn with materials follow them
- The render graph open to games, in the stage's first milestone: passes that a game registers; buffers and compute in the graph; a size drawn apart from the size shown; targets kept from one frame to the next; a model of resources ready to drive explicit barriers and the aliasing of memory on the native backends (ADR-0216)
- The sky computed on the GPU, which a game may replace
- Motion vectors from everything that moves, skinned and deformed meshes included, which temporal anti-aliasing, the upscalers, motion blur and the denoiser read (ADR-0330)
- The reference path tracer first, the ground truth of image tests and visual targets (ADR-0208), and the measure of an image's closeness to it; tracing in software built first, which serves the path tracer on CI's CPU drivers, the modest tier and the probes; the surface and the light that a ray meets computed by the same code as the rasterizer's (ADR-0216)
- Virtual geometry, the base of all geometry, as its design decides ([open](ROADMAP.md#open-decisions)); meshes cooked in clusters come with Stage 9b's cooked archives (ADR-0216)
- Learned inference on the engine's own compute shaders ([open](ROADMAP.md#open-decisions))
- The backends decided by measure: when rays start ([open](ROADMAP.md#open-decisions))

Light:

- Dynamic light without long bakes, one architecture for every tier, each tier's way of tracing chosen by its closeness to the path tracer at equal GPU time ([open](ROADMAP.md#open-decisions)); artists light once, whatever the tier (ADR-0216)
- Reflections, sharp and glossy, in that architecture, each tier's way chosen by the same measure (ADR-0330)
- Shadows: shadows of point lights, the tiles of spot lights' shadows sized by how large each light shows on screen (ADR-0058)
- Many lights, by a method that keeps several ways of lighting possible in one frame: clustered forward is expected, chosen here by measurement (ADR-0098)
- An eye that grows used to the dark and to the light, the whole image and its parts; a night that can be read away from lamps (owner, 2026-12-30)
- Light that changes with the weather; smoke and particles lit as the rest is; shadows to the horizon (owner, 2026-12-30). To weigh at the stage's planning: bounced light under another weather, a lamp's light carried as far as it goes, two lights in the sky at dusk
- What a ray meets when leaves are cut out of a texture or a mesh moves, and the memory that it takes, measured with foliage and virtual geometry together
- The learned denoiser; temporal anti-aliasing; the engine's own temporal upscaler, learned, and FSR, the upscaler run before the effects after the frame (ADR-0216)
- The mode of performance at 120 frames a second ([quality bar](quality-bar.md)); an image drawn smaller, down to a floor, before it is ever late; no hitch as a zone changes, for want of a pipeline (owner, 2026-12-30)
- Quality set per hardware tier ([vision](ROADMAP.md#vision), ADR-0098), each technique stating its tier and its fallback, measured against the tiers' budgets (ADR-0114); the tier detected at a game's first start, and a menu of settings that games show (ADR-0331)

Looks and subjects:

- The look of a game in its look file: the curve of tones, each effect after the frame, its color grading; the model of light that a game writes; passes of the game's own and the kinds of materials that it registers (ADR-0098, ADR-0111, ADR-0215)
- Stylised tools, as the [quality bar](quality-bar.md) lists them, and the pieces for 2D and stylized games that no earlier stage needed ([vision](ROADMAP.md#vision), ADR-0215)
- A photo mode that a game turns on: the game paused, a free camera, the look file's effects changed (ADR-0331)
- A camera's lens and sensor, a camera worn on the body among them, from the stage's first milestone; surfaces painted, soiled or washed in play, on the layers that [M7.5d1](plan/m7.5d1.md) decides; views drawn in the world, mirrors and screens; how lit a place is, readable by the AI (ADR-0350)
- Shapes to draw made and changed while a game runs: a wall raised by a player, a hill dug (ADR-0352)
- Textures cooked in a format that phones read, and one phone measured when the GPU's floor is fixed (ADR-0350)
- Materials' models beyond the base: clear coat, anisotropy, sheen, transmission and thin film (ADR-0330)
- Realism, subject by subject ([quality bar](quality-bar.md)): skin lit through subsurface scattering, eyes, hair, skin and hair each with a level for each tier; transparency, clouds within a budget, fog, ambient occlusion, decals; a day-night cycle; HDR output, and images of high range imported from OpenEXR (ADR-0098, ADR-0215, ADR-0239)
- The stability of the image as a measured goal: no shimmering, no trails, no detail that pops in (ADR-0098); judged on leaves across the view, rough metal, a lamp switched on or changed in size, smoke, and a camera that cuts (owner, 2026-12-30)
- The blind tests by people and the test of signature ([quality bar](quality-bar.md))

**Exit.** A level of each 3D test game, outdoors and indoors, with a day-night cycle, many lights, transparency and anti-aliasing, within the frame budgets of the [quality bar](quality-bar.md) on each tier, covered by image tests; each tier's image measured against the reference path tracer; the blind tests and the test of signature passed (ADR-0220).

### Stage 9b — Content production → 0.11

**Goal.** A solo creator or a small team can produce a narrative game.

The stage is in three parts, in this order, split when it is planned: the chain of production first, so that the first game sold does not wait; then characters, faces and AI, two believable characters first, one realistic and one stylised (ADR-0347); then story, sequencer, menus' timeline and effects (ADR-0220). Inference in tools, capture and voice, and the way from a person to a character, are decided at its start ([open](ROADMAP.md#open-decisions)).

The chain of production:

- Material graph → IR → shader generation; values set per instance (ADR-0057); variants, permutation cache, async compilation; a budget of pipelines per game, every pipeline listed when cooked, none created after a level starts (ADR-0208)
- Cooked archives redesigned, with meshes cooked in clusters for virtual geometry (ADR-0216)
- Scenes imported from OpenUSD and caches from Alembic; Blender linked live, a change in it seen in the editor and the running game within a second (ADR-0209, ADR-0239)
- Large sources: sources of terabytes kept in versions, and a shared cache of cooked data, so that nobody cooks again what another has cooked ([open](ROADMAP.md#open-decisions), ADR-0239)
- Build, cook and package: Development, Shipping, Server, Editor configurations, for Linux and Windows; packages for applications too (ADR-0173). Builds without a console (Windows games) write their log to a file. Each package carries the notices of the licences of the code, fonts and assets it holds (ADR-0331), generated from pack/folder provenance manifests that also export an optional storefront AI-disclosure report; a separate unhashed editorial index (draft/final status, notes, incremental reverse dependencies and orphan sources, extending M6c.7/M7.3); cooker clip loudness normalisation; and three-tier whole-game checks (incremental cooker technical checks, fast manifest/graph checks, heavy/nightly headless runs; [solo production](rules/engine/solo-production.md)).
- Updates of shipped games: archives, patches that download only what changed, downloadable content and expansions as packages added to an installed game; from its first release, a save written by a shipped version of a game loads in all of its later versions, checked in CI with one save fixture per shipped version (ADR-0100) and a CI save-schema diff check failing on unversioned layout changes ([save files](rules/engine/save-files.md#from-a-games-first-release)); the same updates serve applications (ADR-0173)
- A game built, sent to a paired device, started and driven from the editor in one action; Steam's integration as an optional crate, Steam Input and its glyphs, the keyboard on screen, saves in its cloud (ADR-0209), its achievements and statistics (ADR-0331)
- Stage 7b's tools of 2D, grown by what the 2D game sold asks (ADR-0346)
- The first game sold on the engine, the 2D test game: its code public under MIT-0, its content, levels, art, music and identity, in a private repository (ADR-0207, ADR-0219)

Characters, faces and AI:

- Animation beyond the core that Stage 7 builds (ADR-0097): state machines, blend trees, IK, retargeting, root motion; motion matching with a coverage analyser, its memory within a budget, procedural stride, orientation and slope warping, clip mirroring and quadrupeds; 2D animation (ADR-0098); animation in steps, with smears, for stylised games (ADR-0215)
- The way from a person scanned or sculpted to a character, on Stage 7's skeleton and face controls ([open](ROADMAP.md#open-decisions)); add-ons for Blender that prepare the face's controls and its drawn shadows (ADR-0347)
- A performance generated from the voice and the text, then retouched by hand in the editor, in the scene; what lives by itself, blinks, breath, gaze; the voice model tried first on the owner's GPU (ADR-0347)
- The creator of characters, for players in a game and for those who fill a world: a character is a recipe of parameters that saves and the network carry (ADR-0347, ADR-0350); garments bake skin-hiding masks and body-family fitting at creation or load time to hold Steam Deck crowd budgets ([solo capture](rules/engine/capture.md#locomotion-scaling-and-garments))
- Animations that two characters play together (ADR-0350), their bodies of unlike builds touching without entering one another (owner, 2026-12-30)
- Official modules, each born in a test game: abilities, effects and inventories; climbing, swimming, gliding and grappling (ADR-0348, ADR-0350); calm water, a lake or a pool, in which a character swims and things float, its height read by the simulation: the first of [two parts](#stage-10a--large-worlds--012) (owner, 2026-12-30)
- Solo multi-take capture and body capture ([solo capture](rules/engine/capture.md), amends ADR-0239): one actor performing several characters sequentially in one calibrated room with 3D screen playback, cross-take contact solving, authored hand-grasp sockets, local source ingestion (BVH, local sensor suits over Open Sound Control and Virtual Motion Capture), and a swappable offline companion bridge for multi-camera consumer video ([open](ROADMAP.md#open-decisions))
- Faces beyond blend shapes, with learned correctives; a face driven by its voice alone in each language, with its emotions; a performance captured with a plain camera; lip sync (ADR-0098, ADR-0215)
- Hair, cloth and flesh simulated; reactions physical, blended with animation (ADR-0215)
- A track of combat for each animation: a blow's frames, its zones that hit, its windows to cancel, its stops on impact (ADR-0208)
- Navigation: navmesh, pathfinding, spatial queries, a path that may wait its turn and is answered at a step that every machine shares (ADR-0352); the AI of characters beside it (ADR-0098), classical and at the market's best: perception, behaviours edited as graphs, schedules, memory of the player's acts and factions saved with the story's state (ADR-0208, ADR-0217); characters' AI's criteria ([quality bar](quality-bar.md)), and the distance within which no extra is hollow
- An AI that does not cheat (owner, 2026-12-30): a mind reads what it saw, heard or was told, never the player's place, which the engine holds by what its system may read; it keeps the reason of each act, which a game may show. Witnesses who tell what they saw, more or less well; news that travels, with its source, its hour and how sure it is; an alarm that spreads through a crowd, then calm that comes back; emotions that come from what happens, not from the voice alone; pursuers who never appear in sight. To weigh at the stage's planning: what a mind out of sight keeps, and how it comes back; its cost and its time to react, measured, then given a figure
- How aiming, driving and moving feel, judged in sessions of play: no realism that only slows; aids to find one's way, and a mode of high contrast (owner, 2026-12-30)
- Language models in tools write variants of lines and reactions, which authors read and freeze; the optional module of language models in play is decided here ([open](ROADMAP.md#open-decisions), ADR-0217)

Story, sequencer and effects:

- Dialogue and quests, with the state of a story that they read and that scenes depend on; the rules of a particular game stay in the game (ADR-0098); layers of a level that exist while a condition on the story holds (ADR-0112); every branch of a story checked reachable, and tables of data edited in the editor (ADR-0350)
- Translation tables and voice (ADR-0098), with per-line content-hash staleness tracking across voice, lip-sync and translations (draft vs final), glossary checks and translated-duration checks against scene timing ([solo production](rules/engine/solo-production.md#narrative-scratch-voices-translations-and-lighting-per-shot))
- The tools of those who write and design: a writer's tool for trees of lines, in-editor scratch-voice recording with a pluggable out-of-process local draft voice model hook, and a structured world's bible (characters, places and facts with validity, witnesses and sources checked deterministically for contradictions); a level blocked out in simple shapes before its art; a camera held by hand for the sequencer (ADR-0239)
- Sequencer: camera, animation, audio, event and VFX tracks; per-shot local light rigs and look overrides; a timeline that animates menus without code, for designers and agents, a general need of uwui's (ADR-0215); a sequence rendered to a video file, above the game's quality, for trailers (ADR-0331)
- Video played in games: cutscenes rendered beforehand, logos at the start, menus' backgrounds; its codecs decided here, a dependency put to the owner (ADR-0331)
- VFX: CPU and GPU particles

**Exit.** Two characters act a scene, one realistic and one stylised, judged blind (ADR-0347); the 2D test game is sold, through the chain from the store to an update; the open-world test game grows into a short narrative vertical slice (animated character, cutscene, gameplay) that ships as a packaged build; faces and reactions judged blind, and the test of signature passed (ADR-0215, ADR-0220).

Stage 9c is added by ADR-0098: the rendering of the games of the [vision](ROADMAP.md#vision) needs what native graphics APIs alone give. The backends themselves come sooner (ADR-0400).

### Stage 9c — What the native GPU backends open

**Goal.** Give the renderer the features of the GPU that wgpu lacks or holds as experimental.

- The Vulkan and Direct3D 12 backends behind the engine-owned API of `slime-gfx`, written before the editor's port onto uwui (ADR-0400)
- Work on several queues of the GPU in parallel, resources without a declaration per binding, explicit memory, upscalers and frame generation, the vendors' tools for latency and GPU crashes
- The enthusiast tier's top rung, path tracing in real time, here unless Stage 9a brought it ([quality bar](quality-bar.md), ADR-0216)
- The vendors' accelerations for learned models, DLSS and XeSS as optional crates (ADR-0216)

While the engine draws on wgpu, a feature that it blocks goes through wgpu's access to the API underneath it. The stage comes right after Stage 9b and has no release of its own; what it delivers is released with 0.12 (ADR-0131, ADR-0170, ADR-0194).

**Exit.** The game uses each of these features where its GPU offers it, on Linux and on Windows, and the image tests pass with and without them.

Stage 10 is split in two (ADR-0097): streaming, which an open world needs, does not wait for networking, which the first game does not need.

### Stage 10a — Large worlds → 0.12

**Goal.** Scale beyond a single level.

The stage is in two parts, split when it is planned (ADR-0217, ADR-0220).

Streaming and the data's foundations:

- World streaming: cells, async I/O, priorities, memory budgets, HLOD; cells computed by cooking and kept out of identities, what refers to each other loaded together, a region prepared in a second world then switched to with what follows the player (ADR-0112); textures streamed by their levels of detail, and a priority computed at each frame within the classes of requests (ADR-0113)
- Dense content stored densely: compact typed arrays per cell, its edits kept as differences; an object becomes an entity only when something acts on it, a tree felled, a wall destroyed (ADR-0217)
- Generated scenes, and what is generated named by its generator, the generator's version, its seed and its region, its base generated again when it loads; compact identities; a budget of spawning per frame; saves per region; the save's format gains generated scenes before any game ships (ADR-0217)
- Large-world coordinates; a cell's address and its source suppose neither a flat grid nor a local file (ADR-0350)
- High-scale rendering beyond Stage 9a's virtual geometry and light: GPU-driven rendering, advanced culling, virtual texturing, each admitted against a measured problem (ADR-0216)
- No visible limit to the distance seen ([quality bar](quality-bar.md))
- First, before the formats of a cell are fixed: cells loaded and let go within a budget of memory and of time per frame, tried on a world made for it
- One file per cell; a budget of cooking time per km², cooking spread over several machines (ADR-0208, ADR-0209, ADR-0239)

Destruction, generation and the living world:

- Destruction, on Stage 7's physics: what an artist cut beforehand, and what breaks where it is struck; the same everywhere, kept in saves, the same on every machine online, updating light and the AI's paths; judged blind against the rivals, with the lead's margins on its cost; no world of voxels (ADR-0217); a car's bodywork that bends where a blow lands, its parts that hang then fall, felt in the driving (ADR-0352); a limit to what is kept of it, said to whoever builds the world; a place changed or destroyed that shows it from afar; the bench where a crowd flees it (owner, 2026-12-30)
- Procedural generation. At creation: graphs of rules for terrain, rivers, roads, vegetation, villages, buildings and their interiors, their result changed by hand, then [generated again without losing those changes](rules/engine/worlds-content.md#generated-and-destroyed) (owner, 2026-12-30). In play: small details seeded on the GPU, the same each time; levels or worlds generated from a seed, as each game chooses, the same on every machine, in replays and online; a save keeps the seed and the changes; generation runs in the background within the budgets of frames. The space opera's planets stay made by hand (ADR-0098, ADR-0217)
- Terrain, vegetation and their editing tools: maps made in the editor, never in Blender, which makes their pieces; a relief generated by a graph or imported from 16-bit PNG, OpenEXR or elevation data; rivers, roads and cliffs drawn as curves; zones painted, filled by graphs, then changed by hand; placements imported from OpenUSD (ADR-0217, ADR-0239); cliffs with a volume of their own, no ground stretched on a slope, no plant seen to repeat; each place given a reason to go there (owner, 2026-12-30)
- Crowds and traffic, of thousands of characters, in the three levels of life of the [quality bar](quality-bar.md) (ADR-0098, ADR-0215); roads with lanes, junctions and lights; paths shared by thousands at once (ADR-0352); animals, with lives of their own; drivers and pursuits, off the road too (owner, 2026-12-30); a million things simulated and saved, from Stage 7's contract (ADR-0350); a step longer than a frame, run beside the frames, for strategy and management (ADR-0367)
- Terrain that deforms, hair drawn strand by strand, simulated cloth (ADR-0098)
- Water, its second part (owner, 2026-12-30): a sea with waves, rivers that flow, foam, the view beneath the surface, boats and what floats, all on the height that the simulation reads
- Weather (ADR-0098): rain, puddles, snow and seasons, over the surfaces made ready for them at [M7.5d1](plan/m7.5d1.md), crossed at full speed without a jump; one wind for plants, cloth, smoke and particles; plants that bend, are cut and break (owner, 2026-12-30)
- Fire, water, wind and electricity that react to each other (ADR-0350)
- The test worlds of the [quality bar](quality-bar.md), made with the tools of generation, their content mostly generated (ADR-0217)

**Exit.** The test worlds are crossed within the open world's budget of the [quality bar](quality-bar.md), on every tier; destruction and generation replay and save the same (ADR-0220).

### Stage 10b — Networking → 0.13

**Goal.** Scale beyond a single machine.

- Networking: transport, replication, RPC, prediction, reconciliation, lag compensation, interest management for hundreds of players in one place (ADR-0098); what a run creates numbered by the server, what scenes place named alike on every machine (ADR-0109)
- Synchronized physics, proximity voice chat, games hosted by a player with relays, a world split between servers (ADR-0098)
- The threat model of ADR-0096 extended to the network (ADR-0098)
- The data that servers keep for players converted from one version of a game to the next (ADR-0100)
- Dedicated server build
- Lobbies, invitations and leaderboards, each time sent with its presses and its build, run again by a server that accepts or refuses it (ADR-0352); a game watched, live or again; one step replayed when an input comes late, for fights between two players; orders alone sent for thousands of units (ADR-0350)
- `games/arena`, the competitive shooter's test game, begun with the stage (ADR-0346)
- No anti-cheat in the kernel; Easy Anti-Cheat and BattlEye as optional crates; the delay felt from an input to its effect, budgeted; a simulator of networks in the editor and CI; a host that leaves replaced; players of different stores together; the relay and the server, their protocols published, run anywhere (ADR-0207, ADR-0208)
- The network's criteria of the [quality bar](quality-bar.md), against the rivals, the server's cost per player among them (ADR-0215)
- Destruction and generation in sync online, the seed sent rather than the data (ADR-0217)

The stage is split in two halves when it is planned (ADR-0098).

**Exit.** Several clients play the test games connected to a dedicated server; the network's criteria of the [quality bar](quality-bar.md) are met; destruction and generation stay in sync online (ADR-0220).

### Stage 11 — Production readiness → 0.14, then 1.0

**Goal.** External projects can rely on the engine.

- Complete editor: the previews that came with each system (ADR-0349) grown into full editors of materials, animation, effects and sound, their polish; the procedural sound graph beside the sound editor, with strict voice CPU caps and pre-baked variant buffers ([solo production](rules/engine/solo-production.md#audio-mix-basics-and-procedural-sound)); sequencer, profiler, build tools, plugin manager, panels in windows of their own (ADR-0155); the palette of commands came with Stage 6b (ADR-0151), and saved layouts come with Stage 6c
- Editor extensibility: custom panels, inspectors, importers, asset types, build steps
- C ABI: opaque handles, versioned structures, function tables, explicit ownership, explicit error codes; moved from Stage 8 (ADR-0097)
- C++ SDK as an ergonomic wrapper over the C ABI, with a C++ sample that builds against it
- Crash reporting and diagnostics: reports and hours of use sent by the user's choice from 0.14 ([quality bar](quality-bar.md), ADR-0215), and CLI crash symbolication and deduplication for solo post-launch triage ([solo production](rules/engine/solo-production.md#game-feel-repro-capture-saves-post-launch-and-official-modules))
- Migration tooling for assets, projects and serialized formats
- Deprecation policy
- macOS as a supported platform, unless a Mac has checked it sooner (ADR-0173)
- User, SDK and engine documentation: a book from nothing to a game shipped, the API's reference, examples that run, a site, checked in CI; templates of games drawn from real ones (ADR-0207)
- Several people and agents in one level at once; the engine's own agent in the editor, an optional crate, beside those installed on the machine, which come after 0.7 (ADR-0375); a visual editor of games' interfaces; Git within the editor, Lore and Perforce later (ADR-0209)
- The engine announced, contributions opened, a policy of its name and marks, at 0.14 (ADR-0207); the engine's licence and the contributors' licence agreement in force (ADR-0214)
- Documentation written for agents ships with the engine; a command that makes a new game and writes its `AGENTS.md`, and cooking that works outside this repository, before the first agent bench (ADR-0215, ADR-0220)

**Exit for 0.14.** An external project is built without touching engine source; the engine's licence and the contributors' agreement are in force; the agent bench has run (ADR-0220).
**Exit for 1.0.** A compatibility promise can be made and kept. There is no deadline for this.

## The engine's own parts

Decided on 2026-12-29: [what the engine writes, and what proves it](rules/engine/independence.md). Sizes in milestones, rough estimates to add to the stages; the first two milestones of each
part correct them. The project made some 250 milestones in its first 77 days.

| When | What the engine writes | Size |
|---|---|---|
| First of Stage 7 | [mathematics](../crates/slime-math/README.md), in glam's place: done | 1 |
| Then, before the rest of Stage 7 | [physics](plan/m7.5a.md), in five steps | 50 to 120 |
| Beside, when a session is free | KTX2, identifiers, tangents and [TOML](../crates/slime-serialize/README.md#the-reader-of-toml-and-what-judges-it): done | 3 |
| The rest of Stage 7 | the log and its spans of time, gamepads, the output of sound: in uwui's repository, for the owner's other projects too | 8 to 16 |
| From 2026-12-31, then beside physics | [the GPU backends](plan/n.md), shaders compiled ahead among them | 13 to 18 |
| Once uwui has JSON | the reading of glTF; serde out of the development channel | 5 to 10 |
| Stage 9a | the compression of textures, whose new formats that stage needs | 6 to 15 |
| Stage 9b | characters' paths, Recast as a reference | 10 to 25 |
| As uwui has them | windows at its port; BLAKE3, base64, signals; images and the systems' names, which it plans after its 1.0 | with each move to a newer uwui |

That is 97 to 213 milestones, of which physics is more than half. 0.8 comes later by the first two lines and part of the fourth; 0.7, which waits for the port, by the 3 to 8 that the GPU backends take beyond the ten first planned. The engine's 1.0 does not wait
for uwui's last parts, fonts and images among them: a release names the libraries that it still holds.

## Rivals

The *rivals*: games and engines named as benches of measure only, here and in `docs/measurements.md` with their version, settings and date, never as an inspiration (ADR-0215). On each criterion, the best rival measured is the bar of the [quality bar](quality-bar.md). For the density of a city, GTA 6 once it is on PC, and Cyberpunk 2077 until then; of a forest's foliage, Horizon Forbidden West and Crimson Desert. Each measure on the owner's games and account waits for the owner's consent.

- Games' image: Unreal 5, and the engines that studios keep for themselves, RAGE, Decima, BlackSpace and REDengine, seen through their games. Unreal 5 is measured on scenes rebuilt alike with the engine's own assets: the image against the reference path tracer, and every cost, at equal content.
- Games on PC, measured from outside on the owner's machine and the Steam Deck: frames and their pacing, hitches while crossing the world, memory and video memory, power, the processor's load, the time to control, loads, the size installed and the image's stability. Red Dead Redemption 2, Cyberpunk 2077, Horizon Forbidden West, Crimson Desert and Death Stranding 2 to begin; GTA 6 once it is on PC.
- Physics, sound, characters' AI, animation and the network: Unreal's Chaos, MetaSounds, AI, animation and replication with Iris, on the same scenes, and the games above; for the network, Valorant and Counter-Strike 2 too.
- Stylised games: captures of Genshin Impact, Wuthering Waves and Mouse: P.I. for Hire. Menus: captures of Persona 5 Royal and Metaphor: ReFantazio.
- The editor: Unreal, Unity, Godot and Blender, the same level opened in each; the best editors of games and of 3D content, for how fast they answer, their docking, and frames drawn only when something changes. Compiling: Unreal, Unity and Godot.
- Agents: the same agents given the same tasks in the engine, Unreal, Unity and Godot, each with its own tools for agents.
- The editor's interface: the most refined interfaces of the time, in motion, materials such as glass, type and responsiveness (ADR-0170, ADR-0171). Applications' references are in [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/quality-bar.md), which measures them as the engine is measured: the light sensor, blind tests by people, compiling's budgets and hours without a crash (ADR-0215).

## Continuous tracks

These run through every stage. They are never "a phase for later".

| Track | Content |
|---|---|
| Testing and CI | Unit, integration, image comparison, serialization round-trip, budgets kept by counters and ratios of times ([quality bar](quality-bar.md)) |
| Platforms | Every stage's test games build and their tests pass in CI on Linux and Windows; windowed behaviour is checked by hand on both |
| Profiling | Instrumentation added with each system |
| Performance budgets | The [quality bar](quality-bar.md), measured at each milestone that touches it |
| Rivals measured | From Stage 6e on, the rivals of the [quality bar](quality-bar.md) measured again as their versions change; each stage judged against them, and each stage that touches rendering ending with its blind tests and its test of signature (ADR-0215, ADR-0220) |
| Iteration speed | Compile times measured at each milestone against their budgets ([quality bar](quality-bar.md)), by `scripts/compile-times.sh`: one set of features where a program and the game that its Play builds meet, so that an engine change is compiled once for both; dependencies optimised in debug builds; mold as the linker on Linux; a profile for shipping with optimisation across crates (ADR-0220, ADR-0221). Hot reload, startup time; a change seen within its budget (ADR-0208) |
| Diagnostics | Logs, assertions, crash reports, hours of use counted (ADR-0176, ADR-0215) |
| Documentation | ADRs, architecture notes, API docs, sample walkthroughs |
| Samples | One runnable example per stage, kept working; the test games, each grown by what its stage needs and run at its end (ADR-0219) |
| Agents | From Stage 6 on, each system exposed to AI agents through the engine's MCP server as it is written (ADR-0099), on uwui's core for agents (ADR-0218), with rights for each agent, previews before applying, tools found by families and games replayed from a seed; a paired machine on the local network in development builds (ADR-0209). Just after 0.7, a conversation in the editor with the agent installed on the machine, five used as they are and any other by ACP (ADR-0375). Agents of any provider: nothing asks more than MCP's basic tools, and the bench runs several, a cheap or local model among them (ADR-0349). *Tester agents* play the test games end to end through the MCP server at the end of each stage, and report what blocks, crashes or misses a budget; the agent bench runs at each release once it can ([quality bar](quality-bar.md)); each new game gets an `AGENTS.md` (ADR-0215) |

## Horizon

Direction only. None of this is planned work until Stage 11 is reached.

- **Online platform for MMO-scale games.** A closed, paid service of the owner's, the engine complete without it (ADR-0207). Distinct from the engine: gateway, authentication, persistence, world and instance services, chat, economy, group finding, anti-cheat, observability, deployment. The engine supplies serialization, replication, headless servers and world partitioning.
- **Consoles.** Only with official SDK access, and hardware to test on. Built on the native backends (ADR-0098, ADR-0400), each a private layer, outside this repository, for approved studios (ADR-0209).
- **Virtual reality** through OpenXR, after Stage 9c, when a game asks (also usable as a playback option for [solo capture](rules/engine/capture.md)); **mobile and web games** for the engine's other users, after 1.0 (ADR-0209), phones kept possible from Stage 7 (ADR-0350).
- **Solo production modules (born in games first, ADR-0348):** automated dialogue camera staging, local or consented playtest heatmaps (never default telemetry) and per-game balance aggregators over headless runs ([solo production](rules/engine/solo-production.md#game-feel-repro-capture-saves-post-launch-and-official-modules)).
- **What some genres ask further** (ADR-0350, ADR-0352): flight computed from a craft's shape; a whole planet streamed; players who make levels within a shipped game, beyond mods; a player's voice as an input; clips recorded in play; several screens for one view, the head followed, and a car's state sent to dashboards and moving seats, for driving simulations. Nothing built before blocks them.
- **Large-team workflows.** Asset locking and distributed builds; editing at several moved to Stage 11 (ADR-0209); the shared cache of cooked data moved to Stage 9b, and cooking spread over machines to Stage 10a (ADR-0239).
- **Ecosystem.** A store of plugins and assets after 0.14, its plugins checked and signed, 10 % of sales, none in a creator's first year (ADR-0207, ADR-0214); templates come with Stage 11.
- **Products around the engine,** closed, outside this repository (ADR-0214): support for studios, maintenance extended, services of experts and licences made to measure, after 0.14; a paid programme of partners, from 0.14; a hosted assistant in the editor, beside the agents that people bring free through the MCP server; the online services, paid by use at first.
- **Governance.** A foundation, a second maintainer and a plan of continuation, after 1.0 (ADR-0207).
- **Visual scripting** of every logic. Node graph → IR → VM or native code, once reflection, scripting and undo/redo are mature. The graphs of dialogue, animation, materials and characters' AI come with their stages, and the procedural sound graph with Stage 11 (ADR-0209, updated 2026-12-30).
- **Research track.** Paper → prototype → benchmark → production evaluation → merge.

## What each system to come needs

What the stages' order rests on, for the systems that are not built. [`ARCHITECTURE.md`](ARCHITECTURE.md#who-may-depend-on-whom) says who depends on whom today.

| System | Needs |
|---|---|
| Physics, sound, animation, navigation | The world |
| Riding | Physics, animation, input actions |
| Performances of characters | Animation, sound |
| AI of characters | The world, navigation |
| Interfaces of games | The renderer, input actions, uwui |
| Destruction | Physics, the world, navigation |
| Water | Physics, the world; the renderer for its image alone |
| Weather | The world and its hour; the surface's layers and the renderer for its image alone |
| Dialogue and quests | The world, serialization |
| Plugins, the C ABI, scripting | Reflection, boundaries of modules that stay stable |
| Visual scripting | Scripting, reflection, undo and redo |
| Material graph | The renderer, reflection, uwui |
| Procedural generation | The world, assets, the task pool |
| Streaming | The world, assets, the task pool, the profiler |
| Networking | Reflection, serialization, the world, running without a window |

## Release map

| Version | Stage | Content |
|---|---|---|
| 0.7 | 6c | Editor: its last milestones beside Stage 7, those with panels once it is ported to uwui, after Pluto (ADR-0399) |
| — | 6d | uwui leaves the engine, released with 0.7 (ADR-0194) |
| — | — | uwui's stages, to its 1.0, in its repository, beside the engine's (ADR-0345) |
| — | 6e | The market measured, no release of its own (ADR-0220) |
| 0.8 | 7 | Runtime systems |
| — | 7b | A free demo in 2D, released with 0.9 (ADR-0346) |
| 0.9 | 8 | Plugins, scripting |
| 0.10 | 9a | Production renderer |
| 0.11 | 9b | Content production |
| — | 9c | What the native GPU backends open, released with 0.12 |
| 0.12 | 10a | Large worlds |
| 0.13 | 10b | Networking |
| 0.14 | 11 | Usable by external projects |
| 1.0 | 11 | Stable API and SDK |
