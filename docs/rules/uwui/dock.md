# Docks, their regions and their kept layouts

Concerns: `crates/uwui/src/dock.rs`, `crates/uwui/src/dock`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How a program lets a person arrange its panels inside one window, side by side, as tabs, floating or closed, and how the arrangement
is kept from one run to the next. It is the module `uwui::dock`. The engine's editor uses it: the editor's own panels, files and
look are on [another page](../engine/editor-look.md).

## The model

- **A layout is a tree.** Its leaves are *stacks* of tabs, each with its panels and the one shown. Its other nodes are *splits*, side
  by side or one above the other, of any number of children, each with its share of the space. Beside the tree, the layout keeps
  the panels that float and those that are closed. ([ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0172](../../adr/0172-regions-of-tabs.md), [ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **It is made whole after each edit:** an empty stack is removed, a split left with one child is replaced by it, and a split within a
  split of the same direction is merged into it, its children's shares scaled to the space that it held.
  ([ADR-0172](../../adr/0172-regions-of-tabs.md))
- **A border moves the two children beside it, and nothing else.** The sum of their shares does not change, and neither goes below
  its least size. This is why a split has any number of children: with nested pairs, one border would move several panels.
  ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0172](../../adr/0172-regions-of-tabs.md))
- **A dock is a model that builds ordinary elements,** not a kind of element: tabs and borders exist already, and tell agents and
  screen readers what they are. ([ADR-0172](../../adr/0172-regions-of-tabs.md))
- **A panel is a key that the program gives,** and a slot that the program fills, docked or floating alike.
  ([ADR-0172](../../adr/0172-regions-of-tabs.md), [ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **Each stack has a bar of tabs, even for one panel,** and is a place that [F6](input.md) goes to.
  ([ADR-0172](../../adr/0172-regions-of-tabs.md))
- **A border is one element,** a *splitter*, which the pointer drags and the arrows move. Agents and screen readers read its value, the
  share that the first of the two takes; agents set it. The program keeps that share: the interface would lose it with the
  element. ([ADR-0172](../../adr/0172-regions-of-tabs.md))

## Closed and floating panels

- **A closed panel stays where it was, hidden,** in its stack or among the floating ones. Opened, it is back there, in its place among
  the tabs, with its share, and its tab is chosen. A panel moved opens where it goes.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **What is hidden takes no room:** neither a closed panel, nor a stack whose panels are all closed, nor a split whose children are all
  hidden, nor a border beside them. What shows shares the room by the shares that it holds. A border moved past a hidden child
  leaves that child's share as it was. ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **When the panel shown in a stack closes,** the next open one shows, or else the one before.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **A floating panel is a [layer](layers.md) that the dock opens,** and holds one panel. It appears where its stack stood, or in the
  middle of the window if its stack never showed. It opens no larger than the window, so that its corner stays within reach when
  the layout was kept on a larger screen. ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **The layout keeps a floating panel's place and size.** Whether it is folded to its bar, and which one stands above the
  others once the pointer raised one, stay the interface's. ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))

## A layout kept

- **The dock says when the layout is to be kept** (`Dock::take_changed`): a panel moved, floated, closed or opened, a tab chosen, a
  border or a floating panel let go, the layout replaced; never each step of a drag.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **A layout that is read is fitted to the program's panels** (`Layout::fit`). Those that the program no longer has go. One that the
  layout lacks is added, open but not chosen, as the last tab beside the panel nearest before it in the program's list, or else
  after it. So a new panel shows in layouts kept before it.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))
- **The document is in [KDL](documents.md) and names two versions.** First its format's, `version 1`, compared with what the reader
  knows. Then the default layout that it was made from, `default "editor 1"`, compared for equality alone; a program without a
  default leaves it out. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A person's layout is read leniently:** what the reader does not know is left out with a warning, and a share or a place that is no
  finite number is mended. A default is read strictly: what the reader does not know is an error.
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md),
  [M6d.3c2](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d3c2--docks-layouts-in-kdl))
- **A document of a later format is not read.** For the run, the program neither sets it aside nor writes over it: it shows its default
  and tells the person. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A version that breaks the format goes to a file of another name;** the older file is migrated once.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## Not built yet

The first three come with [the editor's look](../../plan/m6c.l.md), M6c.L.

- **A child of a split may have a length of its own,** in logical pixels; those that have none share what is left.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **A default layout may hold an arrangement for each width.** The widest that fits what is open shows until the person moves a stack, a
  tab or a border. From then on the layout is theirs, whatever the width, until they reset it. Opening or closing a stack moves
  nothing. ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **The document's next version** holds these lengths and what the editor's
  [named layouts](../engine/editor-look.md#tiles-and-layouts) need, so that the format changes once.
  ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md))
- **Panels and tabs dragged,** at [M6c.8](../../plan/m6c.8.md), which may move to Stage 11: zones that show
  where a panel would dock, tabs put in another order, a floating panel docked by a drag, a button on a tab that closes it, a
  least size for each panel. Until then, panels are docked and floated by the program's calls alone (`Dock::move_panel`).
  ([ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))

## See also

- [Layers](layers.md): a floating panel's focus, and how the program learns its place
- [The engine's window](../engine/windows.md): why no panel has a window of its own
