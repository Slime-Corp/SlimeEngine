# Reference images

Concerns: `examples/tests`, `examples/common/reference_image.rs`

How a test judges an image that the engine draws: what it compares it with, how far from it the image may be, and when the reference is
drawn again. It concerns the tests of `examples/tests/`, which compare through `examples/common/reference_image.rs`. uwui's own images
have [rules of their own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/gpu.md).

- **A reference is a PNG file,** 8 bits a channel, RGBA in sRGB, kept in the repository beside the tests that use it, in
  `examples/tests/reference/`. One file serves every driver. ([ADR-0018](../../adr/0018-reference-image-tests.md))
- **lavapipe draws the references:** Mesa's Vulkan driver that draws on the processor, at the version that `flake.lock` pins, the
  driver of [the checks](ci.md). A difference seen on it therefore means that the drawing changed, not the driver.
  ([ADR-0018](../../adr/0018-reference-image-tests.md),
  [ADR-0030](../../adr/0030-image-tests-strict-on-the-reference-driver.md))
- **On lavapipe, no pixel differs by more than 2 out of 255** in any channel. One that does is a change of the drawing, to review, or the
  work of a new version of lavapipe. ([ADR-0030](../../adr/0030-image-tests-strict-on-the-reference-driver.md))
- **On every other driver, 0.2 % of the pixels at most differ by more than 8 out of 255** in any channel. Drivers filter textures and
  place edges each with its own precision: there, the test checks that the driver draws the same picture, not that it rounds the same way.
  ([ADR-0030](../../adr/0030-image-tests-strict-on-the-reference-driver.md),
  [ADR-0054](../../adr/0054-image-tests-allow-0-2-percent-on-other-drivers.md))
- **A tolerance is widened only with the measurement that justifies it,** on the owner's go; or the driver that needs more gets a reference of
  its own. ([ADR-0018](../../adr/0018-reference-image-tests.md))
- **A reference is drawn again on purpose only:** after a deliberate change of what the test draws, or when a new version of lavapipe
  changes it. It is drawn with lavapipe, looked at, and reviewed in that same change.
  [`CONTRIBUTING.md`](../../../CONTRIBUTING.md#gpu) gives the command.
  ([ADR-0018](../../adr/0018-reference-image-tests.md),
  [ADR-0030](../../adr/0030-image-tests-strict-on-the-reference-driver.md))
- **Each test prints how many pixels differ** by more than 2, 4, 8 and 16, whether it passes or fails. When it
  passes, cargo hides them without `-- --nocapture`. A change of what the tests draw is measured again that way: on WARP, Windows'
  driver on the processor, in the log of CI's Windows jobs, and by hand on RADV, the Vulkan driver of AMD's GPUs on Linux.
  ([ADR-0028](../../adr/0028-image-tests-tolerate-a-few-pixels.md),
  [ADR-0030](../../adr/0030-image-tests-strict-on-the-reference-driver.md),
  [ADR-0054](../../adr/0054-image-tests-allow-0-2-percent-on-other-drivers.md))
- **A test that fails keeps the image that it drew,** and prints its path and the size of the difference. CI publishes those of its
  Windows jobs. ([ADR-0018](../../adr/0018-reference-image-tests.md),
  [ADR-0228](../../adr/0228-ci-split-again-each-job-within-20-minutes.md))

## Not built yet

- **The strict tolerance for the pinned version of lavapipe alone,** the others taking that of the other drivers, when the engine opens to
  contributions, at its 0.14. Until then, any lavapipe is held to the strict one, and a distribution's may fail the tests.
  ([ADR-0292](../../adr/0292-a-quick-check-without-nix-when-contributions-open.md))

## See also

- [Checks and CI](ci.md)
