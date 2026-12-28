# Text laid out and drawn, and its fonts

Concerns: `crates/uwui/src/text`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How uwui turns a text into letters on the screen, and which fonts it takes. *Shaping* gives a text its *glyphs*, the shapes that
fonts draw: a letter, several joined, an emoji. The module is `uwui::text`; text that a person edits is in [Fields](fields.md).

## Laying out

- **Every writing system, right to left included, and emoji in colour.** The crate parley shapes, orders and breaks text; its
  feature `complex-scripts` stays on, for without it Thai does not break between its words.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0190](../../adr/0190-uwuis-requirements.md))
- **All of it on the processor, without a window or a GPU.** The types of parley, of fontique, which finds fonts, and of swash,
  which draws glyphs, stay inside `uwui`. Text is a module there until a second user asks for a crate.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **uwui cuts a text to its box itself,** which parley does not do. The text ends in `…`, and what is left of it is shaped
  again: an Arabic letter before the cut takes its final form. ([ADR-0136](../../adr/0136-the-interfaces-text.md))
- **A text laid out is shared, not copied:** the display list holds the one that the cache of texts keeps. The cache copies it
  only to break its lines again, for another box, while a list still holds it. Past the cache's budget of memory, the texts used
  least recently leave. ([ADR-0136](../../adr/0136-the-interfaces-text.md),
  [ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))

## Fonts

- **A style names its fonts, in order of preference:** its *stack*. A font is never left to the system's fallback alone, which
  can cost a hundred times one that is named. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **The system's fonts are for a program that asks** (`Fonts::with_system_fonts`), as the editor does for the writing systems
  that it does not ship. A game never asks: it ships the fonts that it draws with, as its assets. On Linux, fontconfig is opened
  as the program runs, not linked. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md), [ADR-0136](../../adr/0136-the-interfaces-text.md))
- **A font that the system found is kept for its writing system and the text's language,** and named after the stack's own for
  those letters alone. Named for the whole text, it would draw other writing systems too, and the order of texts would change
  their fonts. ([ADR-0136](../../adr/0136-the-interfaces-text.md))
- **No face is made up:** where a family lacks the italic or the weight asked for, its closest face draws.
  ([ADR-0136](../../adr/0136-the-interfaces-text.md))
- **Each font file has its licence beside it,** and a program that embeds or ships the font puts that licence beside itself. The
  change that adds a font records it in [`docs/dependencies.md`](../../dependencies.md); no tool checks it, its review does.
  Which licences are allowed is [the engine's page](../engine/dependencies.md).
  ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **Tests lay text out with fonts held in the repository,** parts of Noto's, so that the results are the same on every machine.
  `scripts/subset-fonts.sh` makes them again. A font cut down takes another name if its licence reserves its own.
  ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md), [ADR-0136](../../adr/0136-the-interfaces-text.md))

## Drawing the letters

- **Glyphs are not hinted,** that is, bent to fit the pixels: hinting changes their shapes from one size to the next. The owner
  chose so from images. ([ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **A glyph's origin is on a whole pixel or at one of three places before the next,** along the line; its baseline is on a whole
  pixel. The corner of a text is rounded to a whole pixel as it is drawn, so that the images of its glyphs show pixel for pixel.
  ([ADR-0136](../../adr/0136-the-interfaces-text.md), [ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))
- **A glyph's image is named by its key:** its face, its number there, its size, its place between two pixels, and what the
  image holds, *coverage*, how much of each pixel the glyph covers, or colours. Distance fields, for effects on letters, will
  come as another kind. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0136](../../adr/0136-the-interfaces-text.md))
- **These images lie in the *atlas*,** pages of textures that `uwui-render` keeps within a budget of memory, coverage and
  colours apart. Past it, the glyphs of a kind that no draw asked for the longest leave first, one by one, never those of the
  draw under way; then the pages, of either kind, that this draw does not read. A glyph that still finds no room is left out and
  counted, with a warning the first time. ([ADR-0139](../../adr/0139-text-drawn-and-the-display-list.md))

## Not built yet

### Translation

It comes with uwui's [first stage](stages.md), but for Fluent. Until then, a label is a plain string.

- **A text shown is a message or a literal,** never a bare string. A message has an identity, and the arguments that a plural or
  a name needs. A literal is marked as one, for what is never translated: a file's name, what a user typed.
  ([ADR-0284](../../adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md))
- **An application has a locale,** by which its numbers are read and written: a field takes its decimal separator.
  ([ADR-0284](../../adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md))
- **A fake language of test runs in CI:** it shows every message longer and changed, so that a text written in place of a
  message shows, and a text cut short.
  ([ADR-0284](../../adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md))
- **Fluent, a system of translation, comes before uwui's 1.0,** with its catalogues and the tools that extract messages:
  plurals, the formats of dates and numbers, the language changed live. Until then, a message shows its English source. Its
  crates are put to the owner then, as a dependency. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0284](../../adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md))

### The rest

- **Several styles in one text** come at uwui's Stage 4. Until then, a text has one.
  ([ADR-0136](../../adr/0136-the-interfaces-text.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **An element in a line of text** is one character, U+FFFC, whose room is the element's. Erasing takes it whole, and an input
  method sees one character. The same character typed, pasted or given by an agent names no element. A later stage builds it,
  unless [M6d.10b](../../plan/m6d.10b.md) brings it sooner; the first leaves its types room.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **Text shown may be selected and copied,** across elements, as the application chooses.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **For Android and the web, fonts come without the system's:** given as bytes, loaded when a text first needs them, with a
  fallback for each writing system. ([ADR-0181](../../adr/0181-uwuis-scope.md))

## See also

- [The canvas and its display list](canvas.md)
- [The user's layer](preferences.md): the size of text that a person asks
- [The editor's look](../engine/editor-look.md): its fonts and its icons
- [Input methods](input-methods.md)
