# The look of uwui's tests

A small look that uwui's tests read and that the example of `uwui-desktop`, `application`, draws in.
uwui holds no look for a program to take: each program has its own
([ADR-0356](../../../../docs/adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)).

| File | What |
|---|---|
| [`tests.style.kdl`](tests.style.kdl) | The style sheet: the parts that the example shows, and a rule of each kind that a sheet can hold |
| [`base.theme.kdl`](base.theme.kdl) | The scales, and the core's roles, named after a theme of colors |
| [`dark.theme.kdl`](dark.theme.kdl), [`light.theme.kdl`](light.theme.kdl) | A theme of colors, stacked on the base |
| `Geist.ttf`, `GeistMono.ttf` | Geist and Geist Mono 1.7.0, the variable fonts of their upright faces, unchanged but for their names |
| [`Geist.OFL.txt`](Geist.OFL.txt) | The license of both, the SIL Open Font License 1.1 |

The fonts came from the NixOS package `geist-font` 1.7.0, and their license from
`https://raw.githubusercontent.com/vercel/geist-font/1.7.0/OFL.txt`
([ADR-0133](../../../../docs/adr/0133-font-files-under-the-open-font-license.md)). Their SHA-256:

| File | SHA-256 |
|---|---|
| `Geist.ttf` | `5ae613ae6661671a382974c6f3790426444716913acc3bc93da0ec71c1c51058` |
| `GeistMono.ttf` | `d4fdd6f366b2b7d5a7ba6ca80ba6760ee9774bbc1db79824a5e9324ad3c4c7bb` |
