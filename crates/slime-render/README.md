# slime-render

The renderer: draws meshes with their materials, seen from a camera, into render targets, through
the GPU layer (`slime-gfx`).

## Status

Partial (`docs/PLAN.md`). It draws instances of meshes from cameras in perspective or orthographic,
through views, several a frame, each into an output or a rectangle of it, each instance with a
material in glTF's metallic-roughness model, or unlit, its color shown as it is, lit by directional,
point and spot lights in physical units and by a procedural sky that surfaces reflect and that shows
behind them, with the shadows of
one directional light around each view's camera, drawn in four cascades, and of every spot light
that casts them. It draws in high dynamic range, then exposes the light, spreads a bloom around it,
tone maps it and dithers it into the output, and reports what each frame cost on the CPU and the
GPU. It smooths the edges of what it draws with four samples per pixel, or not, as each view
chooses, which also chooses the scale it renders at, a mode of debugging that shows normals,
shadows, the base color or the light alone, and whether it draws the shadows, the sky and the bloom; a view whose size changes makes
its targets again once the size holds still. It loads cooked scenes in the background, and again
when their cooked data changes, and keeps the meshes that a game draws by their asset IDs in a
cache, which requests of a priority ask for and their handles hold, within budgets of memory once
nothing holds them; a material's values change while a game runs, and so do the renderer's shaders.
It leaves out of each pass what that pass does not see, and draws the instances of one mesh
and one material together. It draws into a view what a client draws besides the scene, lines and
instances, as an editor's grid, icons and the box of what is selected, and an outline around
instances, dimmed where the scene hides them, as around what an editor selects; and says which
instance is drawn at each pixel of an area of a view, a frame or more later (picking). It blends unlit surfaces
over the others, without sorting them by depth, and does not yet blend physically based ones.

## Role

- Owns what drawing a scene needs beyond the GPU layer: the vertex layout and the shaders, the
  camera's matrices, the values the shaders read (per view, per material, per instance) and
  their layout, the high-dynamic-range and depth targets of each view, the buffers of the
  instances' values, and the buffers that its meshes' vertices and indices share. What views share
  is the renderer's, what each needs alone the view's
  ([ADR-0126](../../docs/adr/0126-views-apart-from-the-renderer.md)).
- Orders and records each view's passes with a render graph (`src/graph.rs`, private;
  `docs/adr/0041-render-graph.md`): each pass declares the targets it draws into and every one that
  its bind groups hold, the graph orders the passes by them, creates the targets that live for one frame at the
  size the view draws at, or a fraction of it, and records the passes in order, several
  to a submission. The graph is the renderer's own: games that draw with `slime-gfx` order their passes
  themselves.
- Is built on `slime-gfx`'s engine-owned types only: it does not use wgpu
  (`docs/adr/0027-the-render-crate.md`).
- Loads cooked scenes in the background, as background tasks of the engine's pool (`slime-tasks`),
  a few of the process's loads' tasks at once (`src/loads.rs`), which read one mesh or one texture
  each and write it into staging buffers through clones of the `Gpu`; the renderer's uploader
  (`slime_gfx::Uploader`) submits their copies, within a budget of bytes per frame
  (`docs/adr/0073-loading-scenes-in-the-background.md`, `docs/adr/0107-the-execution-model.md`,
  `docs/adr/0118-the-task-pool-and-the-copies-to-the-gpu.md`). It computes the sky's environment
  as frame tasks of the same pool.
- Draws what it is given: a flat list of instances that the application builds for each frame.
  It has no scene graph; `slime-world-render` builds such lists from a world
  (`docs/adr/0084-what-the-world-draws.md`).

## Entry points

Drawing a red triangle into an offscreen image:

