# 0406. wgpu out of uwui; the engine keeps the half that draws uwui with it

- Status: Accepted; supersedes in part
  [0244](0244-the-engine-lends-its-device-through-a-guarded-door.md) (which crate draws uwui with wgpu),
  [0247](0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md) (the crate whose feature
  turns on wgpu's GL backend) and
  [0307](0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)
  (the blank window on winit)
- Date: 2026-12-27

## Context

[ADR-0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) has uwui call Vulkan, Direct3D 12, Metal
and WebGPU itself, and the engine keep wgpu until just before its port onto uwui. All four are written, and the
first three draw uwui's windows. What is left to settle: the engine still draws uwui into its own frames, with the
wgpu device that it opened, so somebody must hold that way of drawing until the port.

The canvas has two halves. One knows no GPU: it turns a display list into bytes, draws and pages of glyphs. The
other hands them to a graphics interface.

## Decision

**No crate of uwui's names wgpu,** in its code, its features or its tree of dependencies, tests included.

**The half that draws uwui with wgpu moves into `slime-app`,** beside the bridge that calls it: the module
`drawing`, private to that crate. It records into the encoder that ADR-0244's door gives it, as before: the door,
its policy on errors and what may open it do not change. It names wgpu's types through `slime_gfx::wgpu`, so that
`slime-gfx` alone depends on wgpu.

**`uwui-render` lends the engine the half that knows no GPU,** by the module `parts`: the shader's source, a canvas
turned into plain bytes and draws, a display list turned into a canvas, the glyphs' atlas kept on uwui's side.

- A feature compiles it, `parts`, off by default. `slime-app` alone turns it on.
- It is no contract. A host of uwui's draws with `vulkan`, `d3d12`, `metal` or `webgpu`, and nobody else is to use
  `parts`.
- It leaves uwui once the engine draws with its own Vulkan and Direct3D 12: the engine then lends its device as
  any host does.

**Reference images replace the comparisons with wgpu.** Seven images, drawn on lavapipe, are kept in
`crates/uwui-render/tests/reference`, with the command that writes them. Every interface draws them again, the
engine's wgpu among them. The gap allowed is what drivers were seen to differ by, whoever draws: the figures are in
the tests.

**The feature `gles` is `slime-app`'s.** It turns on wgpu's GL backend for the tests alone, as ADR-0247 wrote of
`uwui-render`: off by default, turned on by `scripts/check.sh gles` and its job of CI, by nothing else.

**`uwui-blank-winit` is gone,** and with it winit from uwui. The measuring tool, `scripts/host-cost.py`, compares
uwui's example application with a blank window drawn by uwui's own host: it tells what an application adds to the
host, no longer what the host costs beside another. That window holds uwui's device and renderer, so it is not the one
that [ADR-0213](0213-uwuis-reach-its-lead-its-themes-and-agents.md) compares uwui with its rivals above: that rule keeps
a window that only clears and presents, by the system's own calls, with nothing of uwui's. It is written before the next
comparison, in uwui's repository, where the rivals are measured.

`scripts/check.sh lint` holds all this: no wgpu in the sources or the trees of uwui's crates, `slime-gfx` the only
crate that depends on it, `parts` turned on and named by `slime-app` alone, no `naga` in a program.

## Alternatives considered

- **wgpu's half left in `uwui-render`, behind a feature, until the port:** nothing to move, but uwui would leave this
  repository with wgpu in its lockfile, and both sides would still move to each new version together.
- **The engine lends its device's raw handles,** taken from under wgpu, and uwui draws on them with Vulkan or
  Direct3D 12: one way of drawing at once, but wgpu tracks the state of each image, and knows nothing of what is
  recorded beside it. ADR-0400 set it aside as a bridge to throw away.
- **A copy of the canvas and of the atlas in the engine:** no door in uwui, but some two thousand lines written
  twice, and each fix with them.
- **`uwui-blank-winit` kept beside the workspace,** as the one reference that is not uwui's: a package on wgpu and
  winit for one figure, which measures taken before the change already hold.

## Consequences

- uwui can leave this repository without wgpu; accesskit and rmcp alone move on both sides together.
- A new version of wgpu touches `slime-gfx` and `slime-app`'s `drawing`.
- The engine draws uwui as it did, at the same cost; what uwui's own interfaces gain, it gains at its port.
- `parts` is a door that uwui must keep in step with its canvas until then: `slime-app`'s tests, which draw the same
  reference images through it, tell when it falls behind.
- The host's cost is judged against its own past figures.
