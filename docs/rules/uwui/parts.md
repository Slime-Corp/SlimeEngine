# What draws a component, and who may replace it

Concerns: `crates/uwui`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

A *component* is a widget with a behaviour: a button, a switch, a list to choose from. Its *parts* are the named pieces
that draw it: a slider's track and its thumb. This page says what stays the component's, and what a [look](themes.md) or
a program may change. The crate is `uwui`.

Nothing of this page is built. Today uwui's code fixes each component's pieces, and a [style sheet](styles.md) changes
their colours, sizes, corners and icons alone.

## Not built yet

All of it comes with [uwui's Stage 1](stages.md), but parts in files.

### What stays the component's

- **What it does.** Its behaviour, its state, its focus, its keys, its meaning to screen readers and the area that the
  pointer hits stay on its root element. The application's code, and what a screen reader says, are the same under every
  look. ([ADR-0222](../../adr/0222-what-a-theme-is.md))
- **Its parts are drawn alone:** they take no input and carry no meaning. One exception: a part that is itself a
  component, and that the component names, as a box that scrolls names its scroll bars. It keeps its own input and
  meaning, and its own parts come from the look too. ([ADR-0222](../../adr/0222-what-a-theme-is.md))
- **Its box does not depend on being hovered or pressed,** so that a part that shrinks under the pointer cannot make it
  leave and come back without end. ([ADR-0222](../../adr/0222-what-a-theme-is.md))
- **uwui draws the ring of the focus,** around the part named `focus`, or else around the root. No look can lose it. How
  a game shows the focus its own way is still to design; the ring stays wherever nothing else shows it.
  ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))

### Parts

- **They are a tree of named pieces, built in Rust;** in [files](screens.md#later) once the engine's mods ask for it,
  before the engine's Stage 8.
  ([ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))
- **States reach them through rules.** A rule names a part, and the states of the component in which it applies; no code
  of the look's runs when a state changes. A sheet that styles a part draws a box there, in place of the component's own
  drawing. ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **The component gives each part its box,** a moving part's too: only it knows where its needle points. A value that
  moves, a slider's or a bar's progress, is read as the part is drawn: no code that builds the interface runs again for
  it, at any frame. ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **The application's content enters through *slots*,** which the parts place where they like: a button's label, a
  switch's icon. ([ADR-0222](../../adr/0222-what-a-theme-is.md))
- **Any crate declares its components' parts,** as uwui does its own. A sheet that names what no crate declares is
  refused at its line.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **What uwui opens itself becomes parts too:** the tooltip, the palette of commands, the notifications, the colour
  picker. Until then they are containers that a look styles by their classes, and without a look they draw no box.
  ([ADR-0230](../../adr/0230-the-cores-roles-and-each-kinds-defaults.md))
- **A component's parts, states and slots are uwui's API,** under its versioning: a look written for one version names
  them. ([ADR-0222](../../adr/0222-what-a-theme-is.md))

### Who may replace them

- **A game or a program replaces a component's parts from its own crate.** uwui's own look is written the same way.
  ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))
- **They are replaced whole, never merged:** the parts that a higher [layer of the stack](themes.md) gives for a
  component take the place of the lower one's. Rules still reach parts by their names across layers: a look's rule
  styles a part of the same name among the application's parts, and the higher layer wins field by field.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A component for which a look gives no parts takes uwui's,** styled by the look's values and rules: a look may be
  values alone. ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A part that the component needs** for its geometry, as a slider's track to read the pointer's value, is named in the
  component's contract. When the parts lack it, the component uses its own box.
  ([ADR-0222](../../adr/0222-what-a-theme-is.md))
- **Parts that break the contract fall back to uwui's:** a slot left out, or parts that do not read. The development
  tools note it; nothing panics. ([ADR-0222](../../adr/0222-what-a-theme-is.md))

### Cost

- **What parts cost in a list is measured as they are built,** against the budget of a list's frame: the benchmarks
  `ui.tree.list.100k` and `editor.hierarchy.100k`, whose rows hold buttons.
  ([ADR-0222](../../adr/0222-what-a-theme-is.md))

## See also

- [Themes, tokens and looks](themes.md)
- [Screens in Rust; in files for games](screens.md)
- [Motion and effects](motion.md)
