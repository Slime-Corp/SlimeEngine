# The user's layer: what a person chose over every look

Concerns: `crates/uwui/src/preferences.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What a person may set that changes any interface of uwui, whatever its look and its code: the size of text, motion, transparency,
contrast, colours, density. What each one reaches, and who gives it. The type is `uwui::preferences::Preferences`.

## How they are given

- **One value, `Preferences`,** holds the size of text, less motion and less transparency. It goes through one door,
  `Ui::set_preferences`, for a host that gives the system's as for a program that gives its user's choice.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md),
  [ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))
- **No host reads the system's yet:** the program sets them, and the last value given holds.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md),
  [ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## The size of text

- **It reaches every text, whoever wrote its size,** a rule or code, as [the last step of its style](styles.md#which-source-wins).
  Icons alone keep theirs, so that they stay in their boxes: a text is an icon when its first font is its style's font of icons
  (`icons.font`). ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **It is a curve,** from the size that the style gives to the size drawn, and not a factor alone: some systems enlarge large text
  less. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **A list's rows grow with it,** by its ratio at the list's own size of text, to a height whole in pixels of the screen. All code
  reads a row's height in one place (`Ui::row_pixels`), so that rows never overlap.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **No other length grows.** Give a box that holds a text a least size, not a fixed one, or the text overflows. A test at 200 %
  finds no text of the `widgets` example cut.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))

## Density and more contrast

- **They reach a style by the themes' names alone.** A theme gives other values under the same names; the rules and the
  [tokens](themes.md) that name them follow. No factor is applied, not even to a token that the density's theme lacks.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **A length or a colour that code writes as a number stays the author's,** exact.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **A program whose own tokens should follow** gives its own themes for each density and for high contrast, or gives them the
  look's values by name in its theme: `mixer_knob_gap $space_m`.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **Durations and plain numbers never change with density.**
  ([ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **The program chooses the look's themes itself,** of colours, high contrast among them, and of density: `Preferences` holds none
  of these. ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))

## Less motion, less transparency

- **Less motion ends every transition at once,** those under way too, and a bar of progress that shows no share stands still.
  ([ADR-0149](../../adr/0149-the-looks-foundations.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **Less transparency makes [the frame that uwui draws around a window](frame-bar.md) solid,** at once.
  ([ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## Not built yet

They come at uwui's [Stage 1](stages.md), unless a rule says otherwise.

### The system's preferences

- **One crate reads them, `uwui-system-preferences`,** with a part for each platform, chosen as it is compiled. uwui's hosts and
  [the engine's platform layer](../engine/engine-host.md) call it; an application never names it.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **What the person sets in the application comes before the system's,** each setting on its own. `Preferences` stays what the
  person chose; the reader combines the two.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **A look follows each of them, and its changes.** Forced colours join `Preferences` with the first code that reads them; light
  or dark and more contrast, when the look becomes [a value](themes.md).
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **Where a platform says nothing:** no preference of light or dark, normal contrast, no forced colours, full motion and
  transparency, text at the look's sizes, not saving power.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **On Linux, the desktop's settings portal is read;** GNOME's own settings where the portal is older than its reduced motion
  (1.21.0). ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **Still open:** whether the first frame waits for the portal, which may hold it 100 ms by not answering, against the budget of
  the start. The crates that the reader needs, `zbus` and `windows`, are put to the owner when it is built.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))

### What each one changes

- **Light or dark, more contrast:** the interface chooses the look's set of values itself. Without a preference of light or dark,
  it takes the one that the look's author chose. The system's accent is not followed.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md))
- **Forced colours,** Windows' contrast themes and the web's `forced-colors`: the system gives a few colours by role, for text and
  its background, selected text and its background, disabled text, links, a button's face and its text.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
  - Any look keeps its shapes and takes these colours. Every colour that names no role gives way, a sheet's as code's; one written
    in code, to the role that pairs with its property, never to nothing.
  - An element whose colour is its content, a swatch, an image, a game's view, may opt out, and what lies below it then does too.
- **Less motion:** a move, a scale, a shape or a blur changes at once; an opacity or a colour keeps a brief fade. A motion that
  lasts stops, and shows a still state that its part gives.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **Less transparency:** glass and backdrops are drawn opaque. A look gives a set of values for it, reached by their names as for
  contrast. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0238](../../adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md))
- **The size of text** follows the system's setting by a curve.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **Saving power,** on battery or in the system's saving mode: effects [lighten](motion.md).
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **The *couch* density,** for a screen across the room, enlarges a whole root, numbers written in code included, by a factor over
  its target's scale, with a theme for the named values. It is built with its first reader.
  ([ADR-0237](../../adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))

## See also

- [Style sheets, an element's own style, transitions](styles.md)
- [Themes, tokens and looks](themes.md): what a component that draws itself reads of these
- [Motion and effects at their lowest cost](motion.md): effects made lighter
