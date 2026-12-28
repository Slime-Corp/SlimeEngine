# A frame that owns what it draws, its views and their settings

Concerns: `crates/slime-render/src/camera.rs`, `crates/slime-render/src/renderer.rs`, `crates/slime-world-render`

What a program hands the renderer at each frame, and through what it is seen. The crates are `slime-render` and
`slime-world-render`, the bridge that makes a frame from the world.

A *view* is what drawing one image needs from frame to frame: the player's image, one half of a split screen, a map in a
corner, the editor's viewport.

## The frame

- **A frame owns what it draws.** `Frame`, `Scene` and `Instance` borrow nothing and cross threads: an instance holds
  its mesh and its material as counted references. A frame made on one thread can be drawn on another, without the
  world. ([ADR-0111](../../adr/0111-the-frame-contract.md),
  [ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))
- **Two steps, apart.** *Extraction* makes the frame from the world, which it only reads; rendering draws that frame and
  reads no world. ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **The editor draws the world through `slime-world-render` alone,** never with instances that it makes by hand. Its
  icons and handles, which are not the world's, are [a client's drawings](render-graph.md).
  ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **Each light of a frame comes with its entity,** so that a game changes there what it shows of a light, a fire's
  flicker for one, without writing the world. ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))

## Views

- **One renderer, several views.** The renderer keeps what every view shares, such as its pipelines, its meshes and the
  images of the shadows. A view keeps the rest: its images, its buffers, its timers and its settings.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **The caller holds its views.** `Renderer::create_view` makes a `View`, and dropping it frees its memory. A program
  keeps one for each image that it draws, and for each size, from frame to frame: a view drawn at two sizes in turn
  stretches one of them. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md),
  [ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **The scene has no camera.** Its instances, lights, sky, exposure and bloom are the same in every view; the camera is
  given with each view, at each frame. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **A view may draw into a rectangle of its target,** and leaves the rest as it was. One that covers its target clears
  it first. So the first view drawn into a window's image covers it, or the program clears it.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **All or nothing.** Every view of a call is made ready before any is drawn: an error draws nothing, in any view.
  ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **A caller's bug panics:** a target of several samples per pixel, since the renderer resolves its own, or a rectangle
  that does not lie inside its target. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **Nothing in the renderer may stop two views in stereo at a high rate:** headsets come after Stage 9c, when a game asks
  for them.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## Its size

- **The images that a view draws into have the size of its rectangle times its render scale.**
  ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **A new size, of the rectangle or by the render scale, waits until it has held still for 200 ms** (`RESIZE_DELAY`).
  Until then, the view draws into the images that it has, stretched: a window's edge dragged makes new ones once. A view
  that has none makes them at once. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **A program that draws a view only when something changes** asks for a frame at the time that `View::resize_due`
  gives; else the image would stay stretched. ([ADR-0158](../../adr/0158-the-viewport.md))
- **The old images are freed before the new ones are made,** once the GPU has finished with them, so that its memory
  never holds both. If the new size does not fit, the call gives the error and the view has no images until a later
  frame makes them. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))

## Its settings

- **The view keeps its settings,** `ViewSettings`, from frame to frame. A change takes effect at the next one, but a new
  render scale, which waits as any new size. A program that must keep them through a lost GPU device holds them itself,
  and gives them to the view made again. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **They are described by reflection:** the dev overlay and the tools read and change them, within their ranges, without
  knowing their type. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **What a view chooses:** its render scale and its anti-aliasing, whose effects are on [the image's
  page](hdr-image.md); a mode of debugging; and, each apart, whether it draws the shadows, the sky and the bloom. The
  passes of the scene and of the tone mapping always run. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **A mode of debugging shows its colors as they are,** without exposure, tone curve, sky or bloom: the normals, the
  shadows, or the base color. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md),
  [ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **The mode of the light alone** draws the scene as it is, exposed and under its sky, with every surface of the
  physically based kind white, not metallic and without emission; its roughness, normal and occlusion are kept.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))

## Not built yet

- **A thread of its own for the renderer** is decided at [M7.6](../../PLAN.md), by measure: what drawing costs the
  processor against the frame of delay that the thread adds. The frame that owns what it draws keeps that a change
  inside the engine. Until then, frames are made and drawn on the main thread.
  ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **Cameras placed in the world as components,** from which the bridge makes views, come when the editor or a game asks
  for them. Until then, the program gives each view its camera. ([ADR-0111](../../adr/0111-the-frame-contract.md))
- **Images of earlier frames kept by each view,** at Stage 9a, for [temporal anti-aliasing](hdr-image.md), which reads
  them. ([ADR-0111](../../adr/0111-the-frame-contract.md))

## See also

- [What the renderer draws](renderer.md) and [the render graph](render-graph.md)
- [What the world draws](world-draws.md), [light](lights.md): which lights a frame keeps
- [When the engine draws](frames.md)
