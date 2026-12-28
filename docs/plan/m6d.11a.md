# M6d.11a — What the move needs, made here

First half of the move of uwui to [its repository](https://github.com/Slime-Corp/uwui); [M6d.11b](m6d.11b.md) is the second.

- **Goal.** uwui builds and passes its tests, copied alone, without a file of the engine's.
- **Delivers.**
  - `uwui-types`, one crate below the core: `slime-input`, `uwui-time` and uwui's colour, which `uwui` gives again as `input`, `time` and `color`
    ([ADR-0407](../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)).
  - uwui's own `Color`, closed, in place of `LinearColor` and of the token's kind `theme::Color`, OKLCH moved into it, no image changed
    ([ADR-0392](../adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md)). `slime-color` stays in the engine, which converts at its bridge
    ([ADR-0296](../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)).
  - `uwui-channel` warned of its closed public enumerations, as [the debt](../debt.md) says, then renamed `uwui-agent-channel` ([ADR-0408](../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)).
  - The editor's look, `uwui::look` and the feature `editor-look`, in a crate of the engine's, which the editor, the dev overlay, the benchmarks and the examples
    name; uwui's tests and its desktop host's example take a small style sheet of their own
    ([ADR-0356](../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)).
  - Copies of what uwui's tests read by their paths: `crates/slime-assets/tests/common/damage.rs`, and `interface.style.kdl`, `dark.theme.kdl` and
    `light.theme.kdl` of `examples/assets/ui`.
  - The other way, for `slime-app`'s tests of its drawing of uwui with wgpu, `canvas_wgpu.rs` and `drawing_wgpu.rs`, which take the scenes, the tests and the
    reference images of `crates/uwui-render/tests` by their paths: a copy, named after uwui's commit that it comes from, until the engine leaves wgpu
    ([ADR-0406](../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)).
  - What names these crates by their paths, under the new names: `scripts/check.sh`'s lists of what each crate may depend on, `scripts/compile-times.sh`, which edits
    a file of `slime-input`'s, and the paths that start `.github/workflows/compositors.yml`.
  - A check that copies uwui's crates alone into an empty folder, then builds and tests them.
- **Out of scope.** uwui's core is not cut before the move.
- **Done when.** That check passes in CI; the image tests, the counters and the budgets are unchanged.
- **Measured.** CI's times; the engine's build time.
