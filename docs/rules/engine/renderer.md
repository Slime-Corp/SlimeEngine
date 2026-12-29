# What the renderer draws: instances, culling, depth, projections

Concerns: `crates/slime-render`

What `slime-render`, the renderer, takes from a program, where it places it, and what it leaves undrawn. How a program
gives it a frame is on [the views' page](views.md); how it orders its work, on [the render graph's](render-graph.md).

An *instance* is one thing to draw: a mesh, its material and its place. A *pass* is one step of a frame's drawing: the
scene, the shadows, the sky.

## The crate

- **It draws the list that it is given:** a `Scene` holds a flat list of instances, made for each frame. The renderer
  knows neither the world nor a hierarchy; `slime-world-render` makes the list [from a world](world-draws.md).
  ([ADR-0027](../../adr/0027-the-render-crate.md), [ADR-0079](../../adr/0079-the-engines-own-world.md))
- **It keeps no scene.** What it keeps from one frame to the next is memory that it reuses, or a cache of what it is
  given; never a second model of the scene beside the world. ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **It uses the types of `slime-gfx`, never wgpu's,** and needs no window: it draws into any render target. `slime-app`
  does not depend on it; a program makes its renderer itself. ([ADR-0027](../../adr/0027-the-render-crate.md))
- **`slime-math` gives the vectors, matrices and quaternions,** in the API too. A crate, a game or a tool that names them
  depends on `slime-math` itself: no crate gives it again, so that a type has one path.
- **A camera that looks nowhere,** or whose projection has no size, draws no instance and no shadow of the
  sun: its matrices are not finite, and it stops no program, in a debug build either, where `slime-math` stops on what is not
  a direction. Checked by the tests of `camera.rs` and `shadow.rs`.
- **Data gives an error, a caller's bug a panic.** A mesh that cannot be drawn, which may come from a file, returns
  `RenderError::InvalidMesh`, and a failure of the GPU layer `RenderError::Gfx`. A misuse of the renderer, such as a
  target of another format than its own, panics. ([ADR-0027](../../adr/0027-the-render-crate.md))

## Space

- **World space is right-handed, +Y up,** as in glTF. A camera looks down its −Z axis; the front of a triangle is the
  side on which its corners turn counter-clockwise. ([ADR-0027](../../adr/0027-the-render-crate.md))
- **Positions are `f64`** in the renderer's API: the camera's, the lights' and the instances', whose whole transform is
  a `DAffine3`. Meshes and all that the GPU reads are `f32`. ([ADR-0079](../../adr/0079-the-engines-own-world.md),
  [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **Everything is drawn relative to the camera's eye,** each view's own. The processor subtracts the eye, in `f64`, from
  every position before it becomes an `f32`: those of the instances, of the point and spot lights, and of what the
  shadows are fitted to. Subtracted later, on the GPU, two large `f32`s would have lost their precision already: this
  way, a scene 10 km from the origin is drawn as exactly as at the origin.
  ([ADR-0048](../../adr/0048-rendering-relative-to-the-camera.md),
  [ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **A shader's positions are not the world's.** An effect that needs those, as fog by altitude, is given the eye and
  adds it back. ([ADR-0048](../../adr/0048-rendering-relative-to-the-camera.md))

## Depth and projections

- **Depth is reversed, everywhere:** 1 for the nearest, 0 for the farthest, for cameras and shadows alike. Depth targets
  are cleared to 0, and the greater depth is the nearer. In perspective, an `f32` then keeps the same relative precision
  near and far. ([ADR-0047](../../adr/0047-reversed-depth-with-an-infinite-far-plane.md))
- **A camera in perspective has no far plane:** distance hides nothing. Its near plane only hides what is nearer; moving
  it makes no depth finer. ([ADR-0047](../../adr/0047-reversed-depth-with-an-infinite-far-plane.md))
- **An orthographic camera,** as for a map, has a far plane, beyond which nothing is seen. Its depth falls evenly from 1
  at the near plane to 0 at the far one. It looks in one direction at every pixel: the sky and the reflections are those
  seen along it. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **A camera may draw a part of its image** (`Camera::part`), for a split screen of one camera or a magnifier. Parts
  drawn side by side make the whole image, and show the same shadows, which are fitted to the whole.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))

## What each pass draws

- **An instance out of sight is not drawn** (*culling*): the processor tests the box around each one, at each frame. A
  few that lie just outside the view's corners are kept; one that may be seen is never left out.
  ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **What the camera does not see still casts its shadow into the view:** the passes of the shadows have tests of their
  own. ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **One draw call for all the instances of one pipeline, material and mesh,** in each pass (*instancing*). For shadows,
  instances are grouped by mesh alone, since no material is read, but for masked materials, whose texture cuts holes in
  the shadow. ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **The order of the draws is the same at every frame and every run:** by pipeline, then material, then mesh, each as it
  first appears among all the scene's instances, seen or not, then in the scene's order. It never follows addresses in
  memory: of two surfaces at the same depth, which one shows would change.
  ([ADR-0106](../../adr/0106-the-measured-quick-wins.md), [ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **A surface laid on another has a depth of its own.** The order of the instances does not decide, alone, which of the
  two shows. ([ADR-0106](../../adr/0106-the-measured-quick-wins.md))
- **Meshes share buffers,** called *pages*, which never move nor grow: a mesh keeps its place for its life. A page is
  freed with its last mesh; until then, a mesh dropped frees no memory of the GPU.
  ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **Too many instances never stop a program.** Past as many as the GPU's largest storage buffer holds, the last ones
  drawn, in the scene's order, are left out of every pass, with a warning the first time.
  ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))

## Not built yet

- **Instances kept from one frame to the next, and culling on the GPU,** at Stage 9a. Until then, every instance of a
  scene costs the processor time at each frame, seen or not.
  ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))

## See also

- [Materials](materials.md), [light](lights.md) and [shadows](shadows.md)
- [From light to the image](hdr-image.md)
- [What `slime-gfx` gives](gpu-resources.md)
