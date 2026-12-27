# Layers: menus, lists, dialogs, floating panels

What opens over an interface: who opens it, where it stands, what closes it, where the keyboard's focus goes. All of it is in the
crate `uwui` (`Ui::open_layer`), whose documentation gives each call and each key.

## In force

### What a layer is

- **A layer is a tree of elements of its own,** stacked over the window's: a menu, the options of a list, a tooltip, a dialog, a
  floating panel. It is drawn over what is below and takes the pointer first. An element never leaves its parent's flow
  otherwise. ([ADR-0140](../../adr/0140-the-tree-of-elements.md), [ADR-0142](../../adr/0142-input-and-focus.md),
  [ADR-0150](../../adr/0150-layers.md))
- **Who opens it.** A widget opens and closes the layer that is a part of it: a list to choose from, a tooltip. The program
  opens menus, context menus, dialogs and floating panels, and builds what they hold; uwui places and closes them, so that no
  program writes that again. ([ADR-0150](../../adr/0150-layers.md))
- **Where it stands:** beside an element, which it follows; at a point; or *floating*, at a place and of a size of its own. The
  first two take their content's size and turn to the other side where they lack room. uwui keeps every layer within the
  window, and those at a point or floating below the title bar where it draws one. ([ADR-0150](../../adr/0150-layers.md),
  [ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **What it takes from the tree it opens over,** at each frame: its scale, the direction of its lines and its *target*, the window
  or image that it draws on. It closes when the element it stands beside or over goes.
  ([ADR-0150](../../adr/0150-layers.md),
  [ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))

### What closes a layer

- **The person leaves it,** where the layer allows it (`Layer::dismiss`): a press outside, or Escape while the focus is in it, on
  what opened it or nowhere. A press on what opened it is not outside. The layers opened from it close too. The program is
  told, for a layer that it opened. ([ADR-0150](../../adr/0150-layers.md))
- **A modal layer keeps the input:** what is below takes neither the pointer nor the focus. A press outside closes neither it nor
  what is below; only the program closes it, or Escape where the layer allows it. A modal root, a tree that the program adds
  itself (`RootSettings::modal`), keeps the input alike: it takes the focus as it opens and gives it back as it closes.
  ([ADR-0142](../../adr/0142-input-and-focus.md), [ADR-0150](../../adr/0150-layers.md))
- **Either blocks its own target alone:** the other windows go on.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))
- **What dims the window below a modal layer** is a fill that a style sheet gives it (`backdrop`, for the class `modal`), never a
  tree added below it, which agents and screen readers would read. A modal root draws its own.
  ([ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))

### The focus

- **As it opens,** by a key, the program or an agent (within [what an agent may do](agent-acts.md)), a layer gives its first
  element the focus. Opened by the pointer, only a modal one does. As it closes, a focus that it held goes back to what
  had it before. ([ADR-0142](../../adr/0142-input-and-focus.md), [ADR-0150](../../adr/0150-layers.md))
- **A floating panel takes no focus** as it opens, whatever opened it, and gives it to nothing as it closes: it stands beside the
  work, not over it. The F6 key reaches it. ([ADR-0154](../../adr/0154-floating-panels-and-held-keys.md))

### Menus and tooltips

- **Menus behave alike in every program:** uwui moves the focus among their items. A press on an item reaches the program, and
  closes every menu that led to it, unless the item opens a submenu: the program then opens that submenu. A list to choose from
  shows its options as a menu. ([ADR-0150](../../adr/0150-layers.md))
- **A bar of menus** takes the focus from the keys alone, so that a press on it leaves a field its focus. Escape on it, or a
  command of its menus, gives the focus back. ([ADR-0150](../../adr/0150-layers.md))
- **A tooltip** lets the pointer through, and goes as the pointer leaves its element, at a press or a key. Screen readers and
  agents read it as its element's description, never as a text of its own. ([ADR-0150](../../adr/0150-layers.md))

### Floating panels

- **The layer keeps the place that the person gave.** The program reads and sets it (`Ui::layer_place`, `Ui::set_layer_place`),
  and is told as the pointer lets go, not at each move. An agent moves a panel by the same action, `ActionKind::Placed`.
  ([ADR-0150](../../adr/0150-layers.md), [ADR-0174](../../adr/0174-layouts-kept-floating-panels-and-closed-panels.md))

## Decided, not built

The first five come with uwui's first stage
([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md));
until then, all of the above holds. What the keys and the pointer do in a menu stays, and so does a floating panel's focus.

- **A layer is a child of the element that opens it,** a program's as a widget's, and closes with it. It may also stand at the
  top of the window.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **Escape closes a layer, and so does a press outside** unless it is modal: it then keeps the press, and nobody is told. A press on
  what opened it is that element's. As it closes, its owner is told; it stays closed, though builds still give it, until one
  gives it no more. One declared to *ask first* stays open, its owner told.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **A layer takes the focus only if declared to,** a modal one too; never when an agent caused it, nor from a person who types.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **As it closes, the focus goes back** to what had it, else to its owner, unless the person moved it.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **A row scrolled out of view stays while its layer is open,** and the layer keeps its meaning for screen readers and agents.
  ([ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **Across windows,** two things wait for their first use: a dialog that blocks another window than its own, and a menu or a
  tooltip in a window of its own, whose rules will still follow the tree that it opens over.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))

## See also

- [Input and focus](input.md): which tree the pointer reaches, Tab, F6
- [A widget, uwui's or a program's](widgets.md): the palette of commands, notifications
- [Docks, their regions and their kept layouts](dock.md)
- [Who lets an agent in](agent-rights.md): the prompt that stands above every dialog
