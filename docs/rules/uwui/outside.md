# Content from outside the tree: videos, windows of other programs

Concerns: `crates/uwui`

How an interface will show what uwui does not draw: a video, or a window that another process draws, as an audio plugin's.
uwui's part is one element of its [tree](tree.md). Two programs of the owner's ask for it: Aerith, a media client, and
Magnolia, an audio workstation. A *plane* is an image that the system, not the program, lays on the screen. *Glass* is a surface
of the interface that blurs what lies behind it.

The element is not built; one limit holds already.

- **The player is the application's:** demuxing, decoding, sound, synchronisation, subtitles, passthrough, and the small
  compositor that serves a child process. uwui decodes nothing. If Aerith and Magnolia both write such a compositor, it becomes
  a crate shared outside uwui's core, decided then.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))

## Not built yet

### When

- **The element comes after uwui's 1.0;** videos in HDR follow uwui's [colour model](colour.md).
  ([ADR-0234](../../adr/0234-uwuis-colour-model-before-its-api-is-stable.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **One trial alone comes before,** a plane of video under glass on Linux, its code thrown away, with a report. Two parts wait: an
  HDR plane under an SDR interface, on a compositor that manages colour (KWin or Mutter), for HDR images; Android's player in a
  `SurfaceView` under uwui's surface, its rectangle following the interface, for Aerith.
  ([ADR-0236](../../adr/0236-one-trial-of-content-from-outside-for-aerith-and-magnolia.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Its API stays experimental,** behind a feature and outside semantic versioning, until Aerith or Magnolia ships on it.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **Decided with the whole element:** picture in picture, where the plane outlives its element, and protected content, which has
  no still image. ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))

### The element

- **What it shows:** a surface of another process; a layer of the platform, as Android's `SurfaceView`, Apple's `AVPlayerLayer`,
  a DirectComposition visual or a child window on Windows; or frames of the GPU imported without a copy, by dmabuf, shared
  handles or `IOSurface`. Each way of importing is tested in CI on its platform.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **What it carries:** the content's colour description; its place, under or above the interface; the input and the focus,
  forwarded and given back, shortcuts kept while it holds the focus; a node of accessibility, for screen readers; its size,
  negotiated: a shape that morphs scales the plane, and does not ask its producer for another size.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **What it asks goes through the host:** the content's frame rate, the screen kept on, the headroom wanted. The host's API gains
  layers of the platform beside its surface, on each host.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))

### How it is composed

- **A plane by default:** the system composes it, and uwui draws nothing while only the video moves. Where uwui can read the
  frames and an effect or a motion needs them, it composes them itself for those frames, then hands them back as a plane.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **In step where the platform allows it:** the plane moves with the interface's frame where the platform commits both together.
  Elsewhere, a still image of the plane stands in while it moves.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **Glass over what uwui cannot read** falls back to a material without a live blur: a tint, or a blurred still. On macOS and iOS,
  the system's glass between the plane and uwui's layer is one step of that fallback, Apple's look at that place alone.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))
- **Live planes have a budget;** those beyond it show their poster, a still image.
  ([ADR-0235](../../adr/0235-content-from-outside-the-tree.md))

## See also

- [Motion and effects at their lowest cost](motion.md): glass
- [The host's API](host-api.md)
- [uwui's stages](stages.md): where the trial and the element stand
