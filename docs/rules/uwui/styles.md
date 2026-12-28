# Style sheets, an element's own style, transitions

Concerns: `crates/uwui/src/style.rs`, `crates/uwui/src/style`, `crates/uwui/src/theme`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What gives an element of uwui its style, which source wins, and how a change of it shows. The modules are `uwui::style` and
`uwui::theme`. An element is of a *kind*, a button or a list; has *classes*, names that its code gives it; and is in *states*, as
hovered or checked.

## A style

- **A style is a typed set of fields,** `Style`, grouped by what a change of them makes again: the layout, the paint, the text.
  Lengths are in logical pixels. Sides and corners are named by the start and the end of a line, never left and right: an
  interface read from right to left mirrors them. ([ADR-0140](../../adr/0140-the-tree-of-elements.md))
- **What sheets may write and what transitions move are generated from that type** (`uwui_macros::Declare`): no second list is
  kept by hand. A field that holds a colour or a number is marked as a colour, a length, a duration or a number, or does not
  compile. ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md),
  [ADR-0232](../../adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## Which source wins

- **Field by field, in this order,** each step over those before it. The code calls it the *mask order*.
  ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md),
  [ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
  1. The defaults of the element's kind.
  2. The rules that select it, in the order of the sheets and of each file: of two that set one field, the later wins, whether
     they name a state or not. Unlike in CSS, a more precise rule gains nothing.
  3. What its code writes outside any state, its *base*, but not a field that a rule naming a state was the last to set.
  4. What its code writes for the states that hold, the last of this list winning: hovered, focused, focus visible, pressed,
     checked, expanded, selected, disabled.
  5. The size of text that [the person chose](preferences.md).
- **So the look's hover still shows over a background written in code.** But a hover written in code alone wins over the look's
  press too: give such an element a press. ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **The defaults** hold the [core's roles](themes.md) as colours, no background and no border. One table, `read_by` in `theme.rs`,
  gives them to each kind, with the list of the fields that it reads.
  ([ADR-0230](../../adr/0230-the-cores-roles-and-each-kinds-defaults.md))

## Rules, in files

- **Rules stay in files, the style sheets:** none is built in Rust.
  ([ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md))
- **A rule selects** by kind, classes, key, states, and the kind or a class of an ancestor, at any depth. Every condition that it
  gives must hold. ([ADR-0141](../../adr/0141-style-sheets-and-themes.md))
- **A rule that names a kind sets only what that kind reads,** else the interface refuses its sheet, as for a wrong type. One that
  names no kind may set anything. A test holds the table to what each kind draws.
  ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md))

## An element's own style, in code

- **One way to write it:** `Element::style(|s| …)`, where the element is made. No constructor takes a style; `Ui::add_root` and
  `Ui::open_layer` take the same function. ([ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **What code sets counts, whatever its value:** a field set to its default still wins over a rule.
  ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **A hover or a press written in code cannot change the element's box:** the compiler refuses the layout, the border's width, the
  text's style and a control's size there. An element that shrank under the pointer would leave it and come back without end.
  ([ADR-0222](../../adr/0222-what-a-theme-is.md), [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **The pointer hovers and presses only the kinds that take it,** a button or a field, not a label or a box. A debug build warns
  once for each kind and state that code writes in vain. ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **An array is set one element at a time:** a width written in code leaves the height to the rules. A sheet writes both. A
  colour, a list or an option, as a shadow, is set whole. ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md),
  [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **Each call keeps its place in the code,** with what it set, for [agents](agent-interface.md) and the live inspector to come.
  ([ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **The marks that controls draw,** ticks and chevrons, are glyphs that the style names with their font (`Style::icons`), else
  plain shapes. ([ADR-0150](../../adr/0150-layers.md))

## What a change makes again

- **Only what a change may touch is styled again:** the element, for its state or its own style; it and all below it, for its
  classes, since rules select by ancestors; everything, for new sheets or themes. It is laid out again only if a field that lays
  out changed, else only drawn. ([ADR-0141](../../adr/0141-style-sheets-and-themes.md))
- **Elements alike share one style, made once:** the same rules, defaults, own style and states of it that hold. So do elements
  whose transitions start at the same frame, from the same colours, towards the same style; one styled again meanwhile leaves the
  others. ([ADR-0141](../../adr/0141-style-sheets-and-themes.md),
  [ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md),
  [ADR-0232](../../adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md))
- **A change of theme has targets of allocations,** for its frame and for those of the transition that it starts, which CI checks
  (the benchmark `ui.tree.look`). ([ADR-0232](../../adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md))

## Transitions

- **A transition is declared in the style:** how long a change takes, and along which curve. The look declares them where they
  help; a program's sheet changes or removes them. ([ADR-0149](../../adr/0149-the-looks-foundations.md))
- **It moves every colour that the style holds, its opacity, and the height of a section that opens or folds.** An element styled
  again on the way starts anew from what it shows. ([ADR-0149](../../adr/0149-the-looks-foundations.md),
  [ADR-0232](../../adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md))
- **An opacity multiplies the alpha** of all that the element and its descendants draw: parts that overlap show through each
  other, until [groups are drawn apart](motion.md). ([ADR-0149](../../adr/0149-the-looks-foundations.md))

## Not built yet

They come at uwui's [Stage 1](stages.md).

- **A rule for a [part](parts.md) of a component** sets only what that part reads.
  ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md))
- **A sheet's hover or press cannot change the element's box** either, once rules are typed for each state. Until then, nothing
  checks it. ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))
- **A sheet reaches the kinds of any crate,** by a name with the crate's prefix, `mixer.knob`, and sets their own typed properties
  under the word `own`: `own sweep=200`. uwui's kinds keep their names, so that today's sheets still reach them. A name that no
  crate declares is refused at its line.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **A theme may add a group of fields of its own to a style.** Sheets take it once the theme names its type, and its colours are
  listed as the core's are, for transitions. ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md))
- **Constructors of elements get new names;** what is written within `style` stays.
  ([ADR-0231](../../adr/0231-an-elements-own-style-written-in-code.md))

## See also

- [Themes, tokens and looks](themes.md): the values that rules and code name; a sheet at fault
- [uwui's documents in KDL](documents.md): how a sheet is written
- [The time that motion reads](time.md): the clock of a transition
- [Input and focus](input.md): when a focus is visible
- [Who lets an agent in](agent-rights.md): its prompt, which takes only its fonts from a program's rules