```rust
use slime_color::LinearColor;
use slime_gfx::{Gpu, TextureFormat};
use slime_math::{DAffine3, DVec3, Vec3};
use slime_render::{
    Camera, DirectionalLight, Instance, Light, MaterialData, MeshData, RenderError, Renderer, Scene,
    ViewDraw,
};

use std::f32::consts::PI;

fn main() -> Result<(), RenderError> {
    let gpu = Gpu::new()?;
    let target = gpu.create_render_target("image", 64, 64, TextureFormat::Rgba8UnormSrgb)?;
    let mut renderer = Renderer::new(&gpu, target.format())?;
    let triangle = renderer.create_mesh(&gpu, "triangle", &MeshData {
        positions: vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 1.0], [1.0, 1.0], [0.5, 0.0]],
        // Along +X, where u grows.
        tangents: vec![[1.0, 0.0, 0.0, 1.0]; 3],
        indices: vec![0, 1, 2],
    })?;
    // The default material is a white matte dielectric.
    let red = renderer.create_material(
        &gpu,
        "red",
        &MaterialData { base_color: LinearColor::rgb(1.0, 0.0, 0.0), ..MaterialData::default() },
    )?;

    let camera = Camera { eye: DVec3::new(0.0, 0.0, 3.0), ..Camera::default() };
    // The sun of a clear day, 100 000 lux, shining straight at the triangle, which faces +Z, and no
    // environment (a black sky): the matte red surface reflects 0.97 / π of it in red and
    // 0.01 / π in green and blue, about 30 900 and 320 nits, which an exposure of π / 100 000
    // brings to 0.97 and 0.01.
    let sun = Light::Directional(DirectionalLight {
        direction: Vec3::new(0.0, 0.0, -1.0),
        color: LinearColor::WHITE,
        illuminance: 100_000.0,
        ..DirectionalLight::default()
    });
    let instances = vec![Instance::new(&triangle, &red, DAffine3::IDENTITY)];
    // A scene starts without lights, environment or bloom (which would spread a little of the
    // triangle's light around its edges); its fields are then set. It owns what it draws, its
    // instances holding clones of their meshes and materials.
    let mut scene = Scene::new(instances);
    scene.lights = vec![sun];
    scene.exposure = PI / 100_000.0;
    // A view keeps what drawing the camera's image needs from one frame to the next, its targets
    // made at the size of the first frame's.
    let mut view = renderer.create_view(&gpu, "image")?;
    renderer.render(&gpu, &scene, &mut [ViewDraw::new(&mut view, camera, &target)])?;
    let stats = view.stats();
    assert_eq!((stats.draw_calls, stats.instances, stats.triangles), (1, 1, 1));

    let image = gpu.read_render_target(&target)?;
    let center = (32 * 64 + 32) * 4;
    // Tone mapping compresses light towards 1 and turns it towards white: (0.97, 0.01, 0.01)
    // shows as about (240, 29, 29), not (255, 0, 0).
    let [red, green, blue] = [0, 1, 2].map(|channel| image.pixels[center + channel]);
    assert!(red.abs_diff(240) <= 1 && green.abs_diff(29) <= 1 && blue.abs_diff(29) <= 1);
    Ok(())
}
```

- `Renderer::new(gpu, format)` creates a renderer for output targets of one format: the window's
  for a windowed application (`Context::surface_format` in `slime-app`). It holds what every view
  shares: its pipelines, its meshes' pages (the buffers that its meshes share), its uploader and
  the shadow atlases.
- `Renderer::create_view(gpu, label)` creates a `View`, which a game keeps for each image that it
  draws, the player's, each half of a split screen, a map in a corner: its targets, at the size
  it draws (`View::render_size`), and the statistics of its last frame (`View::stats`). Its
  `ViewSettings` (`View::set_settings`) say how it draws: its render scale, its `AntiAliasing`, a
  `DebugMode`, and whether it draws the shadows, the sky and the bloom
  ([ADR-0127](../../docs/adr/0127-the-settings-of-a-view.md)); they are described by reflection,
  for the tools that change them. A new size takes its targets once it has held still for
  `RESIZE_DELAY`, which `View::resize_due` says to a program that draws the view only when
  something changes ([ADR-0158](../../docs/adr/0158-the-viewport.md)).
- `Renderer::set_shaders(gpu, &Shaders)` makes the renderer's pipelines again from other shaders,
  all or none, so that a game sees a shader change while it runs. `Shaders` holds the compiled
  ones; `ShaderSources`, their WGSL, the program's or that of the files, which
  `ShaderSources::compiled` compiles with the compiler that a development build gives it; and
  `ShaderWatch` tells a game when the files change ([hot reload](../../docs/rules/engine/hot-reload.md)).
- `Environment::new(gpu, &Sky)` computes, on the CPU, the `Environment` that lights a scene and
  shows behind it, which any renderer draws with: a procedural sky of a zenith, a horizon, a ground
  and an optional sun. It is slow: create one per sky, not per frame.
- `MeshData::cube()`, `MeshData::sphere(rings, segments)` and `MeshData::square()` make simple
  shapes in code, one metre across and centred on their origin, for an instance's transform to
  place and scale.
- `Renderer::create_mesh(gpu, label, &MeshData)` uploads a `Mesh`, into buffers that it shares with
  the renderer's other meshes; mesh data that cannot be drawn is returned as
  `RenderError::InvalidMesh`. `Renderer::create_material(gpu, label,
  &MaterialData)` creates a `Material` with glTF's metallic-roughness model, its textures given as
  `SampledTexture`s; values out of their ranges are returned as `RenderError::InvalidMaterial`.
  `Material::set_values(gpu, MaterialValues)` changes a material's values while a game runs, its
  textures staying as made, for a fire that flickers; `Material::values` reads them. Both are the
  physically based kind's: an unlit material's values are `UnlitValues`, which
  `Material::set_parameters` changes.
  `Renderer::create_unlit_material(gpu, label, &UnlitData)` creates an unlit `Material`, its color,
  times its texture, shown as it is whatever the light and the exposure, masked or blended
  (`AlphaMode::Blend`), casting no shadows
  ([ADR-0129](../../docs/adr/0129-drawing-for-the-editor.md)). `Mesh::bounds` gives a mesh's box.
  Meshes, materials and environments are shared by their clones.
