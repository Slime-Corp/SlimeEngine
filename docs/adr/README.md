# Architecture Decision Records

An Architecture Decision Record (ADR) is a short document that records one decision about the
engine's architecture, rules or process: the context that made it necessary, what was decided,
which alternatives were rejected and why, and what the decision costs. ADRs are the project's
memory of *why* things are the way they are. [ADR-0001](0001-record-architecture-decisions.md)
explains why the project uses them.

## When to write one

Write an ADR when a decision:

- shapes how crates depend on each other, or what a crate is responsible for;
- sets a convention every contributor must follow (errors, logging, naming, `unsafe`, lints);
- adds a dependency that other code will be built around (small leaf dependencies are recorded
  in [`docs/dependencies.md`](../dependencies.md) instead);
- changes the roadmap: a stage is reshaped, merged, reordered or dropped;
- would be expensive or confusing to reverse without knowing why it was made.

Do not write one for choices that are local to a function or a module and cheap to change.

## Process

1. The person or agent who needs the decision describes 2 or 3 options, their trade-offs, a
   recommendation, and the cost of changing course later.
2. The project owner (the person who validates direction and architecture) decides.
3. The ADR is written in the same change that first applies the decision, so that it describes
   a decision that is actually in effect.
4. An accepted ADR is never edited to change its meaning. To change a decision, even in part,
   write a new ADR that supersedes it and states the whole rule then in force on its topic, so that
   one ADR is read for it: its status is `Accepted; supersedes NNNN`, the old one's
   `Superseded by NNNN` ([ADR-0281](0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md)). An ADR that adds a decision without
   changing one names the older in its context alone. A precision decided while a milestone runs
   goes in the milestone's plan, or in a new ADR, never into an older ADR's status. Fixing a typo,
   a broken link, or a factual error that leaves the decision unchanged is fine; the commit message
   says what was corrected.
   An ADR that holds several topics and changes on one of them alone is superseded in part: the new
   one states that topic's rule whole, `Accepted; supersedes in part NNNN (the topic)`, the old one
   `…; superseded in part by NNNN (the topic)`, and stays in force for the rest.
5. Older ADRs amend others, `Accepted; amends NNNN (what it changes)`, the way before ADR-0280.
   D1, before the move, consolidates every chain: one new ADR for each topic supersedes them,
   stating the rule whole. After it, a milestone that touches a topic still spread does the same.
6. The index below is written by `scripts/adr-index.py --write`, from each ADR's heading and
   status; `scripts/check.sh` checks it, and that a supersession is named on both sides.

## Format

File name: `NNNN-short-title.md`, numbered in order of acceptance, never reused.

```markdown
# NNNN. Title in the imperative or as a noun phrase

- Status: Accepted | Accepted; supersedes NNNN | Superseded by NNNN
- Date: YYYY-MM-DD

## Context

What problem forces a decision now, and what constraints apply.

## Decision

What was decided, stated so that a reader can check whether the code follows it.

## Alternatives considered

Each rejected option and the reason it was rejected.

## Consequences

What becomes easier, what becomes harder, the debt accepted, the compatibility it promises, and
the cost of migrating or reversing it later.

## Validation and reconsideration

The change and failure scenarios that bore on it, each fact marked measured, reviewed or assumed;
what would justify proposing a new decision to the owner. Omitted when nothing applies.
```

