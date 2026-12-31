# The render graph: passes ordered and submitted

Concerns: `crates/slime-render/src/graph.rs`

How `slime-render` orders the steps of a frame's drawing and sends them to the GPU, and where a client, an editor or a
tool, adds its own drawings.

A *pass* is one such step: it draws into images, its *targets*, and may read others. The *graph* is the list of a
frame's passes, each with the targets that it draws into and reads; the order follows from them.

## The graph

- **It is private to the renderer,** the module `graph.rs` of `slime-render`. A program that draws with `slime-gfx`
  orders its passes itself. ([ADR-0041](../../adr/0041-render-graph.md))
- **Each view has its graph,** and the [views](views.md) of a frame are drawn one after the other. No graph orders
  what relies on that order: the [shadows](shadows.md) of the spot lights, which one view draws for all, and those of
  the sun, which each draws into the same images in turn. ([ADR-0126](../../adr/0126-views-apart-from-the-renderer.md))
- **A new pass of the renderer** is a case of `Pass`, a declaration in `declare_frame`, and the arm that records it.
  ([ADR-0041](../../adr/0041-render-graph.md))
- **A pass declares every target that it draws into and every one that its *bind groups* hold,** through which its shaders
  read, in any number. The graph orders by nothing else, and hands the list to `slime-gfx`, which
  [panics at a target left out](gpu-resources.md#drawing-and-reading-back). ([ADR-0041](../../adr/0041-render-graph.md))
- **What a pass declares is what it is given.** The groups that hold the graph's own targets are made from its
  declaration. The one of the shadows' images, which the renderer keeps, is made apart: the passes that bind it declare
  both images in every frame, with shadows or without, since it holds them, or a texel in their place, all the same.
  ([ADR-0041](../../adr/0041-render-graph.md))
- **Two sorts of targets.** The graph makes the *transient* ones, whose content lives for one frame. The *imported*
  ones, such as the view's output and the shadows' images, are made elsewhere and keep what they held: a pass may read
  or keep them though none has drawn into them before. ([ADR-0041](../../adr/0041-render-graph.md))
- **The order.** The passes that draw into one target run in the order in which they were added: the first clears it,
  the others keep it. A pass that reads a target runs after all those that draw into it. Between passes that these rules
  leave free, the first added goes first, so that the order is always the same.
  ([ADR-0041](../../adr/0041-render-graph.md))
- **A frame that cannot be drawn is a bug, and panics,** naming the passes and the targets. It is one where: a pass
  reads a transient target that none draws into, or is the first to draw into one and keeps it; a pass clears a target
  that an earlier one drew into, or reads the one that it draws into; no pass uses a transient target, or two have one
  name; passes wait for each other in a circle. ([ADR-0041](../../adr/0041-render-graph.md))

## What it costs

- **The graph is made again only when the frame's shape changes:** the size of its targets, its anti-aliasing, a pass
  that starts or stops. Any other frame walks the passes already ordered. ([ADR-0041](../../adr/0041-render-graph.md),
  [ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **An optional pass runs only in the frames that need it:** the shadows, the sky, the bloom, a client's drawings, the
  outline. The bloom's targets are freed while it is off. ([ADR-0041](../../adr/0041-render-graph.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md), [ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **Sixteen passes go to a submission,** what the processor sends the GPU at once, or all when a frame has fewer: each
  submission costs the processor time. The owner chose the number, from measures on one machine.
  ([ADR-0158](../../adr/0158-the-viewport.md))
- **One timer for each submission,** never one for each pass, which would cost as much as the submissions spared. The
  statistics give one time for each kind of pass. ([ADR-0041](../../adr/0041-render-graph.md))

## What a client adds

- **A client gives data, never passes:** with each view, lines, instances and an outline (`Drawings`), which the
  renderer draws with its own pipelines. The formats, the samples and the scale of light stay private to the renderer.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **In the scene, after the sky** (`Drawings::in_scene`): with the scene's depth and samples, so that what is in front
  hides them, and before the bloom and the tone curve. Drawn before the sky, a line or a blended icon, which writes no
  depth, would be covered by it. ([ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **Over the image, after the tone mapping** (`Drawings::over_image`): over everything, in the output's colors. The
  instances there have a depth of their own, so that the nearer hides the farther; the lines go over them.
  ([ADR-0129](../../adr/0129-drawing-for-the-editor.md), [ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **Tools never draw around the renderer:** the editor's grid, icons, handles and outline go through these. [Drawing for
  the editor](editor-drawing.md) says what each may hold.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md))

## Not built yet

- **A graph open to games,** in Stage 9a's first milestone: passes that a game registers; buffers and compute shaders in
  the graph; a size drawn apart from the size shown; targets kept from one frame to the next. Its model of resources
  will be ready for the engine's own backends, which [place the barriers themselves](gpu-backends.md); targets that share memory come with this graph. Until
  then, a game adds no pass. ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **More points for drawings, for games too,** come with it; the two of today serve the editor and the tools.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md))

## See also

- [From light to the image](hdr-image.md): resolve, bloom, tone mapping
- [What `slime-gfx` gives](gpu-resources.md): passes, submissions, timers
