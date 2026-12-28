# uwui's colour, blending and HDR

Concerns: `crates/uwui`, `crates/uwui-render`

How uwui names a colour, how colours mix on the screen, and what is decided for displays and images that show more than sRGB,
the usual range: *wide gamuts*, colours more saturated, and *HDR*, light brighter than white. The crates are `uwui` and
`uwui-render`.

A colour's numbers have two meanings: *encoded* by sRGB's curve, as design tools and the web write them (`#4C8DFF`), or
*linear*, in proportion to light. Half grey is 0.5 in one, 0.21 in the other.

- **uwui's API names the engine's colour,** `slime_color::LinearColor`, linear, until [its own](#uwuis-own-colour) exists.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **The interface blends encoded colours** into a target of 8 bits a channel, as design tools and browsers do: text has the
  same weight on a light and on a dark background, and an opacity looks as it does in the designer's tool. The canvas,
  which draws the interface, encodes a colour, then multiplies it by its opacity, before it mixes; it cuts numbers below 0,
  and above 1 where it encodes. Into a target of floats, which tests alone use, it still blends linear colours.
  ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **Transitions mix linear numbers.** Neither they nor the canvas change how they mix before Stage 1, below.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **The colour well's fields of red, green and blue are linear:** 0.5 typed for a light is kept as 0.5. Its hue, its
  saturation, its value and its hexadecimal code are those of the encoded colour, as in every picker.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md),
  [ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))

## Not built yet

### uwui's own colour

It is built at [M6d.11a](../../plan/m6d.11a.md), before uwui's code leaves for its own repository, so that it leaves free
of the engine's crates.

- **One type, `Color`, its fields private.** It is made from and read as numbers that each function names, encoded or linear,
  in 8 bits or in floats; nothing converts without being asked. Its opacity is straight, not multiplied into the rest. The
  crate `uwui-types` holds it, and `uwui` gives it again in `uwui::color`.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **What its numbers mean at first:** sRGB's primaries and white, without bounds. 1.0 is *SDR white*, the white of an ordinary
  interface; above it is brighter; a number below 0 or above 1 may lie outside sRGB's gamut. Beyond 0 to 1, the encoding is
  sRGB's curve, mirrored below 0, as CSS defines it.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **What it promises for good:** linear numbers given are read back the same to the bit, and so are encoded numbers of 8 bits.
  A test holds both. ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **What it stores is no promise:** its documentation gives neither its layout nor its size. It stores four linear `f32` at
  first; a later version may store more, for a wide gamut, without breaking a program.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **uwui has one `Color`.** It takes the place of `LinearColor`, and of the empty type `theme::Color`, the kind of a
  [theme's token](themes.md) of colour; if the compiler refuses one type for the kind and its value, the kind takes another
  name. OKLCH, the space in which themes compute, moves into it.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **No image changes with it.** The canvas still cuts the numbers named above, and the type's documentation says so.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))

### At uwui's Stage 1

They come before the core is frozen, so that no later screen breaks its API ([the stages](stages.md)).

- **One way to blend:** encoded colours on every target, floats too, values beyond 0 to 1 continuing the curve, so that a theme
  looks the same on SDR and HDR outputs and on every [tier of hardware](../engine/tiers.md). How transitions mix is checked
  against it in the same milestone.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **The types that describe colours,** for every surface, image and [plane](outside.md): the primaries, the transfer function,
  the luminances with the reference white, the display that the content was mastered on. They can be extended, on the model of
  Wayland's protocol. What changes at each frame (HDR10+, Dolby Vision) stays with the plane that carries it.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **What the colour well's fields show to an application** is decided then.
  ([ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))

### With HDR images, after uwui's 1.0

- **The display's headroom,** how far above SDR white it can go, is read live and applied once, at the end of the frame, so
  that when it changes, nothing already drawn and kept is drawn again.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **The host gives the output's description and headroom,** and their changes. On Wayland, uwui's own surface never gets a
  second object of the colour-management protocol: the driver's swapchain holds one already, and two are an error.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md))
- **Floats only while the content asks.** A window composes in 16-bit floats, twice the memory and the bandwidth, only while it
  shows content beyond the output's SDR range or gamut, on every tier; in 8 bits otherwise. Images kept for groups of elements
  hold values above 1 uncut. On Windows, a wide gamut goes through scRGB.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Wide gamuts.** A theme's colour may lie outside sRGB, written as a function; an image tagged Display P3, or with an ICC
  profile, shows right; CI's check of contrast is defined for such colours.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **[Glass](motion.md) over HDR content:** by default, what lies behind is brought down to SDR white before it is blurred, so that glass
  keeps its look beside highlights. ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md))
- **HDR images** come after the 1.0. A gain map, which tells how much brighter each part may show, is kept apart from its base
  image and applied at the live headroom.
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## See also

- [The engine's colours](../engine/colour.md), and where they become uwui's
- [Themes, tokens and looks](themes.md): colours in documents
- [The canvas and its display list](canvas.md)
- [Content from outside the tree](outside.md): videos