Keep ADRs short. If a decision needs a long explanation, the explanation probably belongs in
[`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) or in the rustdoc of the code it governs, with
the ADR linking to it.

## Index

| ADR | Title | Rules | Status |
|---|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions |  | Accepted |
| [0002](0002-amend-roadmap-stages-0-to-3.md) | Amend the roadmap for Stages 0 to 3 |  | Accepted; amended by 0014 |
| [0003](0003-toolchain-edition-and-msrv.md) | Pin the toolchain in one file, use edition 2024, set the MSRV to the pinned version |  | Accepted |
| [0004](0004-workspace-layout-and-crate-naming.md) | Workspace layout and crate naming |  | Accepted; amended by 0014, 0055, 0104 and 0178 |
| [0005](0005-lints-and-unsafe-policy.md) | Lints and `unsafe` policy |  | Accepted; amended by 0186 |
| [0006](0006-dependency-policy.md) | Dependency policy |  | Accepted; amended by 0023, 0031, 0133, 0182, 0214 and 0219 |
| [0007](0007-documentation-tooling-and-ci.md) | Documentation tooling and continuous integration |  | Accepted; amended by 0015, 0123 and 0188 |
| [0008](0008-errors-logging-and-assertions.md) | Errors, logging and assertions |  | Superseded by 0282; amended by 0019 and 0085 |
| [0009](0009-frame-timing.md) | Frame timing |  | Accepted; amended by 0107 and 0227 |
| [0010](0010-main-loop-ownership.md) | Main loop ownership and the application API |  | Accepted; amended by 0020 and 0107 |
| [0011](0011-windowing-with-winit.md) | Windowing and input with winit, behind `slime-platform` |  | Accepted; amended by 0020 and 0181 |
| [0012](0012-clean-shutdown-on-termination-signals.md) | Clean shutdown on termination signals |  | Accepted |
| [0013](0013-windowed-smoke-test-in-weston.md) | Windowed smoke test in a headless Weston compositor |  | Accepted; superseded in part by 0321; amended by 0020 and 0024 |
| [0014](0014-amend-roadmap-for-stage-2-and-windows.md) | Amend the roadmap for Stage 2 and for Windows |  | Accepted; amends 0002 and 0004 |
| [0015](0015-platforms-and-ci.md) | Platforms and CI on Linux and Windows |  | Accepted; superseded in part by 0363; amends 0007; amended by 0173 |
| [0016](0016-gpu-layer-with-wgpu.md) | The GPU layer: wgpu behind `slime-gfx` |  | Accepted; superseded in part by 0338 and 0400; amended by 0022, 0025, 0031, 0036, 0044, 0098, 0114, 0244 and 0247 |
| [0017](0017-gpu-resource-types.md) | GPU resource types |  | Accepted; amended by 0026, 0033 and 0044 |
| [0018](0018-reference-image-tests.md) | Reference image tests |  | Accepted; amended by 0028 and 0030 |
| [0019](0019-default-log-filter.md) | Default log filter |  | Superseded by 0282; amends 0008 |
| [0020](0020-rendering-in-the-main-loop.md) | Rendering in the main loop, and application errors | [frames](../rules/engine/frames.md) | Accepted; amends 0010, 0011 and 0013; amended by 0021, 0022, 0025, 0043 and 0107 |
| [0021](0021-frame-pacing.md) | Frame pacing | [frames](../rules/engine/frames.md) | Accepted; amends 0020; amended by 0155, 0156, 0185, 0187 and 0271 |
| [0022](0022-losing-the-gpu-device.md) | Losing the GPU device |  | Accepted; amends 0016 and 0020; amended by 0025, 0044, 0075 and 0103 |
| [0023](0023-dependency-checks-for-the-supported-targets.md) | Check the dependencies of the supported targets only |  | Accepted; amends 0006 |
| [0024](0024-windowed-lifecycle-check-in-weston.md) | Windowed lifecycle check in the headless compositor |  | Accepted; superseded in part by 0321; amends 0013 |
| [0025](0025-giving-up-a-lost-surface.md) | Giving up a window's surface that is lost for good |  | Accepted; amends 0016, 0020 and 0022; amended by 0264 |
| [0026](0026-resource-binding-and-depth.md) | Resource binding and depth in `slime-gfx` |  | Accepted; amends 0017; amended by 0032, 0033, 0047, 0106, 0115 and 0117 |
| [0027](0027-the-render-crate.md) | The render crate, what it draws, and glam |  | Accepted; amended by 0034, 0035, 0037, 0038, 0039, 0040, 0041, 0047, 0048, 0111 and 0117 |
| [0028](0028-image-tests-tolerate-a-few-pixels.md) | Image tests tolerate a few differing pixels |  | Accepted; amends 0018; amended by 0030 |
| [0029](0029-temporary-gltf-loading.md) | Temporary glTF loading, in the examples |  | Superseded by 0069; amended by 0035 |
| [0030](0030-image-tests-strict-on-the-reference-driver.md) | Image tests: strict on the reference driver, loose on the others |  | Accepted; amends 0018 and 0028; amended by 0054 |
| [0031](0031-dev-overlay-with-egui.md) | The dev overlay with egui, and wgpu for the engine's tooling |  | Superseded by 0152 for the overlay, and 0181; amends 0006 and 0016; amended by 0052, 0105, 0132 and 0244 |
| [0032](0032-mipmaps-computed-at-texture-creation.md) | Mipmaps computed by the engine when a texture is created |  | Accepted; amends 0026; amended by 0039 and 0071 |
| [0033](0033-gpu-layer-for-multi-pass-rendering.md) | The GPU layer for multi-pass rendering |  | Accepted; amends 0017 and 0026; amended by 0038, 0039, 0041, 0047, 0059 and 0122 |
| [0034](0034-hdr-rendering-and-tone-mapping.md) | HDR rendering and tone mapping |  | Accepted; amends 0027; amended by 0035, 0037, 0039, 0040, 0041, 0051, 0127 and 0216 |
| [0035](0035-physically-based-materials.md) | Physically based materials |  | Accepted; amends 0027, 0029 and 0034; amended by 0037, 0039, 0069, 0111 and 0216 |
| [0036](0036-direct3d-12-shader-compiler.md) | The shader compiler of Direct3D 12 |  | Accepted; amends 0016; amended by 0066 |
| [0037](0037-lights-in-physical-units-and-pre-exposure.md) | Lights in physical units, and pre-exposure |  | Accepted; amends 0027, 0034 and 0035; amended by 0038, 0039, 0040 and 0042 |
| [0038](0038-shadow-mapping.md) | Shadow mapping |  | Accepted; amends 0027, 0033 and 0037; amended by 0039, 0041, 0047, 0049, 0050, 0061, 0063, 0064 and 0126 |
| [0039](0039-image-based-lighting-computed-on-the-cpu.md) | Image-based lighting computed on the CPU |  | Accepted; amends 0027, 0032, 0033, 0034, 0035, 0037 and 0038; amended by 0041 |
| [0040](0040-bloom.md) | Bloom |  | Accepted; amends 0027, 0034 and 0037; amended by 0041 |
| [0041](0041-render-graph.md) | The render graph |  | Accepted; amends 0027, 0033, 0034, 0038, 0039 and 0040; amended by 0111, 0115, 0126, 0129 and 0158 |
| [0042](0042-lights-beyond-the-most-drawn-and-checked-scene-values.md) | Lights beyond the most drawn, and checked scene values |  | Accepted; amends 0037; amended by 0102 and 0106 |
| [0043](0043-application-errors-during-a-run.md) | Application errors during a run |  | Accepted; amends 0020 |
| [0044](0044-running-out-of-gpu-memory.md) | Running out of GPU memory |  | Accepted; amends 0016, 0017 and 0022 |
| [0045](0045-one-linear-color-type.md) | One linear color type |  | Accepted; amended by 0079 and 0084 |
| [0046](0046-constructors-for-the-structs-a-game-fills-in.md) | Constructors for the structs a game fills in |  | Accepted |
| [0047](0047-reversed-depth-with-an-infinite-far-plane.md) | Reversed depth with an infinite far plane |  | Accepted; amends 0026, 0027, 0033 and 0038; amended by 0126 |
| [0048](0048-rendering-relative-to-the-camera.md) | Rendering relative to the camera |  | Accepted; amends 0027; amended by 0079 and 0126 |
| [0049](0049-instances-that-cast-no-shadow.md) | Instances that cast no shadow |  | Accepted; amends 0038; amended by 0050 |
| [0050](0050-a-shadow-region-that-follows-the-camera.md) | A shadow region that follows the camera |  | Accepted; amends 0038 and 0049; amended by 0063, 0064 and 0065 |
| [0051](0051-dithering-8-bit-outputs.md) | Dithering 8-bit outputs |  | Accepted; amends 0034 |
| [0052](0052-amend-roadmap-before-0-1.md) | Amend the roadmap before 0.1 |  | Accepted; amends 0031; amended by 0056, 0064, 0067, 0097, 0098 and 0132 |
| [0053](0053-one-home-per-fact.md) | One home per fact in the documentation |  | Accepted |
| [0054](0054-image-tests-allow-0-2-percent-on-other-drivers.md) | Image tests allow 0.2 % of the pixels to differ on other drivers |  | Accepted; amends 0030 |
| [0055](0055-games-in-the-workspace.md) | Games in the workspace |  | Accepted; amends 0004; amended by 0067 and 0110 |
| [0056](0056-stage-3d-anti-aliasing-and-spot-light-shadows.md) | Stage 3d: anti-aliasing and the shadows of spot lights |  | Accepted; amends 0052; amended by 0058, 0064 and 0127 |
| [0057](0057-what-the-first-game-asks-of-the-next-stages.md) | What the first game asks of the next stages |  | Accepted; superseded in part by 0367; amended by 0121 |
| [0058](0058-shadows-for-every-spot-light-in-one-atlas.md) | Shadows for every spot light, in one atlas |  | Accepted; amends 0056; amended by 0126 |
| [0059](0059-multisampling-in-the-gpu-layer.md) | Multisampling in the GPU layer |  | Accepted; amends 0033; amended by 0060 and 0115 |
| [0060](0060-resolving-the-samples-weighed-by-their-brightness.md) | Resolving the samples weighed by their brightness |  | Accepted; amends 0059 |
| [0061](0061-projecting-the-shadows-of-spot-lights.md) | Projecting the shadows of spot lights |  | Accepted; amends 0038; amended by 0062 and 0063 |
| [0062](0062-looking-spot-shadows-up-off-the-triangle.md) | Looking spot lights' shadows up off the triangle |  | Accepted; amends 0061; amended by 0063 and 0065 |
| [0063](0063-a-smoother-shadow-filter.md) | A smoother shadow filter |  | Accepted; amends 0038, 0050, 0061 and 0062; amended by 0064 |
| [0064](0064-cascaded-shadow-maps.md) | Cascaded shadow maps |  | Accepted; amends 0038, 0050, 0052, 0056 and 0063; amended by 0065 and 0126 |
| [0065](0065-reading-the-cascades.md) | Reading the cascades |  | Accepted; amends 0050, 0062 and 0064 |
| [0066](0066-shipping-dxc-beside-the-programs.md) | Shipping DXC beside the programs |  | Accepted; amends 0036 |
| [0067](0067-hunna-wood-replaces-nightwatch.md) | Hunna Wood replaces Nightwatch as the sample game |  | Accepted; amends 0052 and 0055; amended by 0219 |
| [0068](0068-stage-4-in-two-halves.md) | Stage 4 in two halves, and audio import at Stage 7 |  | Accepted; amended by 0078 |
| [0069](0069-the-asset-pipeline.md) | The asset pipeline: identity, cooking and what a game loads |  | Accepted; supersedes 0029; amends 0035; amended by 0080, 0102 and 0106 |
| [0070](0070-the-sample-games-source-assets.md) | The sample game's source assets: free, listed, mirrored |  | Accepted |
| [0071](0071-cooked-textures.md) | Cooked textures |  | Accepted; superseded in part by 0351; amends 0032; amended by 0102 and 0106 |
| [0072](0072-stage-4b-live-assets.md) | Stage 4b: live assets |  | Accepted; amended by 0078, 0103, 0107 and 0155 |
| [0073](0073-loading-scenes-in-the-background.md) | Loading scenes in the background |  | Accepted; amended by 0074, 0107, 0113 and 0128 |
| [0074](0074-uploading-textures-without-holding-up-frames.md) | Uploading textures without holding up frames |  | Accepted; amends 0073; amended by 0107 |
| [0075](0075-recovering-from-a-lost-gpu-device.md) | Recovering from a lost GPU device |  | Accepted; amends 0022; amended by 0103 |
| [0076](0076-hot-reload-of-cooked-data.md) | Hot reload of cooked data |  | Accepted; amended by 0084, 0102 and 0155 |
| [0077](0077-hot-reload-of-shaders.md) | Hot reload of shaders |  | Accepted; amended by 0104 |
| [0078](0078-stage-5-in-two-halves.md) | Stage 5 in two halves |  | Accepted; amends 0068 and 0072; amended by 0090 |
| [0079](0079-the-engines-own-world.md) | The engine's own world | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0367; amends 0045 and 0048; amended by 0087, 0107, 0108, 0109 and 0112 |
| [0080](0080-reflection-and-serialization.md) | Reflection and serialization |  | Accepted; superseded in part by 0368; amends 0069; amended by 0085, 0086, 0101, 0181, 0225 and 0241 |
| [0081](0081-stage-5a-the-world.md) | Stage 5a: the world | [save-files](../rules/engine/save-files.md) | Accepted; amended by 0109 and 0132 |
| [0082](0082-the-worlds-storage-and-handles.md) | The world's storage and handles |  | Accepted; superseded in part by 0365; amended by 0119 |
| [0083](0083-transforms-and-the-hierarchy.md) | Transforms and the hierarchy |  | Accepted; amended by 0087, 0106 and 0108 |
| [0084](0084-what-the-world-draws.md) | What the world draws |  | Accepted; superseded in part by 0367; amends 0045 and 0076; amended by 0106, 0111, 0113, 0120, 0126 and 0128 |
| [0085](0085-reflection.md) | Reflection |  | Accepted; amends 0008 and 0080; amended by 0086, 0087, 0101, 0108 and 0241 |
| [0086](0086-serialization.md) | Serialization |  | Accepted; amends 0080 and 0085; amended by 0087, 0091 and 0102 |
| [0087](0087-the-worlds-documents.md) | The world's documents | [save-files](../rules/engine/save-files.md), [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0368; amends 0079, 0083, 0085 and 0086; amended by 0088, 0089, 0092, 0093, 0101, 0108, 0112, 0124 and 0125 |
| [0088](0088-saving-and-resuming-a-run.md) | Saving and resuming a run | [save-files](../rules/engine/save-files.md) | Accepted; amends 0087; amended by 0101, 0108, 0112 and 0125 |
| [0089](0089-scenes-and-prefabs.md) | Scenes and prefabs | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0368; amends 0087; amended by 0101, 0112, 0134 and 0155 |
| [0090](0090-stage-5b-scenes-and-prefabs.md) | Stage 5b: scenes and prefabs |  | Accepted; amends 0078; amended by 0097, 0116 and 0131 |
| [0091](0091-scene-documents-and-placements.md) | Scene documents and placements |  | Accepted; superseded in part by 0362; amends 0086; amended by 0102, 0112 and 0155 |
| [0092](0092-a-world-written-back-as-a-scene.md) | A world written back as a scene | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0362; amends 0087; amended by 0101, 0108, 0109 and 0134 |
| [0093](0093-saves-and-hot-reload-with-placements.md) | Saves and hot reload with placements | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0368; amends 0087; amended by 0101, 0109, 0112 and 0125 |
| [0094](0094-the-binary-encoding-of-documents.md) | The binary encoding of documents |  | Accepted; superseded in part by 0368 |
| [0095](0095-cooked-scene-files.md) | Cooked scene files |  | Accepted |
| [0096](0096-the-files-the-engine-reads.md) | The files the engine reads: what they may hold, and what the engine promises |  | Accepted; amended by 0122 and 0176 |
| [0097](0097-an-audit-pass-and-a-foundations-pass-before-stage-6.md) | An audit pass and a foundations pass before Stage 6, and the roadmap after them |  | Accepted; amends 0052 and 0090; amended by 0098, 0099, 0100, 0107, 0112, 0114, 0116, 0131 and 0177 |
| [0098](0098-the-games-the-engine-aims-at.md) | The games the engine aims at, and the roadmap they shape |  | Accepted; superseded in part by 0400; amends 0016, 0052 and 0097; amended by 0114, 0116, 0131, 0132, 0170, 0173, 0207, 0208, 0209, 0215, 0216, 0217 and 0220 |
| [0099](0099-ai-agents-drive-the-engine.md) | AI agents drive the engine through its own MCP server |  | Accepted; amends 0097; amended by 0122, 0209 and 0218 |
| [0100](0100-updates-of-shipped-games.md) | Updates of shipped games | [save-files](../rules/engine/save-files.md) | Accepted; superseded in part by 0368; amends 0097; amended by 0173 |
| [0101](0101-saves-and-identities-that-never-mislead.md) | Saves and identities that never mislead | [save-files](../rules/engine/save-files.md) | Accepted; superseded in part by 0368; amends 0080, 0085, 0087, 0088, 0089, 0092 and 0093; amended by 0109, 0112, 0124 and 0125 |
| [0102](0102-a-damaged-file-gives-an-error.md) | A damaged file gives an error, never a crash |  | Accepted; amends 0042, 0069, 0071, 0076, 0086 and 0091; amended by 0176 |
| [0103](0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md) | A lost GPU device is recovered wherever the loss is found |  | Accepted; amends 0022, 0072 and 0075 |
| [0104](0104-the-build-ci-and-measurements.md) | The build, CI and measurements |  | Accepted; superseded in part by 0385; amends 0004 and 0077; amended by 0114, 0123, 0144, 0175, 0186, 0189, 0221 and 0228 |
| [0105](0105-egui-fonts-ship-with-the-dev-overlay.md) | egui's fonts ship with the dev overlay |  | Superseded by 0152; amends 0031; amended by 0132 |
| [0106](0106-the-measured-quick-wins.md) | The measured quick wins |  | Accepted; amends 0026, 0042, 0069, 0071, 0083 and 0084; amended by 0117 and 0126 |
| [0107](0107-the-execution-model.md) | The execution model |  | Accepted; superseded in part by 0364; amends 0009, 0010, 0020, 0072, 0073, 0074, 0079 and 0097; amended by 0118, 0121, 0208, 0217 and 0227 |
| [0108](0108-what-the-world-knows-of-its-changes.md) | What the world knows of its changes | [saves](../rules/engine/saves.md) | Accepted; amends 0079, 0083, 0085, 0087, 0088 and 0092; amended by 0119, 0124 and 0167 |
| [0109](0109-stable-references-and-undo.md) | Stable references and undo |  | Accepted; amends 0079, 0081, 0092, 0093 and 0101; amended by 0116, 0124, 0134 and 0217 |
| [0110](0110-how-the-editor-runs-a-games-code.md) | How the editor runs a game's code |  | Accepted; amends 0055; amended by 0116, 0121, 0122, 0134, 0155, 0175 and 0246 |
| [0111](0111-the-frame-contract.md) | The frame contract |  | Accepted; amends 0027, 0035, 0041 and 0084; amended by 0115, 0120, 0126, 0127 and 0129 |
| [0112](0112-levels-saves-and-worlds-for-open-worlds.md) | Levels, saves and worlds for open worlds | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0362; amends 0079, 0087, 0088, 0089, 0091, 0093, 0097 and 0101; amended by 0125, 0155 and 0217 |
| [0113](0113-asset-requests-residency-and-priorities.md) | Asset requests, residency and priorities |  | Accepted; amends 0073 and 0084; amended by 0120 and 0128 |
| [0114](0114-hardware-tiers-and-the-gpus-limits.md) | Hardware tiers and the GPU's limits |  | Accepted; superseded in part by 0335; amends 0016, 0097, 0098 and 0104; amended by 0120, 0138, 0175, 0208, 0215, 0216 and 0245 |
| [0115](0115-what-the-gpu-layer-gives-the-editor.md) | What the GPU layer gives the editor |  | Accepted; amends 0026, 0041, 0059 and 0111; amended by 0117, 0129, 0130, 0132, 0159 and 0216 |
| [0116](0116-stage-6-in-two-halves.md) | Stage 6 in two halves |  | Accepted; amends 0090, 0097, 0098, 0109 and 0110; amended by 0124, 0126 and 0131 |
| [0117](0117-frustum-culling-and-instancing.md) | Frustum culling and instancing |  | Accepted; amends 0026, 0027, 0106 and 0115; amended by 0128 and 0138 |
| [0118](0118-the-task-pool-and-the-copies-to-the-gpu.md) | The task pool and the copies to the GPU |  | Accepted; superseded in part by 0365; amends 0107 |
| [0119](0119-the-worlds-ticks-blocks-and-log.md) | The world's ticks, blocks and log |  | Accepted; superseded in part by 0365; amends 0082 and 0108 |
| [0120](0120-a-frame-that-owns-what-it-draws.md) | A frame that owns what it draws |  | Accepted; amends 0084, 0111, 0113 and 0114; amended by 0121 |
| [0121](0121-a-game-as-a-simulation-and-a-presentation.md) | A game as a simulation and a presentation |  | Accepted; superseded in part by 0364, 0368 and 0378; amends 0057, 0107, 0110 and 0120; amended by 0122, 0134, 0135 and 0155 |
| [0122](0122-the-development-channel.md) | The development channel and the MCP server |  | Accepted; superseded in part by 0321 and 0364; amends 0033, 0096, 0099, 0110 and 0121; amended by 0125, 0126, 0127, 0128, 0130, 0134, 0135, 0143, 0146, 0155, 0209, 0218, 0246 and 0250 |
| [0123](0123-the-linux-checks-in-two-jobs.md) | The Linux checks in two jobs |  | Accepted; superseded in part by 0321; amends 0007 and 0104; amended by 0155, 0175 and 0228 |
| [0124](0124-driven-components-keys-and-created-entities-in-levels.md) | Driven components, start keys and created entities written into levels | [saves](../rules/engine/saves.md) | Accepted; amends 0087, 0101, 0108, 0109 and 0116; amended by 0125 |
| [0125](0125-saves-per-scene.md) | Saves per scene, scenes unloaded and adoption | [saves](../rules/engine/saves.md) | Accepted; superseded in part by 0364; amends 0087, 0088, 0093, 0101, 0112, 0122 and 0124 |
| [0126](0126-views-apart-from-the-renderer.md) | Views apart from the renderer |  | Accepted; amends 0038, 0041, 0047, 0048, 0058, 0064, 0084, 0106, 0111, 0116 and 0122; amended by 0127 |
| [0127](0127-the-settings-of-a-view.md) | The settings of a view |  | Accepted; amends 0034, 0056, 0111, 0122 and 0126; amended by 0128, 0158 and 0159 |
| [0128](0128-asset-requests.md) | Asset requests |  | Accepted; amends 0073, 0084, 0113, 0117, 0122 and 0127 |
| [0129](0129-drawing-for-the-editor.md) | Drawing for the editor |  | Accepted; amends 0041, 0111 and 0115; amended by 0159 and 0161 |
| [0130](0130-picking.md) | Picking |  | Accepted; amends 0115 and 0122 |
| [0131](0131-stage-6b-and-stage-6c.md) | Stage 6b, the engine's interface, and Stage 6c, the editor |  | Accepted; amends 0090, 0097, 0098 and 0116; amended by 0134, 0137, 0140, 0142, 0145, 0148, 0149, 0152 and 0155 |
| [0132](0132-the-engines-ui-framework.md) | The engine's UI framework |  | Accepted; amends 0031, 0052, 0081, 0098, 0105 and 0115; amended by 0137, 0140, 0143, 0145, 0146, 0148, 0149, 0170 and 0225 |
| [0133](0133-font-files-under-the-open-font-license.md) | Font files under the SIL Open Font License |  | Accepted; amends 0006; amended by 0139 |
| [0134](0134-the-editors-core.md) | The editor's core |  | Accepted; amends 0089, 0092, 0109, 0110, 0121, 0122 and 0131; amended by 0135 and 0155 |
| [0135](0135-the-editors-program.md) | The editor's program |  | Accepted; superseded in part by 0378; amends 0121, 0122 and 0134; amended by 0156 and 0161 |
| [0136](0136-the-interfaces-text.md) | The interface's text |  | Accepted |
| [0137](0137-the-canvas.md) | The canvas |  | Accepted; superseded in part by 0328; amends 0131 and 0132; amended by 0152, 0175, 0234, 0243 and 0245 |
| [0138](0138-the-high-tier-at-3840-2160.md) | The high tier at 3840 × 2160 |  | Accepted; amends 0114 and 0117; amended by 0175 |
| [0139](0139-text-drawn-and-the-display-list.md) | Text drawn, and the display list |  | Accepted; amends 0133 |
| [0140](0140-the-tree-of-elements.md) | The tree of elements | [layers](../rules/uwui/layers.md) | Accepted; superseded in part by 0401 and 0402; amends 0131 and 0132; amended by 0141, 0143, 0146, 0175 and 0268 |
| [0141](0141-style-sheets-and-themes.md) | Style sheets and themes |  | Accepted; amends 0140; amended by 0149, 0181, 0222, 0223, 0225, 0229, 0230, 0231 and 0241 |
| [0142](0142-input-and-focus.md) | Input and focus | [layers](../rules/uwui/layers.md) | Accepted; superseded in part by 0404; amends 0131; amended by 0145, 0150, 0152, 0153, 0154, 0160, 0241 and 0268 |
| [0143](0143-what-agents-see-of-the-interface.md) | What agents see of the interface |  | Accepted; amends 0122, 0132 and 0140; amended by 0146, 0156, 0259 and 0260 |
| [0144](0144-the-cooked-zones-key-in-ci.md) | The cooked zone's key in CI |  | Accepted; amends 0104 |
| [0145](0145-text-edited.md) | Text edited |  | Accepted; superseded in part by 0387 and 0402; amends 0131, 0132 and 0142 |
| [0146](0146-screen-readers.md) | Screen readers |  | Accepted; amends 0122, 0132, 0140 and 0143; amended by 0147, 0181 and 0397 |
| [0147](0147-the-screen-readers-check-in-ci.md) | The screen readers' check in CI |  | Accepted; amends 0146 |
| [0148](0148-widgets.md) | Widgets |  | Accepted; superseded in part by 0401; amends 0131 and 0132; amended by 0149 |
| [0149](0149-the-looks-foundations.md) | The look's foundations |  | Accepted; amends 0131, 0132, 0141 and 0148; amended by 0151, 0170, 0223, 0226, 0227 and 0237 |
| [0150](0150-layers.md) | Layers | [layers](../rules/uwui/layers.md) | Accepted; superseded in part by 0404; amends 0142; amended by 0154, 0157 and 0174 |
| [0151](0151-rich-widgets.md) | Rich widgets |  | Accepted; amends 0149 |
| [0152](0152-the-dev-overlay-on-the-engines-interface.md) | The dev overlay on the engine's interface |  | Accepted; supersedes 0031 and 0105; amends 0131, 0137 and 0142; amended by 0153 |
| [0153](0153-tab-and-f6-in-a-games-interface.md) | Tab and F6 in a game's interface |  | Accepted; amends 0142 and 0152; amended by 0172 |
| [0154](0154-floating-panels-and-held-keys.md) | Floating panels and held keys | [layers](../rules/uwui/layers.md) | Accepted; amends 0142 and 0150 |
| [0155](0155-the-editors-design.md) | The editor's design |  | Accepted; superseded in part by 0362 and 0374; amends 0021, 0072, 0076, 0089, 0091, 0110, 0112, 0121, 0122, 0123, 0131 and 0134; amended by 0156, 0158, 0159, 0160, 0161, 0162, 0172, 0174, 0175, 0177 and 0228 |
| [0156](0156-the-editors-window-and-its-operations.md) | The editor's window and its operations | [frames](../rules/engine/frames.md) | Accepted; superseded in part by 0386; amends 0021, 0135, 0143 and 0155; amended by 0185 and 0267 |
| [0157](0157-dialogs-the-cursor-held-and-the-gpus-identity.md) | Dialogs, the cursor held and the GPU's identity | [layers](../rules/uwui/layers.md) | Accepted; amends 0150 |
| [0158](0158-the-viewport.md) | The viewport | [frames](../rules/engine/frames.md) | Accepted; amends 0041, 0127 and 0155; amended by 0159 and 0160 |
| [0159](0159-picking-and-the-selection.md) | Picking and the selection |  | Accepted; amends 0115, 0127, 0129, 0155 and 0158; amended by 0160 |
| [0160](0160-two-viewports-and-blenders-way.md) | Two viewports and Blender's way |  | Accepted; amends 0142, 0155, 0158 and 0159 |
| [0161](0161-the-open-step-and-the-handles.md) | The open step and the handles |  | Accepted; amends 0129, 0135 and 0155; amended by 0250 |
| [0162](0162-creating-copying-and-arranging.md) | Creating, copying and arranging |  | Accepted; amends 0155 |
| [0163](0163-placing-prefabs-and-the-history-panel.md) | Placing prefabs and the history panel |  | Accepted |
| [0164](0164-play.md) | Play |  | Accepted; amended by 0254 |
| [0165](0165-editing-while-playing.md) | Editing while playing |  | Accepted; superseded in part by 0343 |
| [0166](0166-building-the-game-again.md) | Building the game again |  | Accepted |
| [0167](0167-the-hierarchy.md) | The hierarchy |  | Accepted; amends 0108 |
| [0168](0168-rearranging-the-hierarchy.md) | Rearranging the hierarchy |  | Accepted |
| [0169](0169-the-eye-and-the-lock.md) | The eye and the lock |  | Accepted |
| [0170](0170-applications-on-the-ui-framework.md) | Applications on the engine's UI framework |  | Accepted; amends 0098, 0132 and 0149; amended by 0171, 0173, 0178, 0181, 0190 and 0194 |
| [0171](0171-effects-of-the-interface.md) | Effects of the interface, at their lowest cost |  | Accepted; amends 0170; amended by 0190, 0194, 0227 and 0235 |
| [0172](0172-regions-of-tabs.md) | Regions of tabs |  | Accepted; superseded in part by 0374; amends 0153 and 0155 |
| [0173](0173-the-platforms-of-applications.md) | The platforms of applications |  | Accepted; superseded in part by 0400; amends 0015, 0098, 0100 and 0170; amended by 0181, 0190 and 0213 |
| [0174](0174-layouts-kept-floating-panels-and-closed-panels.md) | Layouts kept, floating panels and closed panels | [layers](../rules/uwui/layers.md) | Accepted; superseded in part by 0374; amends 0150 and 0155; amended by 0241 |
| [0175](0175-the-quality-bar.md) | The quality bar |  | Accepted; superseded in part by 0309; amends 0104, 0110, 0114, 0123, 0137, 0138, 0140 and 0155; amended by 0185, 0186, 0189, 0190, 0191, 0192, 0193 and 0215 |
| [0176](0176-fuzzing-and-crash-reports.md) | Fuzzing and crash reports |  | Accepted; amends 0096 and 0102; amended by 0215 |
| [0177](0177-audits-and-releases.md) | Audits and releases |  | Accepted; amends 0097 and 0155 |
| [0178](0178-two-pilots-and-the-frameworks-name.md) | Two pilots, and the framework's name |  | Accepted; amends 0004 and 0170; amended by 0179, 0180, 0181, 0194 and 0203 |
| [0179](0179-the-framework-named-uwui.md) | The framework named uwui |  | Accepted; amends 0178 |
| [0180](0180-one-canvas-and-the-frameworks-foundations.md) | One canvas, and the framework's foundations |  | Accepted; amends 0178; amended by 0181 |
| [0181](0181-uwuis-scope.md) | uwui's scope |  | Accepted; supersedes 0031; superseded in part by 0296, 0353 and 0400; amends 0011, 0080, 0141, 0146, 0170, 0173, 0178 and 0180; amended by 0182, 0190, 0194, 0197, 0198, 0203, 0213, 0223, 0225, 0226, 0227, 0233, 0236, 0241, 0243, 0244, 0248, 0270 and 0279 |
| [0182](0182-the-engine-under-mit-or-apache-2-0.md) | The engine under MIT OR Apache-2.0 |  | Superseded by 0214 for the engine; amends 0006 and 0181 |
| [0183](0183-uwuis-logo.md) | uwui's logo |  | Accepted |
| [0184](0184-the-engines-logo.md) | The engine's logo |  | Accepted |
| [0185](0185-rest-checked-in-ci.md) | Rest, checked in CI | [frames](../rules/engine/frames.md) | Accepted; superseded in part by 0321 and 0329; amends 0021, 0156 and 0175; amended by 0195 |
| [0186](0186-counters-and-ratios-in-ci.md) | Counters and ratios in CI |  | Accepted; amends 0005, 0104 and 0175; amended by 0189 |
| [0187](0187-a-hidden-window-at-rest.md) | A hidden window at rest | [frames](../rules/engine/frames.md) | Accepted; superseded in part by 0321 and 0344; amends 0021; amended by 0227, 0264, 0271 and 0397 |
| [0188](0188-a-light-check-for-documentation.md) | A light check for documentation |  | Accepted; amends 0007 |
| [0189](0189-first-measures-of-time.md) | First measures of time |  | Accepted; superseded in part by 0309 and 0337; amends 0104, 0175 and 0186; amended by 0191 and 0215 |
| [0190](0190-uwuis-requirements.md) | uwui's requirements |  | Accepted; superseded in part by 0345, 0353, 0354, 0355, 0356 and 0357; amends 0170, 0171, 0173, 0175 and 0181; amended by 0194, 0197, 0199, 0202, 0203, 0205, 0209, 0211, 0212, 0213, 0218, 0220, 0222, 0225, 0226, 0227, 0234 and 0235 |
| [0191](0191-input-in-sway-start-budgets-and-the-editors-rate.md) | Input given in sway, two budgets of a start, and the editor's rate | [frames](../rules/engine/frames.md) | Accepted; amends 0175 and 0189; amended by 0200 |
| [0192](0192-the-budget-of-a-cold-start.md) | The budget of a cold start |  | Accepted; amends 0175 |
| [0193](0193-first-measures-of-resources.md) | First measures of resources |  | Accepted; superseded in part by 0337; amends 0175 |
| [0194](0194-stage-6d-uwui-leaving-the-engine.md) | Stage 6d: uwui leaving the engine |  | Accepted; amends 0170, 0171, 0178, 0181 and 0190; amended by 0198, 0202, 0203, 0220 and 0276 |
| [0195](0195-a-series-of-headless-compositors.md) | A series of headless compositors |  | Accepted; superseded in part by 0337; amends 0185; amended by 0240 |
| [0196](0196-checks-by-hand-on-macos.md) | Checks by hand on macOS |  | Accepted; amended by 0213 and 0233 |
| [0197](0197-uwuis-repository-public-from-now.md) | uwui's repository, public from now |  | Accepted; superseded in part by 0353; amends 0181 and 0190 |
| [0198](0198-screens-of-reference-and-the-rivals-measured.md) | The screens of reference and the rivals measured |  | Accepted; amends 0181 and 0194; amended by 0199, 0200, 0201, 0203 and 0213 |
| [0199](0199-uwuis-targets-tools-and-references-narrowed.md) | uwui's targets, tools and references narrowed |  | Accepted; superseded in part by 0353 and 0393; amends 0190 and 0198; amended by 0202, 0203, 0213 and 0266 |
| [0200](0200-applications-measured-from-outside.md) | Applications measured from outside |  | Accepted; amends 0191 and 0198; amended by 0201 |
| [0201](0201-the-rivals-narrowed.md) | The rivals narrowed |  | Accepted; amends 0198 and 0200 |
| [0202](0202-how-m6d1-compares-ways-of-writing-an-application.md) | How M6d.1 compares ways of writing an application |  | Accepted; amends 0190, 0194 and 0199; amended by 0204, 0210 and 0212 |
| [0203](0203-pilots-replaced-pluto-and-a-daw.md) | uwui's pilots replaced: Pluto's client and a DAW |  | Accepted; amends 0178, 0181, 0190, 0194, 0198 and 0199; amended by 0206 |
| [0204](0204-signals-written-by-hand-for-the-prototypes.md) | Signals written by hand for M6d.1b's prototypes |  | Accepted; amends 0202 |
| [0205](0205-signals-change-uwuis-interface.md) | Signals change uwui's interface, and live values its drawing |  | Accepted; amends 0190; amended by 0206, 0210, 0211 and 0227 |
| [0206](0206-slatty-ported-again-the-daw-later.md) | Slatty ported again; the DAW later |  | Accepted; superseded in part by 0354; amends 0203 and 0205 |
| [0207](0207-what-slimeengine-is-to-become.md) | What SlimeEngine is to become | [save-files](../rules/engine/save-files.md) | Accepted; superseded in part by 0288 and 0346; amends 0098; amended by 0214, 0215, 0219 and 0220 |
| [0208](0208-the-engines-promises-and-systems.md) | The engine's promises and systems |  | Accepted; superseded in part by 0366; amends 0098, 0107 and 0114; amended by 0215, 0216 and 0217 |
| [0209](0209-platforms-the-editor-and-agents.md) | Platforms, the editor and agents |  | Accepted; superseded in part by 0343, 0347, 0354 and 0375; amends 0098, 0099, 0122 and 0190; amended by 0214, 0215, 0218, 0239 and 0269 |
| [0210](0210-signals-named-for-a-reload.md) | Signals named for a reload, through serde |  | Accepted; amends 0202 and 0205; amended by 0211, 0212 and 0225 |
| [0211](0211-the-executor-and-other-threads-through-channels.md) | The interface's executor, and other threads through channels |  | Accepted; amends 0190, 0205 and 0210; amended by 0227 |
| [0212](0212-a-functions-body-reloaded-through-subsecond-and-dx.md) | A function's body reloaded through subsecond and dx |  | Accepted; amends 0190, 0202 and 0210; amended by 0224 |
| [0213](0213-uwuis-reach-its-lead-its-themes-and-agents.md) | uwui's reach, its lead, its themes and agents |  | Accepted; superseded in part by 0353 and 0356; amends 0173, 0181, 0190, 0196, 0198 and 0199; amended by 0214, 0215, 0218, 0222, 0226, 0233 and 0236 |
| [0214](0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md) | The engine under a licence of its own, with a royalty |  | Accepted; supersedes 0182; superseded in part by 0321 and 0353; amends 0006, 0207, 0209 and 0213; amended by 0219 |
| [0215](0215-the-engine-measured-against-the-market.md) | The engine measured against the market |  | Accepted; superseded in part by 0356; amends 0098, 0114, 0175, 0176, 0189, 0207, 0208, 0209 and 0213; amended by 0226 |
| [0216](0216-light-geometry-and-the-gpus-floor.md) | Light, geometry and the GPU's floor |  | Accepted; superseded in part by 0400; amends 0034, 0035, 0098, 0114, 0115 and 0208 |
| [0217](0217-worlds-by-density-generated-and-destroyed.md) | Worlds by density, generated and destroyed |  | Accepted; superseded in part by 0364; amends 0098, 0107, 0109, 0112 and 0208; amended by 0239 |
| [0218](0218-one-core-for-agents-in-uwui.md) | One core for agents, in uwui |  | Accepted; superseded in part by 0293; amends 0099, 0122, 0190, 0209 and 0213; amended by 0246 and 0377 |
| [0219](0219-test-games-in-place-of-hunna-wood.md) | Test games in place of Hunna Wood |  | Accepted; superseded in part by 0346; amends 0006, 0067, 0207 and 0214 |
| [0220](0220-the-roadmap-reshaped-by-the-market.md) | The roadmap reshaped by the market |  | Accepted; superseded in part by 0345 and 0356; amends 0098, 0190, 0194 and 0207; amended by 0221, 0222, 0225, 0226, 0229, 0241 and 0242 |
| [0221](0221-compiling-within-its-budgets.md) | Compiling within its budgets |  | Accepted; amends 0104 and 0220 |
| [0222](0222-what-a-theme-is.md) | What a theme is: values, rules and parts written as data |  | Accepted; superseded in part by 0356, 0357 and 0401; amends 0141, 0190, 0213 and 0220; amended by 0225, 0226 and 0229 |
| [0223](0223-styles-written-in-code-through-tokens.md) | Styles written in code, through tokens, under the user's layer |  | Accepted; amends 0141, 0149 and 0181; amended by 0226, 0230, 0231, 0237 and 0238 |
| [0224](0224-a-files-change-reaches-the-application-through-the-development-tool.md) | A file's change reaches the application through the development tool |  | Accepted; amends 0212 |
| [0225](0225-layouts-written-in-kdl-reached-from-code-by-their-names.md) | Layouts written in KDL, reached from code by their names |  | Accepted; superseded in part by 0357; amends 0080, 0132, 0141, 0181, 0190, 0210, 0220 and 0222; amended by 0226 and 0241 |
| [0226](0226-an-application-started-in-one-call-each-root-given-its-look.md) | An application started in one call, each root given its look |  | Accepted; superseded in part by 0356 and 0408; amends 0149, 0181, 0190, 0213, 0215, 0220, 0222, 0223 and 0225; amended by 0231, 0237 and 0248 |
| [0227](0227-the-time-that-motion-reads.md) | The time that motion reads | [frames](../rules/engine/frames.md) | Accepted; amends 0009, 0107, 0149, 0171, 0181, 0187, 0190, 0205 and 0211; amended by 0248, 0251, 0270, 0271 and 0397 |
| [0228](0228-ci-split-again-each-job-within-20-minutes.md) | CI split again, each job within 20 minutes |  | Accepted; amends 0104, 0123 and 0155; amended by 0327 |
| [0229](0229-styles-typed-as-declarations.md) | Styles typed as declarations, a rule's kind checked |  | Accepted; amends 0141, 0220 and 0222; amended by 0230, 0231, 0232, 0238 and 0241 |
| [0230](0230-the-cores-roles-and-each-kinds-defaults.md) | The core's roles, and each kind's defaults from its look |  | Accepted; amends 0141, 0223 and 0229; amended by 0238 |
| [0231](0231-an-elements-own-style-written-in-code.md) | An element's own style written in code, by declarations with states |  | Accepted; amends 0141, 0223, 0226 and 0229; amended by 0232, 0237 and 0238 |
| [0232](0232-transitions-read-the-derives-colours-and-share-what-they-show.md) | Transitions read the derive's colours and share what they show; M6d.2b2b cut in three |  | Accepted; amends 0229 and 0231; amended by 0237 and 0238 |
| [0233](0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md) | uwui's platforms: Apple's chips, iOS behind a project, and the televisions |  | Accepted; superseded in part by 0353; amends 0181, 0196 and 0213 |
| [0234](0234-uwuis-colour-model-before-its-api-is-stable.md) | uwui's colour model before its API is stable, HDR content after |  | Accepted; superseded in part by 0354; amends 0137 and 0190 |
| [0235](0235-content-from-outside-the-tree.md) | Content from outside the tree: the element is uwui's, the player the application's |  | Accepted; superseded in part by 0354; amends 0171 and 0190 |
| [0236](0236-one-trial-of-content-from-outside-for-aerith-and-magnolia.md) | One trial of content from outside, for Aerith and Magnolia |  | Accepted; superseded in part by 0354; amends 0181 and 0213 |
| [0237](0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md) | The user's layer: the size of text and less motion as preferences, density and contrast by names |  | Accepted; superseded in part by 0328; amends 0149, 0223, 0226, 0231 and 0232 |
| [0238](0238-tokens-typed-named-in-code-declared-by-each-crate.md) | Tokens: the themes' values named in code, typed by kind, declared by each crate |  | Accepted; superseded in part by 0374 and 0392; amends 0223, 0229, 0230, 0231 and 0232; amended by 0241 and 0242 |
| [0239](0239-content-made-outside-and-maps-in-the-editor.md) | What a game's content needs: importers, characters, large sources, and maps in the editor |  | Accepted; superseded in part by 0347; amends 0209 and 0217 |
| [0240](0240-the-series-input-its-table-and-its-jobs.md) | The series' input, its table and its jobs |  | Accepted; amends 0195 |
| [0241](0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md) | Every document of uwui in KDL, read by a reader of its own |  | Accepted; superseded in part by 0357; amends 0080, 0085, 0141, 0142, 0174, 0181, 0220, 0225, 0229 and 0238 |
| [0242](0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md) | The canvas moved in three steps, its prototype on wgpu's GL backend; tokens read when drawn at uwui's first stage |  | Accepted; amends 0220 and 0238; amended by 0244 |
| [0243](0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md) | The canvas reads its items by their index, from a storage buffer or a texture, and draws in passes |  | Accepted; superseded in part by 0328 and 0353; amends 0137 and 0181; amended by 0245 and 0247 |
| [0244](0244-the-engine-lends-its-device-through-a-guarded-door.md) | The engine lends its device to uwui through a guarded door, and draws uwui from `slime-app` |  | Accepted; superseded in part by 0400 and 0406; amends 0016, 0031, 0181 and 0242 |
| [0245](0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md) | The interface's GPU budget counts what it adds to the frame |  | Accepted; amends 0114, 0137 and 0243 |
| [0246](0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md) | One core for agents cut in five: a session without input or output, in JSON-RPC, versioned by family |  | Accepted; amends 0110, 0122 and 0218; amended by 0248, 0269, 0275 and 0278 |
| [0247](0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md) | The canvas tested on OpenGL ES through a feature of `uwui-render` alone |  | Accepted; superseded in part by 0353 and 0406; amends 0016 and 0243 |
| [0248](0248-the-hosts-api-cut-in-five-built-where-it-is-read.md) | The host's API cut in five: built where it is read, three channels and a waker, AccessKit's translation in a crate of its own |  | Accepted; amends 0181, 0226, 0227 and 0246; amended by 0249, 0253, 0255, 0261 and 0264 |
| [0249](0249-the-hosts-api-its-items-and-their-table.md) | The host's API: its items in three channels, and how each maps on five platforms |  | Accepted; superseded in part by 0315 and 0326; amends 0248; amended by 0251, 0253, 0255, 0256, 0261, 0264, 0268 and 0270 |
| [0250](0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md) | Requests in flight answered in any order, cancelled with an answer, bounded in the core; events by subscription; M6d.9a1b cut in three |  | Accepted; amends 0122 and 0161; amended by 0252, 0254, 0256, 0259, 0260 and 0265 |
| [0251](0251-the-engines-host-clock-and-its-times.md) | The engine's host clock and its times: rustix and windows-sys, the times given before each frame and event, the wake waiting for the executor |  | Accepted; amends 0227 and 0249; amended by 0253, 0258 and 0268 |
| [0252](0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md) | The channel's bounds of memory kept by its carrier until a second carrier; a place freed as its answer leaves; the budget measured by a run's frames |  | Accepted; amends 0250 |
| [0253](0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md) | Input as the host's events, answered at once, and each target's outputs: M6d.5c cut in three |  | Accepted; amends 0248, 0249 and 0251; amended by 0255, 0256 and 0257 |
| [0254](0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md) | Events declared in the welcome, replaced in the carrier, published at the frame's end; Play waits on one queue |  | Accepted; amends 0164 and 0250 |
| [0255](0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md) | The clipboard through the outputs, and the host's questions |  | Accepted; superseded in part by 0326, 0379 and 0389; amends 0248, 0249 and 0253; amended by 0256 |
| [0256](0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md) | Each root on its target, each target its input and outputs, the active target: M6d.5c3 cut in two | [layers](../rules/uwui/layers.md) | Accepted; superseded in part by 0324 and 0326; amends 0249, 0250, 0253 and 0255; amended by 0257, 0258, 0264 and 0268 |
| [0257](0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md) | Targets known from their first root; a root moved stands below its new target's modal root |  | Accepted; amends 0253 and 0256 |
| [0258](0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md) | Each target its frame and its time; a change asks for its target's frame |  | Accepted; amends 0251 and 0256; amended by 0268 |
| [0259](0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md) | The interface's family in `uwui-agent`, answered by `uwui`; an element's own style by a request of its own; M6d.9a1b3 cut in two |  | Accepted; amends 0143 and 0250 |
| [0260](0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md) | A long list read by pages: a cursor bound to its maker, pages bounded by time and bytes, long texts cut; M6d.9a1b3b cut in two |  | Accepted; amends 0143 and 0250; amended by 0263, 0265 and 0269 |
| [0261](0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md) | Each reader of meaning its changes, each target its tree; no number on a screen reader's action; M6d.5d cut in two |  | Accepted; superseded in part by 0312; amends 0248 and 0249; amended by 0262 and 0269 |
| [0262](0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md) | uwui-accesskit's API: one tree per window, the host's node made when needed |  | Accepted; amends 0261 |
| [0263](0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md) | The cursor of elements anchored on its next sibling; what a list may skip; the slots read |  | Accepted; amends 0260 |
| [0264](0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md) | The lifecycle before each target's size; a lost surface made again within a budget; M6d.5e cut in two | [frames](../rules/engine/frames.md) | Accepted; superseded in part by 0324 and 0326; amends 0025, 0187, 0248, 0249 and 0256; amended by 0268 |
| [0265](0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md) | The editor's journal read by pages: its number drawn by the journal, pages of whole entries in bytes, read on the editor's thread, bytes not UTF-8 replaced and marked |  | Accepted; amends 0250 and 0260; amended by 0267 and 0269 |
| [0266](0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md) | uwui targets the owner's shell, its lock and login screens, and what Yuna draws |  | Accepted; amends 0199 |
| [0267](0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md) | A page of the journal apart from the editor's one handler; a cut journal's start refused; a page's floor of 4 KiB |  | Accepted; amends 0156 and 0265 |
| [0268](0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md) | Each target its size from its host; a root fills it; stacked roots take where they act |  | Accepted; superseded in part by 0326; amends 0140, 0142, 0249, 0251, 0256, 0258 and 0264 |
| [0269](0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md) | uwui's MCP library reaches a program through its host's carrier; faults as tools' errors; changes followed by requests that wait; M6d.9a2 cut in three |  | Accepted; superseded in part by 0310 and 0314; amends 0209, 0246, 0260, 0261 and 0265; amended by 0272 and 0274 |
| [0270](0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md) | uwui's desktop host on a windowing layer of its own, its application's side, its crashes; M6d.7 cut in six |  | Accepted; superseded in part by 0315, 0324 and 0380; amends 0181, 0227 and 0249; amended by 0273, 0279 and 0306 |
| [0271](0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md) | Frames on the platform's signal, drawn just in time, none at rest | [frames](../rules/engine/frames.md) | Accepted; superseded in part by 0309 and 0317; amends 0021, 0187 and 0227 |
| [0272](0272-the-carriers-families-and-its-connections-state-join-it-at-their-first-reader.md) | A carrier's families served and its connection's state join it at their first reader |  | Accepted; amends 0269; amended by 0274 |
| [0273](0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md) | M6d.7a2 cut in three; Wayland's keyboard, cursor, scale and activation in the host |  | Accepted; amends 0270 |
| [0274](0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md) | The engine's families typed on the core's way; a family not served refused as it is sent; a tool's name taken twice an error; M6d.9a2b cut in two |  | Accepted; amends 0269 and 0272 |
| [0275](0275-a-familys-refusal-gives-the-version-that-the-program-serves.md) | A family's refusal gives the version that the program serves |  | Accepted; amends 0246; amended by 0278 |
| [0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md) | The engine follows uwui by one exact commit until its 1.0 |  | Accepted; superseded in part by 0296, 0353 and 0400; amends 0194; amended by 0277 |
| [0277](0277-the-engine-ported-to-uwui-at-the-end-of-each-of-uwuis-stages.md) | The engine ported to uwui at the end of each of uwui's stages |  | Superseded by 0301; amends 0276 |
| [0278](0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md) | Families versioned by major and minor, tools speaking several majors |  | Accepted; superseded in part by 0295; amends 0246 and 0275 |
| [0279](0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md) | One windowing layer: a seam in uwui's host now, the engine moved onto it at a port |  | Accepted; superseded in part by 0353; amends 0181 and 0270 |
| [0280](0280-a-changed-decision-written-whole-the-changelog-in-fragments.md) | A changed decision written whole, the changelog in fragments |  | Superseded by 0281 |
| [0281](0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md) | Decisions written whole, consolidated before the move; the changelog in fragments |  | Superseded by 0410; supersedes 0280 |
| [0282](0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md) | Errors, logging, assertions; uwui's public enumerations open to new cases |  | Accepted; supersedes 0008 and 0019 |
| [0283](0283-uwuis-widgets-and-a-programs-on-one-public-path.md) | uwui's widgets and a program's on one public path |  | Accepted; superseded in part by 0294 |
| [0284](0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md) | uwui's text a message or a literal from its authoring API; Fluent later |  | Accepted |
| [0285](0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md) | Every pointer named in the host's events; the tree following each with touch |  | Accepted |
| [0286](0286-every-document-of-uwui-versioned-as-dock-layouts-are.md) | Every document of uwui versioned, as dock layouts are |  | Accepted |
| [0287](0287-the-simulations-contract-designed-at-stage-7-its-questions-written-now.md) | The simulation's contract designed at Stage 7, its questions written now |  | Superseded by 0345 |
| [0288](0288-saves-migrated-from-their-layout-5-on.md) | Saves migrated from their layout 5 on | [save-files](../rules/engine/save-files.md) | Accepted; supersedes in part 0207 |
| [0289](0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md) | A private channel for vulnerabilities now, the rest when contributions open |  | Accepted; superseded in part by 0353 |
| [0290](0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md) | uwui's crates' names kept on crates.io once M6d.10 names them |  | Accepted |
| [0291](0291-a-panic-says-why-no-bare-unwrap-outside-tests.md) | A panic says why: no bare `unwrap` outside tests |  | Accepted |
| [0292](0292-a-quick-check-without-nix-when-contributions-open.md) | A quick check without Nix, when contributions open |  | Accepted; superseded in part by 0353 |
| [0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md) | Actions declared once in uwui's core; undo and the journal the program's |  | Accepted; supersedes in part 0218; superseded in part by 0382 |
| [0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) | The element's contract designed by E1, before M6d.10, on a prototype thrown away |  | Accepted; supersedes in part 0283; superseded in part by 0388 and 0390 |
| [0295](0295-each-familys-messages-described-and-held-to-its-version-from-m6d9a2c.md) | Each family's messages described and held to its version, from M6d.9a2c |  | Accepted; supersedes in part 0278; superseded in part by 0308 |
| [0296](0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md) | `slime-color` stays in the engine, uwui gets a colour of its own; `slime-input` leaves with uwui |  | Accepted; supersedes in part 0181 and 0276; superseded in part by 0407 |
| [0297](0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md) | One crate of safe files, and the editor's journal versioned, built by S1 | [save-files](../rules/engine/save-files.md) | Accepted |
| [0298](0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md) | A panic ends a run without `stop`: the same rule in both hosts |  | Accepted |
| [0299](0299-what-an-agent-reads-before-a-crate-the-crates-status-in-its-readme-alone.md) | What an agent reads before a crate; a crate's status in its README alone |  | Accepted |
| [0300](0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md) | M6d.10 cut in two: what the move needs before it, uwui's first stage planned after |  | Accepted; superseded in part by 0354 and 0390 |
| [0301](0301-the-engine-ported-at-the-end-of-each-of-uwuis-stages-its-wait-weighed-again-at-m6d10b.md) | The engine ported at the end of each of uwui's stages, its wait weighed again at M6d.10b |  | Superseded by 0345; supersedes 0277 |
| [0302](0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md) | M6d.7a2b cut in three; the platform layer runs the loop; Wayland's mouse and touch |  | Accepted |
| [0303](0303-s1-cut-in-three-safe-files-the-editors-journal-saves-migrated.md) | S1 cut in three: safe files, the editor's journal, saves migrated |  | Accepted |
| [0304](0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md) | Rust 1.100 in a milestone of its own after S1; new crate versions three days old |  | Accepted |
| [0305](0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md) | uwui's desktop host makes its device and its surface again; a program's images made again from their source |  | Accepted; superseded in part by 0409 |
| [0306](0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md) | uwui's crash reports: a marker held by a lock, the hours counted; a panic ends with 101 |  | Accepted; amends 0270 |
| [0307](0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md) | M6d.7a2c cut in two, the host measured first; the blank window on winit in a package of its own |  | Accepted; superseded in part by 0406 |
| [0308](0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md) | M6d.9a2c cut in four; each family's messages described in lines read from its types, a kept copy for each version |  | Accepted; supersedes in part 0295; superseded in part by 0314 |
| [0309](0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md) | Input to shown measured beside input to present; in motion, an input reaches the next image | [frames](../rules/engine/frames.md) | Accepted; supersedes in part 0175, 0189 and 0271; superseded in part by 0341 |
| [0310](0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md) | The journal's wait answered once the simulation ran, through a read of its own; its tool gives `end` |  | Accepted; supersedes in part 0269; superseded in part by 0378 |
| [0311](0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md) | M6d.7b cut in three, X11's window, frames and pointer first, on x11rb |  | Accepted |
| [0312](0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md) | Waits on elements kept by uwui; a reader for waits reads what a condition reads |  | Accepted; supersedes in part 0261; amended by 0314 |
| [0313](0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md) | X11's keyboard through XInput2 and libxkbcommon-x11, its cursor themed, its scale from Xft.dpi |  | Accepted |
| [0314](0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md) | M6d.9a2c4 cut in two; an interface's wait gives the elements seen as `after` |  | Accepted; supersedes in part 0269 and 0308; superseded in part by 0316; amends 0312 |
| [0315](0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md) | A resume told by the kernel's own notice, and given to the program as an action |  | Accepted; supersedes in part 0249 and 0270; superseded in part by 0320 |
| [0316](0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md) | The engine holds the interface's waits, checked where its presentation frames it |  | Accepted; supersedes in part 0314 |
| [0317](0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md) | M6d.7c cut in three; Windows on windows-sys, its frames on the display's vertical blank, Direct3D 12 by default |  | Accepted; supersedes in part 0271; superseded in part by 0320, 0325, 0341 and 0400 |
| [0318](0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md) | Windows' keys from their messages, AltGr neither Control nor Alt, touch and the pen through pointer messages |  | Accepted; superseded in part by 0325 and 0339 |
| [0319](0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md) | M6d.9a3a cut in two; a secret field drawn masked and read by no one, typing kept as the interface changes |  | Accepted; superseded in part by 0402 and 0403 |
| [0320](0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md) | M6d.7c3 cut in three; a Windows window held while hidden, its resume told at once, its session's end never held back |  | Accepted; supersedes in part 0315 and 0317; superseded in part by 0325 and 0341 |
| [0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md) | M6d.9a3a2 cut in five; agents attach through sockets and pipes, asked each time or granted, marked and named; the windowed checks in Yuna |  | Accepted; supersedes in part 0013, 0024, 0122, 0123, 0185, 0187 and 0214; superseded in part by 0337 and 0360; amended by 0333 |
| [0322](0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md) | A Windows window covered by others: Chromium's rule, borderless displays, a net while held |  | Accepted; superseded in part by 0325 |
| [0323](0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md) | A radar of what is new, read at each stage's audit and at most two months apart |  | Accepted |
| [0324](0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md) | Several windows: the run ends with the last, a signal asked once, targets removed; M6d.7e cut in three |  | Accepted; supersedes in part 0256, 0264 and 0270; superseded in part by 0326 and 0361 |
| [0325](0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md) | Several windows on Windows: the run's state apart, a window of messages, a signal per display |  | Accepted; supersedes in part 0317, 0318, 0320 and 0322 |
| [0326](0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md) | uwui's bar in a frame of its own, the kinds of a point; M6d.7e2 cut in three | [layers](../rules/uwui/layers.md) | Accepted; supersedes in part 0249, 0255, 0256, 0264, 0268 and 0324; superseded in part by 0328, 0334, 0337 and 0376 |
| [0327](0327-yunas-build-kept-in-cis-cache-an-exception-to-adr-0228.md) | Yuna's build kept in CI's cache, an exception to ADR-0228 |  | Accepted; amends 0228 |
| [0328](0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md) | The frame's shape decided by uwui, four rounded corners, a solid frame; M6d.7e2b cut in two |  | Accepted; supersedes in part 0137, 0237, 0243 and 0326; superseded in part by 0334 and 0337 |
| [0329](0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md) | The host's Windows job made reliable: a pool's release watched again, turns within a drag yield to input |  | Accepted; supersedes in part 0185 |
| [0330](0330-reflections-materials-models-motion-vectors-and-haptics-written-into-the-roadmap.md) | Reflections, materials' models, motion vectors and haptics written into the roadmap |  | Accepted |
| [0331](0331-local-play-2d-levels-cameras-video-and-what-a-shipped-game-needs-written-into-the-roadmap.md) | Local play, 2D levels, cameras, video and what a shipped game needs, written into the roadmap |  | Accepted |
| [0332](0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md) | The frame's shadow forced by a variable of the environment; its pixels read on Weston's screen |  | Accepted; superseded in part by 0337 |
| [0333](0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md) | M6d.9a3a2c2 cut in two; grants hashed by BLAKE3, kept in KDL; *Refuse* first; the person's actions the host's |  | Accepted; superseded in part by 0343 and 0360; amends 0321 |
| [0334](0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md) | Windows' bar in uwui's layout: DWM's frame kept, Windows' caption, the point asked of the host; M6d.7e2c cut in two |  | Accepted; supersedes in part 0326 and 0328; superseded in part by 0339 |
| [0335](0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md) | Budgets kept on the RX 6900 XT, checked on the measuring machine through ratios measured on the engine's own benchmarks |  | Accepted; supersedes in part 0114; superseded in part by 0358 |
| [0336](0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md) | M6d.9a3a2c2b: the person's roots drawn apart, one consent for both hosts, in the look's colors |  | Accepted; superseded in part by 0360 |
| [0337](0337-yuna-in-westons-place.md) | Yuna in Weston's place: a compositor of the series, and the one that starts and resources are measured in |  | Accepted; supersedes in part 0189, 0193, 0195, 0321, 0326, 0328 and 0332 |
| [0338](0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md) | M6d.7d cut in four; uwui's crates tested on a hosted Mac and compiled for macOS from Linux; the channel's sockets in the user's folder of caches |  | Accepted; supersedes in part 0016; superseded in part by 0342 and 0353 |
| [0339](0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md) | Windows' buttons' codes on uwui's bar, their messages told as the window's input; Snap Layouts checked on the hosted machine |  | Accepted; supersedes in part 0318 and 0334 |
| [0340](0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md) | The authors of an editor's steps, kept: the time a number, agents alone named in the panel, the log without values |  | Accepted; superseded in part by 0343 |
| [0341](0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md) | Windows' images' times from DXGI's statistics, borrowed from wgpu; frames just in time there asked for until measured on a graphics card |  | Accepted; supersedes in part 0309, 0317 and 0320 |
| [0342](0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md) | M6d.7d2 cut in two; uwui's layer on AppKit, through objc2; a window's size drawn within its change; macOS 15 at least, CI on macOS 26 |  | Accepted; supersedes in part 0338 |
| [0343](0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md) | M6d.9a3b cut in three; an agent looks or acts, the rest is the starting tool's; passes drawn from its token |  | Accepted; supersedes in part 0165, 0209, 0333 and 0340; superseded in part by 0360 and 0386 |
| [0344](0344-images-that-never-queue-up.md) | Images that never queue up: two at most for the GPU to finish, the wait in the loop | [frames](../rules/engine/frames.md) | Accepted; supersedes in part 0187 |
| [0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md) | The engine's runtime beside uwui's stages, its design and a trial first |  | Accepted; supersedes 0287 and 0301; supersedes in part 0190 and 0220; superseded in part by 0354, 0368, 0373 and 0399 |
| [0346](0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md) | Three games lead: realistic in two views, stylised action, 2D; a minute of play for the others |  | Accepted; supersedes in part 0207 and 0219 |
| [0347](0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md) | One performance system for every style: characters made in Blender, acted and retouched in the engine |  | Accepted; supersedes in part 0209 and 0239 |
| [0348](0348-the-engine-its-official-modules-and-the-game.md) | The engine, its official modules and the game |  | Accepted |
| [0349](0349-each-system-arrives-whole-its-format-its-preview-its-tools-for-agents-and-its-check.md) | Each system arrives whole: its format, its preview, its tools for agents and its check |  | Accepted |
| [0350](0350-what-the-genres-ask-written-into-the-roadmap.md) | What the genres ask, written into the roadmap |  | Accepted |
| [0351](0351-an-asset-kind-by-its-name-declared-by-its-importer.md) | An asset kind by its name, declared by its importer |  | Accepted; supersedes in part 0071 |
| [0352](0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md) | The needs that no stage served, found by the minutes of play |  | Accepted |
| [0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md) | uwui's 1.0 for the owner's projects, on Linux, Windows and Android phones; what waits, what is withdrawn |  | Accepted; supersedes in part 0181, 0190, 0197, 0199, 0213, 0214, 0233, 0243, 0247, 0276, 0279, 0289, 0292 and 0338; superseded in part by 0399 |
| [0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) | uwui's stages to its 1.0, each ended by a program; the core alone frozen |  | Accepted; supersedes in part 0190, 0206, 0209, 0234, 0235, 0236, 0300 and 0345; superseded in part by 0399 and 0407 |
| [0355](0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md) | A heavy component built by the program that asks it, on uwui's public contract |  | Accepted; supersedes in part 0190 |
| [0356](0356-one-base-look-in-uwui-every-other-look-its-programs.md) | One base look in uwui; every other look its program's |  | Accepted; supersedes in part 0190, 0213, 0215, 0220, 0222 and 0226 |
| [0357](0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md) | Screens written in Rust; in files for games' interfaces, from uwui's second stage |  | Accepted; supersedes in part 0190, 0222, 0225 and 0241 |
| [0358](0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md) | A calibration at `profile_peak`, each benchmark at the commit that recorded it |  | Accepted; supersedes in part 0335 |
| [0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md) | The contract between uwui and Yuna: the GPU lent, the images and the failures |  | Accepted; superseded in part by 0400 and 0405 |
| [0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md) | The person chooses *Look* or *Act*; a lowering kept with the grant, a detach for the run; the played game follows the editor |  | Accepted; supersedes in part 0321, 0333, 0336 and 0343; superseded in part by 0376 |
| [0361](0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md) | An application may stay open without a window on macOS alone; there, the usual menus and the system's own full screen |  | Accepted; supersedes in part 0324 |
| [0362](0362-levels-of-several-files.md) | Levels of several files, each entity in a block of its own |  | Accepted; supersedes in part 0091, 0092, 0112 and 0155 |
| [0363](0363-windows-checked-by-hand-on-hosted-machines.md) | Windows checked by hand on hosted machines |  | Accepted; supersedes in part 0015 |
| [0364](0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md) | The world changes in its steps, and by commands between two of them |  | Accepted; supersedes in part 0107, 0121, 0122, 0125 and 0217 |
| [0365](0365-systems-in-the-order-written-each-loop-on-every-core.md) | Systems in the order written, each one's loop on every core |  | Accepted; supersedes in part 0082, 0118 and 0119 |
| [0366](0366-the-same-bits-on-every-system-by-default.md) | The same bits on every system, by default |  | Accepted; supersedes in part 0208 |
| [0367](0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md) | The time of a game: its fast groups, one body's time, and what is drawn between two steps |  | Accepted; supersedes in part 0057, 0079 and 0084 |
| [0368](0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) | Going back, saves in parts, and what an update never breaks | [save-files](../rules/engine/save-files.md), [saves](../rules/engine/saves.md) | Accepted; supersedes in part 0080, 0087, 0089, 0093, 0094, 0100, 0101, 0121 and 0345 |
| [0369](0369-jolt-for-physics-behind-the-engines-own-layer.md) | Jolt for physics, behind the engine's own layer |  | Accepted |
| [0370](0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md) | A list of bones, a face's intents and controls, and the file of a performance |  | Accepted |
| [0371](0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md) | What the files of the runtime hold: units, names, surfaces, a character's recipe |  | Accepted |
| [0372](0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md) | The figures of physics, sound and animation, and of light games |  | Accepted |
| [0373](0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md) | Stage 7's order, its beginning cut, the rest when it starts |  | Accepted; supersedes in part 0345; superseded in part by 0378 |
| [0374](0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md) | The editor's look, Carbon; tiles that close and open, named layouts, the view's modes |  | Accepted; supersedes in part 0155, 0172, 0174 and 0238 |
| [0375](0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md) | Agents spoken to in the editor: five used as they are, any other by ACP; the engine's own later, in the same list |  | Accepted; supersedes in part 0209 |
| [0376](0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md) | One bar for the window and its program; the mark of agents folded in it |  | Accepted; supersedes in part 0326 and 0360 |
| [0377](0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md) | An agent proposes a step, shown on a copy of the world, kept whole by the person alone |  | Accepted; amends 0218 |
| [0378](0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md) | The simulation's host in a crate of its own, its queue bounded, an editor a trait apart |  | Accepted; supersedes in part 0121, 0135, 0310 and 0373; superseded in part by 0381 |
| [0379](0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md) | The clipboard always read through the system, its text carried within the loop |  | Accepted; supersedes in part 0255 |
| [0380](0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md) | M6d.8 cut by subject in five; the middle button's paste with the desktop's settings |  | Accepted; supersedes in part 0270 |
| [0381](0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md) | An input a named value placed in its step, a game's own commands, and the frame after a change | [frames](../rules/engine/frames.md) | Accepted; supersedes in part 0378 |
| [0382](0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md) | The declared action: a name, typed parameters, the person's by default, checked against three systems |  | Accepted; supersedes in part 0293; superseded in part by 0386 and 0403 |
| [0383](0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md) | A level of several files saved whole, through a record beside it |  | Accepted |
| [0384](0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md) | X11's clipboard: a copy at the person's time, a read at the server's |  | Accepted |
| [0385](0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md) | Debug builds with line tables only, a profile for the debugger |  | Accepted; supersedes in part 0104 |
| [0386](0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md) | Agents list and run the declared actions by a family of their own |  | Accepted; supersedes in part 0156, 0343 and 0382; superseded in part by 0403 |
| [0387](0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md) | Text input: one contract for every platform, a composition kept as its field is left |  | Accepted; supersedes in part 0145; superseded in part by 0402 |
| [0388](0388-e1-cut-in-three-centred-on-what-is-wrong-today-speed-measured-only.md) | E1 cut in three, centred on what is wrong or impossible today, speed measured only |  | Accepted; supersedes in part 0294 |
| [0389](0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md) | Windows' input methods through TSF on the `windows` crate, the host's word held while a method composes |  | Accepted; supersedes in part 0255 |
| [0390](0390-m6d10a-cut-in-two-what-e1-cannot-change-decided-beside-it-the-crates-names-after.md) | M6d.10a cut in two: what E1 cannot change decided beside it, the crates' names after |  | Accepted; supersedes in part 0294 and 0300 |
| [0391](0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md) | An ADR that moves to uwui keeps its number; uwui's own start at 5001 |  | Accepted; superseded in part by 0410 |
| [0392](0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md) | uwui's own colour: closed, each number named as the screen's or as light's |  | Accepted; supersedes in part 0238 |
| [0393](0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md) | uwui's platforms on a page of its own, where "available" names its test |  | Accepted; supersedes in part 0199 |
| [0394](0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md) | Each budget of the interface in the repository of the code that it judges |  | Accepted; superseded in part by 0400 |
| [0395](0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md) | The engine keeps its series of compositors, on its own copy of the tools |  | Accepted |
| [0396](0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md) | uwui's rules for agents its own and short, written as its code arrives |  | Accepted |
| [0397](0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md) | Screen readers in uwui's desktop host: AccessKit's adapters in the layer, always there |  | Accepted; amends 0146, 0187 and 0227 |
| [0398](0398-pluto-first-on-uwui-on-the-desktop-on-android-and-on-the-web-before-its-1-0.md) | Pluto first on uwui: on the desktop, on Android and on the web, before its 1.0 |  | Superseded by 0399 |
| [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) | Pluto on its three platforms before the engine's editor and Yuna move onto uwui |  | Accepted; supersedes 0398; supersedes in part 0345, 0353 and 0354; superseded in part by 0400 |
| [0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) | The GPU reached directly: uwui, then the engine, leave wgpu |  | Accepted; supersedes in part 0016, 0098, 0173, 0181, 0216, 0244, 0276, 0317, 0359, 0394 and 0399 |
| [0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md) | uwui's widgets composed, or one public trait; its own kinds on it; `Ui::build` closed at its first stage |  | Accepted; supersedes in part 0140, 0148 and 0222 |
| [0402](0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md) | An element kept by the key of what it shows; a person's text never lost |  | Accepted; supersedes in part 0140, 0145, 0319 and 0387 |
| [0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md) | Every change to an interface carries who caused it; what an agent may do |  | Accepted; supersedes in part 0319, 0382 and 0386 |
| [0404](0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md) | What a frame of uwui does again; its layers, seats, groups and elements in a text | [layers](../rules/uwui/layers.md) | Accepted; supersedes in part 0142 and 0150 |
| [0405](0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md) | What fails in uwui: a signal gone, a widget that panics, a `Ui` dropped whole |  | Accepted; supersedes in part 0359 |
| [0406](0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md) | wgpu out of uwui; the engine keeps the half that draws uwui with it |  | Accepted; supersedes in part 0244, 0247 and 0307 |
| [0407](0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md) | uwui's crates that leave, and their names; one crate of types below the core |  | Accepted; supersedes in part 0296 and 0354 |
| [0408](0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md) | `uwui` names the core that its 1.0 freezes; the facade is `uwui-app` |  | Accepted; supersedes in part 0226 |
| [0409](0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md) | A lost device that does not come back at once is waited for in uwui's desktop host |  | Accepted; supersedes in part 0305 |
| [0410](0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md) | The rules in force on pages, the reasons in the ADRs |  | Accepted; supersedes 0281; supersedes in part 0391 |
