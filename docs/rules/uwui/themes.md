# Themes, tokens and looks

Concerns: `crates/uwui/src/theme.rs`, `crates/uwui/src/theme`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Where an interface's colours, lengths and durations come from, how code names them, and whose look a program wears
(`uwui::theme`).

A *theme* is a document of named values: `accent`, a colour; `space_m`, a length. A [*style sheet*](styles.md) is a
document of rules, which give values to the elements that they select. A *look* dresses a whole interface: its themes,
its style sheets, its fonts with their icons.

## A theme's values

- **A rule names a theme's value,** `$accent`, in place of a value of its own. So a dark theme and a light one share one
  style sheet, and the program changes its theme while it runs, the rules unchanged.
  ([ADR-0141](../../adr/0141-style-sheets-and-themes.md))
- **A value may name another, or compute a colour from others:** mixed, lighter, darker, of another opacity. It is
  computed in OKLCH, a space where equal steps look equal whatever the colour.
  ([ADR-0149](../../adr/0149-the-looks-foundations.md))
- **Themes stack,** the look's first, then a project's, then a user's. A later value replaces an earlier one of the same
  name, and the values that name it follow: a theme of one value, `accent`, changes every colour that the look computes
  from it. ([ADR-0149](../../adr/0149-the-looks-foundations.md))
- **Themes or sheets at fault are refused, and the interface keeps the style it had.** The error names the document and
  the place of the fault. ([ADR-0141](../../adr/0141-style-sheets-and-themes.md),
  [ADR-0149](../../adr/0149-the-looks-foundations.md))

## Tokens: a theme's values named in code

- **Code names a theme's value by a *token*,** `Token<Color>`, in place of a literal. A change of theme styles the
  elements again without running the interface's code.
  ([ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **A token is a colour, a length, a duration or a number,** each a type of its own: a duration given to a padding does
  not compile. A theme that gives a token a value of another kind, a number that is not finite or a negative duration is
  refused. Texts have no token until code needs one.
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A token that the themes lack takes its fallback,** a value or another token that its author writes, with a warning;
  never a panic. ([ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **A crate lists its tokens, and the program declares each list once** to its interface (`Ui::declare_tokens`). A token
  that no list declared takes its fallback, whatever the themes give.
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **An application's own tokens start with its name,** `magnolia_`, so that they never meet the look's. A name declared
  again with another kind or fallback is refused: to replace a value, stack a theme that gives it.
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **Seven colours are the core's *roles*,** tokens that every interface has: `canvas_text`, `gray_text`, `button_face`,
  `accent`, `highlight`, `highlight_text`, `focus`. [Components](styles.md#which-source-wins) take their default colours
  from them. Their fallbacks serve a look that lacks one; they are not a look.
  ([ADR-0230](../../adr/0230-the-cores-roles-and-each-kinds-defaults.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))

## Whose look

- **uwui takes in one look, its own; every other belongs to its program:** the editor's to the engine, Material 3
  Expressive to Opium, in a crate of its own. Glass is a [material](motion.md) of uwui's, which any program lays on its
  panels; no theme is named so. ([ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **Until [Stage 1](stages.md) brings that look, uwui has none.** Its tests and its desktop host's example draw in a small
  one of their own, `crates/uwui/tests/look`, which no program takes.
  ([ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))

## Not built yet

All of it comes with [uwui's Stage 1](stages.md), but for the catalogue.

### Looks

- **A look is one value:** a theme's values, its rules and its components' [parts](parts.md), with its fonts and icons.
  It holds values for light, dark and high contrast; the densities apply over any look. It is built in code, or read
  from texts that the host gives, a game's or a mod's. ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **uwui's own is sober:** light, dark and of high contrast, in three densities, compact, comfortable, and couch for a
  screen across the room. It is a program's start, enough for a small tool, and what CI checks contrasts, states and
  sizes of text on. It imitates no system's look; its fonts are Geist and Geist Mono, its icons Lucide's, those used
  alone embedded; it has no sounds. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **Each root names its look when it is made, or names none;** none is chosen in silence. A *root* is a tree of
  elements, a window's for one. An application gives the look to [the call that starts it](start.md), a host that embeds
  uwui with each root. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **A component works without any look.** It keeps its behaviour, its focus and its meaning, and draws only what its
  program gives it, the focus ring apart: what a game asks. Until then, an interface given no theme draws in the roles'
  fallbacks. ([ADR-0230](../../adr/0230-the-cores-roles-and-each-kinds-defaults.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **A root's look may be replaced while it runs,** its state kept: only the parts are made again. A [layer](layers.md)
  that uwui opens over the root, a menu, a dialog, has the root's look and follows it.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A look that does not read is an error given to the host,** which names another. A replacement that does not read
  leaves the root's look in place, with its error.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **What stacks over a look,** from the bottom: the application's themes and style sheets, the element's own style in
  code, what [the person chose](preferences.md). A higher layer's values replace a lower one's by their names; its rules
  add, in order. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A catalogue of the community's themes** comes later, in a repository of its own.
  ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md))

### Tokens and checks

- **The look declares its names as tokens** once it is a value.
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **Three more roles,** `canvas`, `button_text` and `link_text`, and a colour for selected text come with [forced
  colours](preferences.md), which read them. Until then a field's selected text keeps the text's colour.
  ([ADR-0230](../../adr/0230-the-cores-roles-and-each-kinds-defaults.md))
- **A component that draws itself reads tokens as it draws,** in the same way as [live values](state.md): a change of
  theme draws it again without running the interface's code. Until then, only an element's own style reads tokens.
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md),
  [ADR-0242](../../adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md))
- **A test kit for looks** draws a look's components in each state, density and direction of writing, and under forced
  colours. It checks that their parts keep to their contracts and that each token is given, and flags the literal
  colours of code, which stay possible. ([ADR-0222](../../adr/0222-what-a-theme-is.md),
  [ADR-0223](../../adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))

## See also

- [Style sheets, an element's own style, transitions](styles.md): which source of a style wins
- [uwui's documents](documents.md): how a theme is written
- [uwui's colour](colour.md): what a token of colour becomes
