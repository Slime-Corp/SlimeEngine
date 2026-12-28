# What the renderer gives the editor: lines, outlines, picking

Concerns: `crates/slime-render/src/drawings.rs`, `crates/slime-render/src/pick.rs`,
`crates/slime-world-render/src/picker.rs`

What a *client* of the renderer, here the editor or a tool, may draw into a [view](views.md) besides the scene, and how it asks
which object is at a pixel, which is called *picking*. The code is in `slime-render`, and in `slime-world-render` for picking
without a GPU.

Where a client's drawings stand in a frame, and why it gives data and no pass of its own, is on
[the render graph's page](render-graph.md). What the editor does with them is on [the viewport's](editor-view.md).

## What a client may draw

- **In the scene** (`Drawings::in_scene`): lines, and instances of any [kind of material](materials.md). They go through the bloom
  and the tone curve as the scene does, and cast no shadow. ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **Over the image** (`Drawings::over_image`): lines, and instances of the unlit kind alone; those of another kind are left out.
  Nothing of the scene hides them. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))

## Lines

- **A line's width is in the output's pixels,** whatever the view's render scale, and its edges are smooth, whatever its
  anti-aliasing. The renderer draws it as a band that faces the camera. `slime-gfx` has no lines, since the GPU's are one pixel
  wide. ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **A line in the scene writes no depth,** and a surface that it lies on may hide it in places: the client lifts it off. The
  renderer never pulls lines towards the camera, which would show them through what is close in front.
  ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))

## The outline

- **It names instances by their picking numbers** (`Outline::picks`, below), those of the scene and those that the
  client draws in it. No instance carries a mark for it, and one numbered 0 is never outlined.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **It has two colors:** one where the scene shows what is outlined, one where the scene hides it. A surface seen in part of a
  pixel counts as seen there, or the outline would flicker along edges: the scene's depth is resolved into the farthest of its
  samples. ([ADR-0159](../../adr/0159-picking-and-the-selection.md))

## Picking by the GPU

- **On request, never at every frame.** `View::pick` asks for an area of the view. The next frame that draws the view draws the
  picking too, one for each frame, the oldest first. The answer comes a frame or more later: nobody waits for it.
  ([ADR-0130](../../adr/0130-picking.md))
- **On a lost device, the answer is the loss,** whether the picking was drawn or not, never a panic.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md), [ADR-0130](../../adr/0130-picking.md))
- **It finds what is seen:** at each pixel of the area, the nearest instance, as the view's camera sees it. What a masked
  material cuts out lets it through to what is behind; a blended surface counts where its alpha reaches one half; lines never
  do. The outline treats masked and blended surfaces alike. ([ADR-0130](../../adr/0130-picking.md),
  [ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **The answer is a number that the client gave the instance,** 64 bits (`Instance::pick`), 0 for nothing. The renderer does not
  know what it stands for; for a world's instances, it is [the entity's handle](world-draws.md).
  ([ADR-0130](../../adr/0130-picking.md))

## Picking by the CPU

- **For what runs without a GPU, or asks what lies behind what is seen.** `Picker` casts a ray at the world's meshes and answers
  at once: for tests, an editor without a window, a game's own questions until [physics](physics.md) casts rays.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md), [ADR-0130](../../adr/0130-picking.md),
  [ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **It may answer otherwise than the GPU:** it meets meshes alone, no icon, and [does not pass through what a mask cuts
  out](world-draws.md). ([ADR-0130](../../adr/0130-picking.md), [ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **It reads the meshes itself,** from the cooked data: the first ray cast in a world reads every mesh that the world names. It
  keeps each one's box, and its triangles once a ray met the box, while the world names the mesh. The asset cache keeps no copy
  for it. ([ADR-0130](../../adr/0130-picking.md))

## See also

- [Views](views.md): the modes of debugging
- [What an agent asks](engine-families.md): a tool's picking
