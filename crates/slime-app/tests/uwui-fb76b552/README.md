# uwui-render's tests, as the engine's bridge runs them

The canvas's and the display lists' tests of uwui's crate `uwui-render`, their scenes and their
reference images, copied from the commit `fb76b552` of this repository, where uwui lived then, by
which the folder is named. `canvas_wgpu.rs` and `drawing_wgpu.rs`, beside it, run them on the engine's drawing with wgpu, which
must draw what uwui draws ([ADR-0406](../../../../docs/adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)).

They are under uwui's licence, MIT OR Apache-2.0, not under the engine's: the texts are beside this
file. The copy goes away with the bridge, once the engine draws without wgpu. Until then it is not edited, and one of a later commit takes its place, folder
and name, when the engine follows uwui there. It differs in two files:

- `common/references.rs` writes the reference images in this folder;
- `common/texts.rs` reads the fonts and the texts of `examples/fonts` and `examples/texts`, the same
  files as uwui's.
