# slime-look

The editor's look: the fonts, the icons, the style sheet and the themes of the engine's editor and
of its dev overlay (`docs/adr/0148-widgets.md`), given to uwui, which draws in them.

## Role

- `register_fonts` gives an interface the look's fonts, Geist, Geist Mono and Lucide's icons, and
  `icon` the character of an icon, by its name.
- `style_sheet` gives the look's rules, and `themes` its values, stacked: a base of scales, a theme
  of colors, dark, light or high contrast (`Colors`), and a compact one (`Density`).

uwui holds no look of a program's (`docs/adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md`).
The editor, the dev overlay (`slime-devui`), the `widgets` example and the benchmarks draw in this
one; a game that draws none of them carries nothing of it, which `scripts/check.sh` checks on the
game built for shipping.

## Its files

They are in `look/`, whose README gives each file's source, its license and its SHA-256. A program
that builds the look in ships the licenses of its fonts, `Geist.OFL.txt` and `Lucide.LICENSE.txt`,
beside it.

## Depends on

`uwui`, whose fonts, style sheets and themes it fills. Its tests: `tracing`, and `uwui-agent` for
the prompt that asks whether an agent may drive a program.

## Must not

- Be named by a crate that a shipped game links: the editor's fonts and rules would weigh on it.
- Draw or lay out: a look is values and rules, which uwui reads.
