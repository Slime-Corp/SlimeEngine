# uwui-render's tests, as the engine's bridge runs them

The canvas's and the display lists' tests of `crates/uwui-render/tests`, their scenes, their texts
and their reference images, copied from uwui's commit `fb76b552`, by which the folder is named.
`canvas_wgpu.rs` and `drawing_wgpu.rs`, beside it, run them on the engine's drawing with wgpu, which
must draw what uwui draws ([ADR-0406](../../../../docs/adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)).

They are under uwui's licence, MIT OR Apache-2.0, not under the engine's: the texts are in
[`crates/uwui-render`](../../../uwui-render). The copy goes away with the bridge, once the engine
draws without wgpu. Until then it is not edited, and one of a later commit takes its place, folder
and name, when the engine follows uwui there. It differs in two files:

- `common/references.rs` writes the reference images in this folder;
- `common/texts.rs` reads uwui's fonts and texts of test from here.
