# Creating, placing and arranging in a level

Concerns: `crates/slime-editor/src/arrange.rs`, `crates/slime-editor/src/hierarchy.rs`,
`crates/slime-editor/src/eyes.rs`, `crates/slime-editor/src/operation.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What a person or an agent does to the entities of the level open in the editor, and how the hierarchy, the panel that shows them
as a tree, behaves. What changes the level is an [operation](editor-program.md) of `slime-editor`, and makes one
[step](editor-core.md), which undo takes back.

## Creating and moving

- **Copying, deleting, grouping and moving act on the outermost of what is selected:** each entity without an ancestor selected.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **What is created or placed goes to the level's root,** at the middle of what is selected, else at the world's origin, and is then
  selected. It does not follow the pointer: an agent has none.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md),
  [ADR-0163](../../adr/0163-placing-prefabs-and-the-history-panel.md))
- **A prefab is named by its asset ID or its source file,** `lamp.scene`, among the scenes of the cooked data. Its *placement*, the
  prefab once placed, is neither turned nor scaled, even where the prefab turns or scales its own root.
  ([ADR-0163](../../adr/0163-placing-prefabs-and-the-history-panel.md))
- **A prefab that places the open level,** at any depth, is refused: the level would hold itself, and could not be opened again.
  ([ADR-0163](../../adr/0163-placing-prefabs-and-the-history-panel.md))
- **An entity put under another parent stays where it is in the world:** the same step gives its transform in the new parent's space.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md),
  [ADR-0168](../../adr/0168-rearranging-the-hierarchy.md))
- **An entity that a placement holds stays in it,** but for the placement's root: a scene file cannot move it out. What would is
  refused. ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md),
  [ADR-0168](../../adr/0168-rearranging-the-hierarchy.md))
- **Group** puts what is selected under a new entity at its middle, itself under the parent that they share, or else the level's root.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **Nudge** moves by a quarter of a metre along the world's axes, not the viewer's: without a window, an agent's editor has no camera.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **Repeat** runs again, with its arguments, the last operation of who asks that made a step: after an agent's deletion, the person's
  *Repeat* does not delete. ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md),
  [ADR-0382](../../adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md))

## Copying

- **A copy is text on the system's clipboard:** the commands that create again what is selected, as [the journal](editor-journal.md)
  writes them. A placement is copied as one, with what differs from its prefab, in the prefabs within it too.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **Each paste gives new [identities](identities.md).** References inside the copy point at the copy; those to entities outside it stay.
  A parent that the level lacks, as in another level, becomes the level's root.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **A paste creates what was copied, and changes nothing else,** whatever text the clipboard holds. One that would, or that needs a
  prefab, a component or an entity that is not there, is refused whole.
  ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **What is pasted goes last among its parent's children,** where the original is in the world. *Duplicate* copies and pastes in one
  step, and leaves the clipboard alone. ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md))
- **An agent copies to a clipboard of its own,** and pastes from it, never the person's.
  ([ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## The hierarchy

- **It costs the rows in sight, not the world.** The editor flattens the tree again only when the world's structure or the folds
  change, and builds only the rows that show. ([ADR-0167](../../adr/0167-the-hierarchy.md))
- **A selection made elsewhere,** in the viewport, by an undo or an agent, unfolds the ancestors of what it selects, and shows its
  first row. ([ADR-0167](../../adr/0167-the-hierarchy.md))
- **The search** finds names, in any case; `c:` finds a component, `p:` a placed prefab; all the terms must hold. It runs once the
  typing paused, and lists what it found flat, each with the path of its parent.
  ([ADR-0167](../../adr/0167-the-hierarchy.md))
- **A rename happens in the row:** Enter, or the focus leaving, makes it a step; Escape gives it up. It stays on its entity, with what
  was typed, as rows move. An agent uses the same field, named `rename`.
  ([ADR-0167](../../adr/0167-the-hierarchy.md),
  [ADR-0319](../../adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md))
- **A row dropped on another** goes before it, after it or, last, into it, as the row shows. A row that is selected carries all that is
  selected. Four operations do the same by the keys, under the same rules, without a window too: `hierarchy.move_up`, `move_down`,
  `outdent`, `indent`. ([ADR-0168](../../adr/0168-rearranging-the-hierarchy.md))
- **Refused as well:** to move the level's root; to put an entity under itself or its descendants; to put anything before or after an
  entity of a placement, whose order is its prefab's. Into it, last, is allowed.
  ([ADR-0168](../../adr/0168-rearranging-the-hierarchy.md))

## Hidden and locked

- **What a user hides, locks or folds is theirs, never the level's:** kept in memory while the level is open, never written, journaled
  nor undone. The editor never hides by the component `Hidden`, which is the level's. A row's eye and its lock act on its entity and
  all below it.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0167](../../adr/0167-the-hierarchy.md),
  [ADR-0169](../../adr/0169-the-eye-and-the-lock.md))
- **What is hidden is not there:** neither it, nor its light, nor the light's icon is drawn; no pick finds it, an agent's neither; what is
  dropped falls through it; framing leaves it out. ([ADR-0169](../../adr/0169-the-eye-and-the-lock.md))
- **What is locked is seen, not picked:** it is drawn, and lights the level. A click on it selects nothing; a marquee and an agent's pick
  leave it out; Alt and a click go through it. What is dropped lands on it: a user locks the
  ground to place things on it.
  ([ADR-0169](../../adr/0169-the-eye-and-the-lock.md))

## The history panel

- **It shows the one history of the level,** whatever its files: the steps done, the oldest first, then those undone, dimmed.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0163](../../adr/0163-placing-prefabs-and-the-history-panel.md))
- **A press on a row undoes or does again each step between,** each journaled so. Going there is no step: the history stays a line,
  never a tree. ([ADR-0163](../../adr/0163-placing-prefabs-and-the-history-panel.md))

## Not built yet

- **The search over several frames,** at [M6c.Q3](../../plan/m6c.q3.md). Until then, a search
  holds the frame that runs it.
- **The inspector,** at [M6c.5f](../../plan/m6c.5f.md), built on [the dev overlay's](dev-overlay.md) editors of
  values, whose world panel serves until then. It adds and removes components, and changes several entities at once, a value that
  differs shown as "—". It marks [what differs from the prefab](editor-look.md#carbon), with *Revert* and *Apply* for each field. A
  [driven](saves.md#what-is-left-out) field is read-only. ([ADR-0155](../../adr/0155-the-editors-design.md))

[M6c.7](../../plan/m6c.7.md) brings the rest:

- **An asset browser,** over the cooker's manifest and a scan of the sources. A *stamp mode*, which may be cut, places a kit's
  variants at random under the cursor. ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Its thumbnails,** drawn by the editor, since [the cooker](cooking.md) uses no GPU, and only for the tiles that show. They are kept in
  the user's cache directory under the cooked file's name, a hash of all that made it: never in the repository, never out of date;
  and the last used, on the GPU.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Cooking from the editor,** in its process, at the background priority, once two cooks in one process no longer share their
  temporary files. ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Files dropped on the window** are imported only. To place them where they fall waits for
  [winit 0.31](windows.md#not-built-yet). ([ADR-0155](../../adr/0155-the-editors-design.md))

## See also

- [The viewport](editor-view.md): selecting, and the handles that move what is selected
- [Scenes, prefabs and levels of several files](scenes.md)
