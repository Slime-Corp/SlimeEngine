# The viewport: cameras, selection, handles

Concerns: `crates/slime-editor/src/viewport.rs`, `crates/slime-editor/src/navigation.rs`,
`crates/slime-editor/src/picking.rs`, `crates/slime-editor/src/handles.rs`

How the editor (`slime-editor`) shows a level, and how a person moves through it, selects, and moves things with the mouse.

## What a viewport shows

- **An image of its own,** shown by an element of the window, a [surface](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/widgets.md): in the window's image, the level
  would be drawn again whenever the interface is. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0158](../../adr/0158-the-viewport.md))
- **Drawn again only when what it shows changed,** once more when a new size has held still, or when a picking waits.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0158](../../adr/0158-the-viewport.md))
- **The light is the game's.** Its editor package gives the sky, the exposure and the bloom (`Program::lighting`). The game's
  rules do not run: every light of the level is drawn. ([ADR-0158](../../adr/0158-the-viewport.md))
- **One viewport or two,** each with its camera and its settings. While a person flies, orbits or pans in one, the other draws
  at most every tenth of a second, but a picking at once. The View menu and F act on the one last pressed in.
  ([ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md))
- **The view is the user's.** Cameras, settings and snapping are never written in the level nor undone.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Tools name them** `viewport` and `viewport 2`, to capture, set, read and pick in them. An agent does not fly, its keys never
  reaching the window: it frames what it selected (`view.frame_selection`). ([ADR-0158](../../adr/0158-the-viewport.md),
  [ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md))

## Moving the camera

- **What a button does is in the table of shortcuts,** `editor.keys.kdl`, under `viewport`: `fly`, `orbit`, `pan`, `select`,
  `through`. These gestures are no [operations](editor-program.md).
  ([ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md),
  [ADR-0382](../../adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md))
- **By default, as in most editors:** the right button flies, with W, A, S, D, Q and E, by their places whatever the keyboard's
  layout; Alt and the left button orbit around the point looked at; the middle button pans; the wheel comes nearer or goes
  farther. In flight, the wheel changes the speed, which Shift multiplies by four.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0158](../../adr/0158-the-viewport.md))
- **The speed suits the level's size at first,** then is the last used in that level.
  ([Checkpoint A](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6c.md#checkpoint-a--the-owner-tries-the-editor))
- **While a button moves the camera, the cursor is held and hidden,** and the mouse's raw motion, which no screen's edge stops,
  drives the camera. Where the system refuses, the free cursor's moves do, and the user is told once.
  ([ADR-0158](../../adr/0158-the-viewport.md))
- **F frames** what is selected and its descendants, or the whole level when nothing is; a level that opens is framed whole,
  once its meshes have loaded. ([ADR-0158](../../adr/0158-the-viewport.md))
- **Blender's way is a table laid over the editor's,** `editor-blender.keys.kdl`, which holds only what it changes. The user's
  choice is kept for every game's editor. ([ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md))

## Selecting

- **A click** selects the outermost *placement* (a prefab placed in the level) of what is drawn at its pixel, or the entity
  itself if it belongs to none. When the one entity selected holds what is clicked, a click goes a level deeper, and past the
  last, back to the outermost. A light's icon selects its light. ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **A marquee,** a press moved farther than 4 logical pixels, selects the outermost placements of what is drawn in it, not what
  is hidden. The interface draws it, so that the level is not drawn for it.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **Alt and a click** select the outermost placement behind the one selected, or else the nearest, by
  [the CPU's ray](editor-drawing.md). If the mouse moved by 4 units of its raw motion or more, it was an orbit.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **Shift adds** what a click or a marquee finds; a click on what is already selected takes it out. Without Shift, finding
  nothing leaves nothing selected. ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **Selecting is no step of the history.** The viewport asks [the core](editor-core.md) for it, as an agent does.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))
- **Nothing lights up under the pointer** in Stage 6c: a picking at every frame would draw the level again at each.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **What is selected is outlined,** with its descendants, two logical pixels wide, half as opaque where hidden. A selected
  entity that draws nothing, nor any descendant, not even an icon, shows as a box of a metre where its transform places it.
  ([ADR-0159](../../adr/0159-picking-and-the-selection.md))

## The handles

- **They move, turn or scale the outermost of what is selected,** each entity without an ancestor selected, so that none moves
  twice. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **They stand at the middle of these entities' origins,** the *pivot*, as long on the screen at any distance, over the image:
  one inside a wall can be reached. Their axes are the world's, or, by `edit.handles_local`, those of the last entity selected.
  ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **A press on one starts a drag, not a click:** the CPU finds the part at once. The drag is one step, through [the core's open
  step](editor-core.md): none if nothing moved, and Escape cancels it. Each move sends whole transforms, worked out from the
  drag's start: from the last move, rounding would build up. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **Scaling along an axis changes the [*stretch*](transforms.md),** along the entity's own axis nearest that one.
  From the middle, it changes the uniform scale, and the distance from the pivot with it.
  ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **Snapping is turned on and off by an operation,** `edit.snap`. It keeps to the axis or the plane moved: in the world's axes,
  the pivot lands on the world's grid of a quarter of a metre; in the selection's, it moves by quarters of a metre from its
  start. It turns by fifteen degrees and scales by tenths. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))
- **End drops** each of the outermost straight down, until its origin meets the first mesh below, its own and its descendants'
  left out; Shift and End, its lowest point. It is one step, with or without a window, refused when nothing lies below any.
  Colliders and the grid do not count. ([ADR-0161](../../adr/0161-the-open-step-and-the-handles.md))

## Not built yet

- **With [the editor's look](../../plan/m6c.l.md):** the view's axes in its corner, which show which way the
  camera looks, a press on one turning the view along it; and the outline in turquoise, a light orange until then.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Modes,** at [M7.12](../../plan/m7.12.md), once there are two: a menu in the view's corner chooses what the
  pointer does, *Place*, today's selecting and moving, or a mode that a stage brings. Its tools show beside it; Escape goes back
  to *Place*. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))

## See also

- [What the renderer gives for it](editor-drawing.md): the outline, the picking
- [What the user hid or locked](editor-level.md), which no picking finds
- [What an agent proposes](editor-agents.md), drawn in the level's place while the person looks at it
