# 0374. The editor's look, Carbon; tiles that close and open, named layouts, the view's modes

- Status: Accepted; supersedes in part [0155](0155-the-editors-design.md) (named layouts, which waited
  until someone asked; how an override is marked), [0172](0172-regions-of-tabs.md) (a split's lengths, all
  shares), [0174](0174-layouts-kept-floating-panels-and-closed-panels.md) (one layout for each program, one
  arrangement for each default) and [0238](0238-tokens-typed-named-in-code-declared-by-each-crate.md) (an
  editor never compact)
- Date: 2026-12-25

## Context

[ADR-0356](0356-one-base-look-in-uwui-every-other-look-its-programs.md) gave the editor's look, named
Pro until then, back to the engine: the owner and an agent rework it from mock-ups, before the editor's
panels move onto uwui's Stage 1. The owner did not want it carried over: a uniform grey, in which the
level, the tools and the agents weigh the same.

What the look must hold:

- hours of work: text and icons read without effort, the level seen in its true colours;
- the editor of Stage 9b, well filled, with room for Stage 11's: about fifteen editors, where today's
  window has five panels;
- agents who work beside the person, present and discreet;
- the bar: 240 frames a second at 3840 × 2160 on the high tier, nothing drawn at rest, comfortable on
  the modest tier ([quality bar](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/ROADMAP.md#4-quality-bar)).

Five directions were drawn as pages that run, each with the same level and the same editors, then a
sixth from what the owner kept of them.

## Decision

The owner's decisions of 2026-12-25. **The editor's look is *Carbon***, drawn whole in
[`docs/mockups/editor/`](../mockups/editor/README.md): that page is the target. Its README holds the
rules of the parts; its `look/values.css` the colours, and the lengths that a density or the window
changes; its `look/look.css` the lengths of each part. The look's own theme files take the place of both.
This ADR holds what is decided, and why.

**Near-black, sober, never dull.** The window is a near-black ground on which flat rounded tiles lie,
a shade lighter, parted by a gap. The level is the brightest thing in the window. No blur, no glass, no
gradient; a shadow under what floats alone.

**A colour always means something, and never alone.** Turquoise and pink, the logo's, are light
accents: turquoise for what is chosen or changed, pink for what an agent does or proposes. Three hues
name the families of things, and green, amber and red the state of the game and faults. An icon or a
word says the same each time.

**Play colours its own controls, never the window.** The button that is lit, *Playing* or *Paused*, says
that the game runs, and nothing else in the bar repeats it. The ground stays black, and no edge lights
around the view.

**What is chosen, and where the keys go, are seen at a glance.** What is chosen has a turquoise wash, about
1.3 to 1 against its panel, and at its start a turquoise bar, 4.8 to 1 at least. One tile has the keys: its name
alone is bright, and its icon turquoise.

**A change from a prefab** has a turquoise dot and a bold label, in place of ADR-0155's bar, which now says
what is chosen. A button reverts it; *Revert* and *Apply* are in the menu of the field's label, and at the
inspector's head for all of an entity's.

**Three themes, two densities.** Dark is the look; light has the same hues, darkened where they are
read; high contrast is black and white, with an edge around every part. What lies over the 3D view
stays dark in the light theme, since the image beneath is the level's. Balanced is the default density;
compact is for small screens and for who wants more rows.

**Fields have no edge.** A shade tells a field from its panel, about 1.1 to 1, where WCAG 2.2 asks 3 to
1 (1.4.11). The owner accepts this miss: twenty edges in an inspector weigh more than what they say, and
a field is also told by its label, its place and its shade under the pointer. High contrast draws the
edges. Every other pair of colours that `tools/contrast.py` lists meets what WCAG 2.2 asks at its level AA.

**A tile closes and opens whole.** A *tile* is a region of the dock
([ADR-0172](0172-regions-of-tabs.md)). Closed, it gives its room to its neighbours, and comes back where
it was, with the tabs that it held. A cross in its head closes it; a button of the bar and a key open and
close the foot, the right, and the agent's tile; a map in the bar shows every tile. A border dragged
until its tile is almost shut closes it. The last tile stays. A tab still closes alone, as ADR-0174 has
it, whose rules of what is hidden and of what comes back stay.

**The sides keep their width, the foot its height, and the view takes the rest.** ADR-0172's splits give each
child a share, so that a window made wider widens the inspector, and an agent's tile that opens narrows it.
A child of a split may now have a length of its own, in logical pixels; those that have none share what is
left. A side never takes the view under 480 pixels: the agent's tile then opens as a tab.

**A default layout may hold an arrangement for each width.** The editor's has three: two columns at the right, one
column, and the agent as a tab. The widest that fits what is open shows until the person moves a tile, a tab or a
border; from then on the layout is theirs, whatever the width, until they reset it. To open or close a tile
moves nothing.

**Named layouts, once there are two.** A named layout keeps which tiles are open, their places and their
tabs, for a kind of work: Level, Material, Animation, Sequence, Profile. The bar shows their names once
the editor has at least two, which Stage 7 brings; before it, nothing. The person makes, renames and
removes their own. A project's default gives as many as it wants. Each is fitted, reset and set aside alone,
as ADR-0174 has it for one.

**The layout file changes once.** Its next version holds all of the above: named layouts, the default that each
was made from, the one shown last, the lengths, the tiles closed. M6c.L brings it, with one layout in it, so
that Stage 7 adds layouts and no version; the present file is read, and becomes the first of them.

**The view's modes, in one menu.** What the pointer does in the view is chosen in one menu at the view's corner:
*Place*, today's selecting and moving, then colliders, tile maps, lights, navigation, terrain, each with the
stage that brings it, the second at Stage 7. The tools of the mode show beside it, and Escape goes back to
*Place*.

**The view's axes** stand in its corner: which way the camera looks, and a press on an axis turns the
view along it.

## Alternatives considered

The five other directions:

- **Precision**, panels edge to edge, parted by hairlines: the densest, but the grey that the owner
  leaves.
- **Studio**, soft surfaces in three levels: comfortable, but the panels weigh as much as the level.
- **The view first**, the level over the whole window, panels floating on glass: the cleanest to look at,
  but a blur drawn again at each frame of the view, panels that hide the level, and nothing of a tool.
- **Spaces**, a window for each kind of work: its bar was kept, and its named layouts; its fixed panels
  were not.
- **Tiles**, coloured tiles that tell their kind: its arrangement was kept, not its colours.

And, within Carbon:

- **The ground, or an edge around the view, turned green while the game runs:** seen from the corner of
  the eye, and Unity does it for that. But it changes the light in which the level is judged, and the
  owner disliked it. What it guards against, a change made while playing and lost, the editor does not
  have: an edit made in play is a step of the level ([ADR-0165](0165-editing-while-playing.md)). The side of
  the inspector that shows the game's values lets nobody type in them: *Keep* makes one a step, and the rest
  goes with the game.
- **An edge around each field**, as uwui's base look: 3 to 1 met, and an inspector that reads as a table.
- **Tabs that close, and no tile:** three gestures to give the view its room, and three to go back.
- **Named layouts from 0.7:** one layout alone would have a name, with nothing to choose.
- **A mode for each tool of the bar**, as today's move, turn and scale: these act on what is selected and
  stay as they are; a mode changes what a press on the level does.

## Consequences

- The look is built with the editor's port onto uwui's Stage 1. What comes when is in the
  [mock-ups' README](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/mockups/editor/README.md#what-comes-when): sizes that move wait for uwui, curves
  for its Stage 2, and each editor for the stage that brings its system. A mock-up promises no feature:
  the [roadmap](../ROADMAP.md) does.
- What the look asks of uwui is in [`uwui-needs.md`](../uwui-needs.md); the fields' contrast and the
  compact rows of 22 px, under the 24 px of WCAG's 2.5.8, are in [`debt.md`](../debt.md).
- Stage 7 gains the named layouts and the view's modes; the view's axes come with the editor's port.
- The page is kept until the editor draws the look, then removed: the editor's own images of reference
  take its place.

## Validation and reconsideration

- Checked on the page: the contrasts of the three themes (`tools/contrast.py`), every action pressed in
  34 states, targets of 24 px, nothing that overflows at 1280, 1920 and 2560 px wide.
- Not checked: anything in uwui or in the editor, its cost, text at 200 %, a screen reader, a person who
  uses it for hours. The owner's trial at Checkpoint B judges it.
- Reconsidered if fields are missed or taken for text in that trial, or if a person edits the level
  without seeing that the game runs.
