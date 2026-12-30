# The dev overlay and its panels

Concerns: `crates/slime-devui`

The dev overlay is a set of panels that float over a program's view, for whoever works on that program: what a frame costs, the
settings of the views, the entities of the world. It is the crate `slime-devui`; the games show it, and the examples `world`
and `scene`.

## Its place

- **It is a tool, in development builds only.** A game takes `slime-devui` behind its feature `development`, as the
  [development channel](engine-channel.md). Its build for shipping holds neither the panel that edits the world, nor the editor's
  look and fonts that the overlay wears, but for [one line of the open world's](../../debt.md): `scripts/check.sh` checks it on *Hunna Wood*. Statistics for players belong to the
  game's own interface. ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))
- **A program that shows a world gets every panel by one line,** `WithPanels` around its own [`Show`](presentation.md): the panels,
  their keys and what they change are written once. *Hunna Wood* keeps a copy of its own until it leaves.
- **Its panels are part of the program's [one interface](engine-host.md),** above the program's own elements, never a second
  interface. So a press on a panel never reaches what lies below it, and agents and screen readers read the panels as they do the
  rest. ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))
- **It leaves the game its keys.** Tab stays the game's until F6 gives a panel the focus, and a button or a slider that was
  clicked [takes no key](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/input.md); a field, or an open list, does.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md),
  [ADR-0153](../../adr/0153-tab-and-f6-in-a-games-interface.md))
- **It uses its own fonts alone,** never the system's. ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))

## What its panels do

- **They change nothing in the world themselves.** The world panel gives each edit as a [command](simulation.md), which the
  program sends from `Presentation::update`, so that the same frame's image shows it. A refusal comes back to the panel, which
  shows it. ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md),
  [ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **The program builds them in `Presentation::extract`,** which reads the world, and draws them in `render`, which does not.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **They know no component by its type.** Each is listed and edited through [reflection](reflection.md), a game's as the
  engine's; a value out of its field's range is refused. ([ADR-0081](../../adr/0081-stage-5a-the-world.md))
- **A field changes a value only when the person changed it:** giving it the focus, or passing over it with Tab, writes nothing.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **A text is set as it is committed,** not at each key: one command for a name typed.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))
- **The list of entities builds only the rows that show,** whatever the size of the world, and its frame has
  [a budget](quality-bar.md). ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **They neither undo, nor add, remove or save components:** that is the editor's work.
  ([ADR-0081](../../adr/0081-stage-5a-the-world.md))
- **The editor builds on them:** a change here shows there. The world panel, without its list, shows there the components of the
  entity selected, until [the inspector](editor-level.md) replaces it, built on the same editors of values.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0167](../../adr/0167-the-hierarchy.md))

## See also

- [The engine, a host of uwui](engine-host.md): how an interface receives events and is drawn
- [The engine's colours](colour.md): what the picker of colours will convert
- [Fields and secrets](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/fields.md), [A widget](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/widgets.md): the numbers, lists and colour wells that the panels use
