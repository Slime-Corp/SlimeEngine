# 0392. uwui's own colour: closed, each number named as the screen's or as light's

- Status: Accepted; supersedes in part
  [0238](0238-tokens-typed-named-in-code-declared-by-each-crate.md) (the value of a token of colour)
- Date: 2026-12-26

## Context

uwui gets a colour of its own, `slime-color` staying in the engine; its type and first meaning are
decided here, and built at M6d.11
([ADR-0296](0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)). The
colour model's other types and its one way to blend come at uwui's Stage 1; wide gamuts and floats with HDR
images, after the 1.0 ([ADR-0234](0234-uwuis-colour-model-before-its-api-is-stable.md),
[ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)), once the core is
frozen: the type must not break then.

- A colour's numbers have two meanings: *encoded*, as `#4C8DFF`, design tools and the web write them;
  or *linear*, in proportion to light. Half grey is 0.5 in one, 0.21 in the other. Today uwui names the
  engine's `LinearColor`, four public linear numbers.
- uwui uses both: themes are written encoded, mixed in OKLCH; the canvas blends encoded values;
  transitions mix linear ones.
- The color well edits the engine's lights in linear numbers, which its fields show
  ([ADR-0152](0152-the-dev-overlay-on-the-engines-interface.md)): 0.5 typed for a light is stored 0.5.
- Elsewhere, read on 2026-12-26: Flutter broke its API in 2024 to leave 8 bits a channel for a wide
  gamut; Bevy split its colour in 0.14 because its format, checked and converted at run time, surprised;
  Iced and GPUI show encoded numbers in public fields; SwiftUI's resolved colour is linear and extended.

## Decision

The owner's decision of 2026-12-26.

**One type, `Color`, whose fields are private.** It is made from and read as numbers that each function
names, encoded or linear, in 8 bits or in floats; nothing converts without being asked. Its opacity is
straight.

**Its first meaning.** A colour of sRGB's primaries and white, without bounds: 1.0 is SDR white, above it
is brighter, and a number below 0 or above 1 may lie outside sRGB's gamut. Beyond 0 to 1, the encoding is
sRGB's curve, mirrored below 0, as CSS and Apple define it.

**What it stores is no promise:** neither its layout nor its size is documented. It stores four linear
`f32` at first, as today, so that M6d.11 changes no image. A later version may store more, the space of a wide
gamut for one, without breaking a program.

**What it promises for good:** linear numbers given are read back the same to the bit, and so are encoded
numbers of 8 bits; a test holds both. The color well leans on the first.

**M6d.11 changes the type alone:**

- What the canvas draws, and how it and transitions mix, stay as they are until uwui's Stage 1. The
  canvas still cuts what lies below 0, and above 1 where it encodes: the type's documentation says so.
- The color well's fields stay linear. What they show to an application is Stage 1's to decide.
- The kind of a token of colour, today the empty type `theme::Color`, becomes this type, its value too
  in place of `LinearColor`, so that uwui has one `Color`.
- OKLCH, in which the themes compute, moves from `slime-color` into uwui's colour: nothing of the engine
  uses it.
- The engine converts at its bridge, through the linear numbers (ADR-0296).

Which crate holds it, and its name, are M6d.10a2's.

## Alternatives considered

- **Encoded numbers in public fields,** as Iced and GPUI: familiar and short, but a light's 0.5 shows
  0.735 in the editor, or each edit rounds the channels that nobody touched, unless the bridge works
  around it; and the form is frozen at the 1.0.
- **The engine's type copied,** linear and public: nearly nothing to do, but who writes an interface
  thinks in encoded numbers, and the form is frozen too.
- **A colour that carries its space,** as CSS and Flutter: ready for wide gamuts, but every reader has
  several cases to handle for what no program shows yet. A closed type leaves room for it.
- **The crate `color` of Linebender,** 0.3.3: complete and well made, but a crate below its own 1.0 in the
  API of a core that promises not to break.

## Consequences

- A colour is a little longer to write and to read than `color.r`.
- Encoding a colour when it is drawn costs what it costs today; if a measure shows it, what the type
  stores changes alone.
- The sRGB curve is written in both repositories.
- E1b's prototype, thrown away, keeps `LinearColor`.

## Validation and reconsideration

Read: the uses of `LinearColor` in uwui's crates, the canvas's encoding, the color well, the inspector's
edit of a colour; the frameworks' sources and documents. Not built: that one type serves as a token's kind
and its value; if the compiler refuses it, the kind takes another name. Another decision is justified if E1
shows that the element's contract asks something of a colour.