- Each material is of a *kind*, a way of lighting a surface that the renderer knows by
  registration, which gives the shader of its passes, its materials' group and its parameters'
  type, and converts a material's parameters into what its shader reads: the physically based kind
  and the unlit one, until Stage 9a lets a game register its own (ADR-0111, ADR-0120, ADR-0129).
  `Material::kind` names it; `Material::parameters` and `Material::set_parameters` read and change
  its parameters through
  reflection, and `Renderer::describe_materials` registers their types, so that an editor shows
  those of any kind.
- `Renderer::create_texture(gpu, label, &CookedTexture)` uploads a texture cooked by the asset
  pipeline, read from a directory of cooked data with `slime_assets::CookedAssets::texture`: BC7,
  BC5 or 8-bit texels, every level as the cooker made it (ADR-0071). Normal textures are read by
  their x and y, z rebuilt, so that BC5 serves.
- `Renderer::load_scene_in_background(gpu, &CookedAssets, id)` starts loading a cooked scene onto
  the GPU, in the background, and returns a `SceneLoad` at once, which a game polls at each
  frame with `take` until it gives the scene, whole; `Renderer::load_scene` starts a load and waits
  for it. A load reads every mesh its nodes place, the materials they are drawn with and the
  textures those read, each once; its `LoadedScene` gives the `instances` to draw, the `lights` in
  world space, the box around them, its materials by their names (`material`), and the cooked
  scene itself, whose nodes carry their `extras` and their typed components (`SceneNode`). What
  cannot be loaded is a `SceneError`.
  `Renderer::reload_scene_in_background(gpu, &CookedAssets, id, &previous)` loads a scene again
  once its cooked data changed, keeping the meshes and textures of the scene loaded before whose
  cooked file did not change (ADR-0076).
- `AssetCache::new(&renderer, CookedAssets)` keeps the meshes that a game draws by their asset IDs,
  with the materials they are drawn with and the textures those read, so that a world names them by
  ID and holds no GPU object (ADR-0084). It keeps, from its creation, what its loads take of the
  renderer, and loads without it (ADR-0111). `request(gpu, ids, priority)` returns a `Request`
  whose meshes arrive together, and whose `AssetHandle`s hold each while they live; the meshes it
  neither holds nor loads start loading, as one batch in the background, at the rank of their
  `Priority` (ADR-0113, ADR-0128). `poll(gpu)`, at each frame, takes the batches that finished,
  gives each mesh that failed, stops the loads that nothing holds, and drops what nothing holds past
  its `Budgets`, which `budgets` and `set_budgets` read and change; a handle's `state` says whether
  its mesh loads, is ready, failed or is missing from the cooked data; `mesh(id)` gives a mesh and
  its material once held, `material(id)` a material,
  `loading` how many meshes are on their way, `report` a `CacheReport` of what it holds and loads.
  `reload(gpu, assets)` loads again what handles hold and changed in new cooked data, keeping the
  rest, and `reloading` says whether it is under way. After a lost device, `into_requests` gives
  its requests back, and `with_requests` makes the cache of the new renderer with them, the handles
  staying valid.
- `scene_lights(&CookedScene)` gives the lights that a cooked scene's nodes place, as a
  `LoadedScene` holds them, without loading the scene: a game knows its sun before its scene is
  loaded.
- `Scene::new(instances)` and `Instance::new(&mesh, &material, transform)` make what a
  frame draws, which owns it: an instance holds clones of its mesh and its material, counted
  references to the same GPU objects, and a scene its instances, lights and environment, so that one
  built on a thread is drawn on another (ADR-0111); their other fields, such as the scene's
  `lights`, `environment`, `exposure` and `bloom`, or whether an instance casts shadows, are set
  once they are made (ADR-0046).
