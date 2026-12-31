# Materials: their kinds, the physically based one, the unlit one

Concerns: `crates/slime-render/src/material.rs`, `crates/slime-render/src/kind.rs`,
`crates/slime-render/src/shader.wgsl`, `crates/slime-render/src/unlit.wgsl`

How a surface looks: what a material holds, what of it can change while a game runs, and what a way of lighting a
surface must give. All of it is in the crate `slime-render`. How images are prepared for materials is on
[the asset pipeline's page](cooking.md).

## Kinds

- **A material is of one *kind*,** a way of lighting a surface, which the renderer knows by registration. The kind gives
  the shader, the materials' parameters and the passes that draw them: whether they cast shadows, whether they may
  blend. There are two today: physically based, and unlit. ([ADR-0111](../../adr/0111-the-frame-contract.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **Parameters are described by [reflection](reflection.md),** so that an editor can show and edit those of any kind
  with no code of its own for it. The kind converts them into what its shader reads, or refuses them.
  ([ADR-0111](../../adr/0111-the-frame-contract.md), [ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))
- **A kind is a trait inside `slime-render`,** `MaterialKind`. It stays private until Stage 9a sets what a kind gives
  the engine. ([ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))

## What a game may change while it runs

- **A material's values, never its textures.** Its colors, how metallic and how rough it is, the strength of its
  normals, occlusion and emission, and the cutoff of a mask change in place. Its textures, its alpha mode (opaque,
  masked or blended) and whether it is double-sided stay as made. ([ADR-0072](../../adr/0072-stage-4b-live-assets.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **One check for the values:** a change goes through the same ranges as the material's creation.
  ([ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))

## The physically based kind

- **It is glTF's metallic-roughness model,** field for field (`MaterialData`), shaded with the formulas of glTF 2.0's
  Appendix B as the Khronos glTF Sample Viewer computes them. ([ADR-0035](../../adr/0035-physically-based-materials.md))
- **A texture's format suits its slot:** an sRGB format for colors, the base color and the emission; one without sRGB
  encoding for data, the metallic-roughness, the normals and the occlusion. The other kind of format would be read
  wrong. From a game's code, it is a bug, and `Renderer::create_material` panics; from cooked data, it is an error.
  ([ADR-0035](../../adr/0035-physically-based-materials.md),
  [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **Only the x and y of a normal texture are read.** The shader rebuilds z, a normal being of length one, so that the
  cooker's textures of two channels serve. Never read its blue channel. ([ADR-0071](../../adr/0071-cooked-textures.md))
- **The renderer never computes tangents,** the directions that orient a normal texture. A mesh always brings one for
  each vertex, in glTF's convention; the cooker, or the code that makes the mesh, computes them.
  ([ADR-0035](../../adr/0035-physically-based-materials.md))
- **It refuses to blend** (`AlphaMode::Blend`), until transparent surfaces are sorted by depth.
  ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))

## The unlit kind

- **It shows its color as it is,** times its texture, of an sRGB format, whatever the light and the exposure: for an
  editor's icons and handles, and for stylized games. In the scene, the [tone curve](hdr-image.md) still applies to it,
  and changes it a little. ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **It casts no shadows.** ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **It alone may blend.** Blended surfaces are drawn after the scene's other surfaces and after the sky, which would
  cover them where nothing lies behind. They are laid over by their alpha, without writing their depth, in no particular
  order among themselves. ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))

## Which faces are drawn

- **Back faces are left out** (culled), unless the material is double-sided: they are then shaded with their normals
  turned round. ([ADR-0035](../../adr/0035-physically-based-materials.md))
- **An instance whose transform mirrors its mesh keeps its front faces,** as in glTF: nobody reverses a mesh's indices
  for it. One test, `is_mirrored`, decides the faces left out, the side of the normals and the direction of the normal
  texture. Its threshold keeps a mesh that its transform flattens from counting as mirrored by a rounding error.
  ([ADR-0035](../../adr/0035-physically-based-materials.md))

## Not built yet

- **A shader in three layers:** the surface, a material's; the model of light, physically based or a ramp for toon,
  which a game may write, as easily as a material and without changing the engine; and the gathering of light and of its
  visibility, the engine's, chosen for each [hardware tier](tiers.md). A system of shader modules joins them, a
  dependency put to the owner. The editor's views, and games' interfaces drawn with materials, will follow them. The
  layers are designed at [M7.5d](../../plan/m7.5d.md), before anything is skinned; that
  session cuts the milestones that build them. Until then, each kind is a whole shader file, and the physically based one
  gathers the light itself.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **The surface comes first (owner, 2026-12-30),** at [M7.5d1](../../plan/m7.5d1.md): *matters*, materials laid one over another on a surface, as metal, paint, rust and dust, each tiling, with masks that belong to
  one piece and cost little memory. [The test game](test-game-open-world-art.md) shares its matters between its pieces already, one on each surface, and waits for these layers to give each piece wear of its own. Refused: a set of textures for each piece, about 64 MiB at 4K (computed), of
  which the handheld tier's 4 GB hold 64.
- **These layers have a place for water, snow and dirt from the start (owner, 2026-12-30),** whose amount comes from the weather and the place: dry under an awning, wet beside it, puddles where the ground is low. The street tries it with a wet
  ground and puddles; the weather whole, snow and seasons come at [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012). Refused: matters made first, then taken up again for the rain.
- **What these layers must allow:** a surface with clear coat, anisotropy, sheen, transmission and thin film; and, from
  every layer, the position at the previous frame, for motion vectors. Stage 9a brings these surfaces.
  ([ADR-0330](../../adr/0330-reflections-materials-models-motion-vectors-and-haptics-written-into-the-roadmap.md))
- **Kinds of a game's own,** toon or painted, registered by the game, at
  [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010), whose method for many lights sets what a kind gives
  the engine. The material graph of [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011) makes kinds too.
  ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **Transparent surfaces sorted by depth,** physically based ones too, at Stage 9a.
  ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **Values set for each instance,** such as a tint, with Stage 9b's material graph. Until then, instances that differ
  need a material each. ([ADR-0057](../../adr/0057-what-the-first-game-asks-of-the-next-stages.md))

## See also

- [Light](lights.md): what reaches a surface, and what its occlusion texture darkens
- [Shadows](shadows.md): those of masked materials
- [What a change of file does to a running program](hot-reload.md): shaders and materials changed in a file
