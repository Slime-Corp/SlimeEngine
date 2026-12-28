# The editor's look and layouts

Concerns: `crates/slime-editor/src/panels.rs`, `crates/slime-editor/src/panels`, `crates/slime-look`,
`docs/mockups/editor`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

What the engine's editor looks like, and where a person's arrangement of its panels is kept. Today's look is the crate `slime-look`; the panels
are in `slime-editor`, `panels.rs`, on [uwui's dock](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/dock.md), where they move and close. A new look, *Carbon*, is
decided and drawn, not built.

## Today's look

- **It serves the editor and the [dev overlay](dev-overlay.md),** from a crate of the engine's that only they, the examples and the
  benchmarks name: a game without them carries nothing of it, which `scripts/check.sh` checks on the game built for shipping, and
  uwui holds no look of a program's. ([ADR-0148](../../adr/0148-widgets.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **The style sheet names values; the themes hold them:** a base theme, the scales that all share (spaces, radii, sizes of text,
  shadows, durations); on it a theme of colours, dark, light or high contrast; then a compact one. The colours are worked out from
  a palette, so that a project's theme that gives `accent` alone changes all that follow it.
  ([ADR-0149](../../adr/0149-the-looks-foundations.md))
- **The fonts are Geist, and Geist Mono for numbers and code,** with digits of one width. The editor takes the system's for the
  writing systems that Geist lacks.
  ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md),
  [ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md), [ADR-0149](../../adr/0149-the-looks-foundations.md))
- **The icons are Lucide's, the whole font,** so that a project's panels find any by name (`slime_look::icon`).
  ([ADR-0150](../../adr/0150-layers.md))
- **Every button shows the keyboard's focus.** What takes the focus shows it by the colour of a border of one pixel that it always
  keeps, so that nothing moves. ([ADR-0148](../../adr/0148-widgets.md),
  [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))

## The panels

- **Operations move, close and open a panel,** given by its key, as `hierarchy`: `view.move_panel`, `view.close_panel`,
  `view.open_panel`. People find these in the context menu of its tab, or of its bar when afloat.
  ([ADR-0172](../../adr/0172-regions-of-tabs.md), [ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- ***View* > *Panels* never closes a panel:** one behind another's tab would close as the person meant to show it.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))

## The layout kept

- **One file for each program, thus for each project,** in the user's state directory, never in the project's repository:
  `slime-editor/<program's name>.layout.kdl`. ([ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **It is written once the layout has stood still for half a second,** and as the window closes, whole or not at all. A write costs a
  large part of a frame. If one fails, the person is told once.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **A default layout names itself and its version,** `editor 1`. The editor's is `editor.layout.kdl`, in its crate; a game's editor
  package may give its project's in `Program::layout`, shown in its place. Its author changes the version when the arrangement
  should replace those that people keep; a panel added or removed needs no new one.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **A layout made from another default,** by its name or its version, newer or older, is set aside as `<file>.replaced`; one that
  cannot be read, as `<file>.unreadable`. The default shows, and the person is told.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **In three cases, the editor does not write over the file for the run,** and tells the person: it cannot be set aside;
  it is [of a later format](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/dock.md#a-layout-kept); the project's default cannot be read. In the last, the editor's own
  default shows, and the layout kept waits, unread, for the package to be mended.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **Without a file, the default shows, silently,** unless an editor older than 0.7 left its own, `<program's name>.layout`: it is
  migrated once, never written again, and stays as the backup.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- ***Reset layout* always works:** it shows the program's default, and writes it, but in the three cases above. It is
  [the person's alone](editor-program.md). ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))

## Not built yet

[M6c.L](../../plan/m6c.l.md), with [the editor's port](following.md) onto uwui, builds what follows, unless a rule
says otherwise.

### Carbon

- **The target is [the page of mock-ups](../../mockups/editor/README.md),** with the rules of each part (what is chosen, the tile
  that has the keys), and the colours and lengths until the look's theme files hold them. It promises no feature: the
  [roadmap](../../ROADMAP.md) does.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Near-black and sober.** Flat rounded *tiles*, parted by a gap, lie on a darker ground; the level is the brightest thing. No
  blur, no glass, no gradient; a shadow under what floats alone.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **A colour always means something, and never alone:** an icon or a word says the same. Turquoise is for what is chosen or changed,
  pink for what an agent does or proposes. Three hues name the families of things; green, amber and red, the state of the game,
  and faults. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Play colours its own controls, never the window.** The lit button, *Playing* or *Paused*, alone says in the bar that the game
  runs. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **What differs from its prefab,** in [the inspector](editor-level.md) of [M6c.5f](../../plan/m6c.5f.md), has a
  turquoise dot and a bold label. A button reverts it; *Revert* and *Apply* are in its label's menu, and at the inspector's head for
  the whole entity.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Three themes, two densities:** dark, light, and high contrast, black and white with an edge around every part; balanced, the
  default, and compact. What lies over the 3D view stays dark in the light theme.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Fields have no edge,** only a shade, about 1.1 to 1 where WCAG 2.2 asks 3 to 1, which the owner accepts
  ([known debt](../../debt.md)). High contrast draws the edges. Every other pair of colours that the mock-ups' `tools/contrast.py`
  lists meets level AA. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))

### Tiles and layouts

- **A tile, a stack of the dock, closes and opens whole.** Closed, it gives its room to its neighbours; it comes back where it
  was, with its tabs. A cross in its head closes it, or its border dragged until it is almost shut; a button of the bar and a key
  open and close the foot, the right, and the agent's tile; a map in the bar shows every tile. The last tile stays. A tab still
  closes alone. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **The sides keep their width, the foot its height; the view takes the rest,** by [lengths](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/dock.md#not-built-yet) of the
  dock. A side never takes the view under 480 pixels: the agent's tile then opens as a tab. The default has three
  [arrangements by width](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/dock.md#not-built-yet): two columns at the right, one column, the agent as a tab.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Named layouts,** at [M7.12](../../plan/m7.12.md), keep which tiles are open, their places and their tabs, for a kind of
  work. The bar shows their names once there are two. The person makes, renames and removes their own; a project's
  default gives any number. Each is fitted, reset and set aside alone.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **The layout file changes once.** Its next version holds the named layouts, the default that each was made from, the one shown last,
  the lengths, the tiles closed. M6c.L brings it, with one layout in it: Stage 7 adds no version. The present file is read, and
  becomes the first. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **The editor's bar** holds the menus and [Play's controls](editor-play.md) ([M6c.L](../../plan/m6c.l.md)).
  It is the window's too once uwui [lets a program fill its own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/frame-bar.md); until then there are two, and
  [the mark of agents](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md) stays where it is.
  ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md))

## See also

- [The viewport](editor-view.md): its axes, its modes, its outline
- [The tools of `slime-mcp`](engine-tools.md): an agent keeps off the person's layout
- [The fonts' licences](dependencies.md), shipped with the look