- `Renderer::render(gpu, &scene, &mut [ViewDraw])` draws a scene through each view, in passes (the
  directional light's shadows, the spot lights' shadows, scene, sky, after the sky the blended
  surfaces and what a client draws in the scene, resolve, bloom, tone mapping, and over the image
  what a client draws over it), and keeps in each view its `RenderStats`: draw calls, instances,
  triangles, and the CPU and GPU time of its passes. A `ViewDraw` gives a view its camera, its
  target and, as a `Viewport`, the rectangle of the target that it draws into, the whole target by
  default, and, as `Drawings`, what a client draws into it besides the scene: in the scene, `Line`s,
  each a width in pixels wide, and instances, hidden by what is in front of them; over the image,
  over everything, instances of the unlit kind, with a depth of their own so that the nearer hides
  the farther, as an editor's handles do, then lines (ADR-0129,
  [ADR-0161](../../docs/adr/0161-the-open-step-and-the-handles.md)); and an `Outline` around
  instances named by their picking numbers, in one color where the scene shows them and another where it hides them, for which
  the frame resolves the scene's depth into one sample
  ([ADR-0159](../../docs/adr/0159-picking-and-the-selection.md)). `Line::grid` gives the lines of a grid on the ground, and
  `facing` the transform of a square that faces the camera, an icon's. Each pass leaves out the
  instances that it does not see (frustum culling), and draws those of one mesh and one material
  that one pipeline draws together, with one draw call (instancing).
- `View::pick(area)` asks which instance is drawn nearest at each pixel of an area of the view: the
  next frame draws each instance's `Instance::pick`, a number that the client gives it, and the
  returned `Pick` gives them (`Picked`) a frame or more later, never holding up a frame
  ([ADR-0130](../../docs/adr/0130-picking.md)). `Camera::ray` gives the ray through a point of a
  camera's image, which picking by the CPU casts.
- `Camera`: where a view sees the scene from, through a `Projection`, in perspective or
  orthographic, and the `ImagePart` of its image that it draws, the whole image or a part of it, for
  a split screen or a magnifier. `Light`: one of glTF's punctual lights, a `DirectionalLight`, of
  which the first that casts shadows casts the scene's through cascades, a `PointLight`, which casts
  none, or a `SpotLight`, every one of which may cast shadows into a tile of the spot lights' shadow
  atlas; a scene has at most `MAX_LIGHTS` of them drawn. `Light::check` says whether the renderer
  draws a light, by the rule of `slime_assets::SceneLight::check` for its values: `render` leaves
  out, with a warning, a light that it refuses, which a game's data may hold, and the shader bounds
  the light that each light gives a point.
- `RenderError`: an invalid mesh or material, or a failure of the GPU layer (`GfxError`): a shader
  or pipeline the driver rejects, memory that runs out, or a lost device.
- Its vectors, matrices and rotations are `slime-math`'s (`DVec3`, `DAffine3`, `Vec3`), on which a
  caller depends itself.

The documentation of each item holds its contracts: what it draws, its limits, its costs and its
errors.

## Conventions

- World space is right-handed with +Y up, as in glTF; the camera looks down its −Z axis; front
  faces wind counter-clockwise, and an instance that mirrors its mesh keeps its front faces.
- Distances are in metres, and light in physical units, as in glTF: lux, candelas, and nits for the
  light that surfaces reflect and emit and for the sky.
- Colors are `slime-color`'s `LinearColor`s, linear (ADR-0045). Light is not negative and may
  exceed 1 until it is tone mapped.
- Depth is reversed, from 1 at the near plane to 0 at infinity in perspective (ADR-0047), and to 0
  at the far plane of an orthographic camera.
- Tangents and normal textures follow glTF.
- Positions are world positions, as `f64`s (ADR-0079): the camera's, the lights' and the
  instances'; the renderer draws them relative to each view's camera, in `f64` until they reach the
  GPU as `f32`s (ADR-0048).

## Dependencies

- `slime-gfx`: the GPU objects, the render passes and the shaders compiled ahead. The tests alone
  depend on `slime-shader-compiler`.
- `slime-color`: `LinearColor`, the colors of materials, lights and skies.
- `slime-tasks`: the engine's task pool, which runs the loads and computes the sky's environment.
- `slime-reflect`: describes the parameters of each kind of material to an editor (ADR-0111), and
  a view's settings, its statistics and the asset cache's report to the tools that read and change
  them (ADR-0127, ADR-0128).
- `slime-assets`: the cooked data of the asset pipeline, which the renderer turns into its own GPU
  objects (ADR-0069).
- `slime-math`: vectors, matrices and quaternions.
- `thiserror`: derives `RenderError`'s `Display` and `Error` implementations.
- `tracing`: logging.

## Must not

- Use wgpu: it draws through `slime-gfx`'s types only.
- Depend on `slime-platform` or `slime-app`: it draws into any render target, with or without a
  window.
- Draw an interface, or depend on uwui: `uwui-render`'s canvas draws one over any render target
  ([ADR-0244](../../docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).
- Keep a scene between frames: it draws what it is given; what it keeps from one frame to the next
  is memory it reuses or a cache of what it is given
  ([ADR-0111](../../docs/adr/0111-the-frame-contract.md)).
