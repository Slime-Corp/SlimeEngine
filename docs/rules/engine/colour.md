# The engine's colours: one linear type, and its bridge to uwui's

Concerns: `crates/slime-color`, `crates/slime-devui/src/values.rs`

How the engine's API names a colour, who checks it, where its type lives, and how it meets the colour of uwui, the
user-interface library. The type is `slime_color::LinearColor`.

- **One type for every colour of the engine's API,** `LinearColor`: red, green and blue in proportion to light, without an
  upper bound, and a straight opacity, not multiplied into them. The colours of pickers, palettes and the web are *encoded*
  instead, by sRGB's curve: taken for linear ones, they show washed out and too bright, and no error says so.
  ([ADR-0045](../../adr/0045-one-linear-color-type.md))
- **An encoded colour has one way in:** `LinearColor::from_srgb8` converts it where it enters the program, and no second type
  carries it further. Textures of colours keep an sRGB format, which the GPU decodes.
  ([ADR-0045](../../adr/0045-one-linear-color-type.md))
- **The field checks, not the type.** Each field that holds a colour says which values it takes and whether it reads the
  opacity, and checks its own range: a colour that clears a target of floats may be negative, a sky's must fit in 16-bit
  floats. ([ADR-0045](../../adr/0045-one-linear-color-type.md))
- **`slime-color` depends on no crate,** and lies below every crate that holds a colour, so that a world holds colours without
  the GPU layer; its tests alone name `slime-math`. It holds the type and sRGB's curve; its licence is MIT OR Apache-2.0. Neither `slime-render` nor `slime-app`
  gives the type again: a game names `slime-color` itself.
  ([ADR-0084](../../adr/0084-what-the-world-draws.md))
- **sRGB's curve is two tables of constants,** the linear value of each byte and where each byte begins, so that a cooked texture and one made in code
  have the same bits on every system. Refused: `powf`, which each system may round its own way; and `slime-math`'s `pow` called from there, a dependency, under the
  engine's licence, for a crate that has none and is free to all. Checked by the crate's tests, which compute the tables again with that `pow`.
- **uwui has [a colour of its own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/colour.md),** and `slime-color` stays in the engine, so that the crates that hold and
  read levels and saves depend on nothing of uwui's. sRGB's curve is written on both sides.
  ([ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md),
  [ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **The engine converts where a colour crosses,** through linear numbers, which keep their bits: today in the dev overlay's
  colour wells alone. No engine crate below the [bridge](engine-host.md) of `slime-app` names uwui's colour.
  ([ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md),
  [ADR-0392](../../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md))
- **The name `LinearColor` and its fields `r`, `g`, `b` and `a` stay:** scenes, as text or cooked, and the dev overlay read
  colours by them. `slime-reflect` describes the type by hand, since `slime-color` depends on nothing; a test compares the
  description and the values with a file kept for it.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## See also

- [Light](lights.md), [Materials](materials.md): which values their colours take
- [From light to the image](hdr-image.md): how linear colours reach the screen
- [Reflection](reflection.md): types described by hand
