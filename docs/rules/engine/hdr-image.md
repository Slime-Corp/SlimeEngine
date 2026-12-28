# From light to the image: exposure, samples, bloom, tone curve, dithering

Concerns: `crates/slime-render/src/bloom.wgsl`, `crates/slime-render/src/resolve.wgsl`,
`crates/slime-render/src/tone_mapping.wgsl`, `crates/slime-render/src/renderer.rs`, `crates/slime-render/src/camera.rs`

What turns the light that a scene reflects and emits into the pixels of an image. All of it is in the crate
`slime-render`. In order: the scene is drawn, already exposed; the samples of each pixel are averaged; the bloom spreads
a share of the light; the tone curve brings it to what a display shows; dithering hides the steps of 8 bits. The
[render graph](render-graph.md) orders these passes.

## Exposure

- **`Scene::exposure` is one linear factor,** which [the game gives](world-draws.md), on all the light of the scene, the
  sky's and what surfaces emit included: 1 leaves it as it is, 2 is one photographic stop brighter, 0 gives black.
  ([ADR-0034](../../adr/0034-hdr-rendering-and-tone-mapping.md),
  [ADR-0037](../../adr/0037-lights-in-physical-units-and-pre-exposure.md))
- **Light is exposed before it is stored.** A shader that draws light into the scene's target multiplies it by the
  exposure itself, in 32-bit floats: light in physical units would overflow the target's half-precision floats, which
  end at 65 504. The passes after it read exposed light. An unlit color or a line, shown as it is, is not exposed.
  ([ADR-0037](../../adr/0037-lights-in-physical-units-and-pre-exposure.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **All that is stored there is divided by 64** (`HEADROOM`, the same in every shader), and multiplied back before the
  tone curve, so that very bright light keeps its energy for the bloom. Light still too bright is written as 65 504,
  never left to the driver, which may store an infinity that the curve turns into a value that is not a number.
  ([ADR-0035](../../adr/0035-physically-based-materials.md), [ADR-0040](../../adr/0040-bloom.md))
- **An exposure or a bloom out of its range is a bug of the game's code:** `Renderer::render` panics, in release builds
  too, and names the value. An exposure is finite and not negative; a bloom goes from 0 to 1.
  ([ADR-0042](../../adr/0042-lights-beyond-the-most-drawn-and-checked-scene-values.md))

## Samples and render scale

- **A view draws four samples for each pixel, by default, or one** (`AntiAliasing`): the two that every GPU at the
  engine's [floor](tiers.md) offers. Two or eight depend on the GPU. A filter over the finished image, such as FXAA,
  blurs detail. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **A pass of the renderer's averages the samples, not the GPU's own resolve.** It weighs each by 1 / (1 + its brightest
  channel, exposed), before the bloom and the tone curve. With a plain average, the edges of bright surfaces keep their
  steps. ([ADR-0060](../../adr/0060-resolving-the-samples-weighed-by-their-brightness.md))
- **A view may be drawn smaller or larger than it shows,** from 0.25 to 2 times along each side
  (`ViewSettings::render_scale`). The pass of the tone curve then reads the light between texels, bilinearly. The bloom
  is computed at the size drawn, not at the size shown. ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))

## Bloom

- **The bloom moves light, it never adds any.** A pixel shows
  `(1 − bloom) × its light + bloom × the blurred light around it`, before the tone curve. There is no threshold: every
  pixel blooms, and an even image does not change. ([ADR-0040](../../adr/0040-bloom.md))
- **A halo covers the same share of the image at any resolution.** The blurred copy averages levels, each half the size
  of the one before, as long as no side falls under 8 texels, all with the same weight.
  ([ADR-0040](../../adr/0040-bloom.md))
- **Reads past an edge are mirrored,** so that no halo comes back on the other side.
  ([ADR-0040](../../adr/0040-bloom.md))
- **Tiny bright points are not filtered out.** The usual filter, Karis's average, takes a good part of the sun's halo
  away and makes it flicker. ([ADR-0040](../../adr/0040-bloom.md))

## The tone curve and the output

- **One tone curve, Khronos PBR Neutral,** fixed in the code and written from its specification's equations; glTF
  viewers use it. ([ADR-0034](../../adr/0034-hdr-rendering-and-tone-mapping.md))
- **The image is opaque:** no material makes a window see-through.
  ([ADR-0034](../../adr/0034-hdr-rendering-and-tone-mapping.md))
- **The interface is drawn after the curve,** over the image, in the output's colors and without tone mapping. So is
  what a tool draws [over the image](render-graph.md). ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0129](../../adr/0129-drawing-for-the-editor.md))
- **An 8-bit output is dithered:** noise of one step at most, in the values as the output encodes them, hides the bands
  of slow gradients. It is the same in every channel, so that greys stay grey, and at every frame, so that a still image
  does not flicker and image tests can repeat it. Black and white get none, nor does a floating-point output. A test of
  an 8-bit output therefore allows one step at least. ([ADR-0051](../../adr/0051-dithering-8-bit-outputs.md))

## Not built yet

All at [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010).

- **A game's *look file*** chooses the tone curve and each effect after the frame, color grading among them. Nothing is
  on by default. A new game starts neutral, its curve Khronos PBR Neutral written in its look file, or from one of
  several looks very unlike each other. ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Temporal anti-aliasing,** which uses the images of earlier frames, will be a third value of `AntiAliasing`.
  ([ADR-0127](../../adr/0127-the-settings-of-a-view.md))
- **Upscalers,** the engine's own, temporal, and AMD's FSR, run before the effects after the frame.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **HDR displays and a wide color gamut.** Today the curve ends at the white of an ordinary display.
  ([ADR-0175](../../adr/0175-the-quality-bar.md))

## See also

- [Light](lights.md): its units, the sky
- [Materials](materials.md): the unlit kind, which is not exposed
- [Views and their settings](views.md): when a new size is taken, modes of debugging
- [Reference images](image-tests.md)
