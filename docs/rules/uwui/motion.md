# Motion and effects at their lowest cost

Concerns: `crates/uwui/src/style`, `crates/uwui-render`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Which effects uwui will draw, as glass or shapes that change into one another, how what moves behaves, and how both stay cheap
in time, memory and power. The clock that motion reads is on [its own page](time.md); the transitions that a style sheet
declares, on [theirs](styles.md).

- **Nothing is drawn at rest,** and no program can turn that off. A window draws a frame only while something in it moves, has
  changed or [comes due](frames.md). ([ADR-0171](../../adr/0171-effects-of-the-interface.md),
  [ADR-0190](../../adr/0190-uwuis-requirements.md))

## Not built yet

Today, little moves: a style's colours and opacity, a section as it opens or folds, a bar of progress that shows no share. What
follows comes with [uwui's stages](stages.md): at Stage 2, unless a rule names another.

### The effects

- **A group drawn apart:** a part of the tree, drawn into an image of its own, then laid over the rest. The image is kept from one
  frame to the next, and drawn again only when what it holds changes. Masks, the opacity of parts that overlap, and every effect
  below need it. Until then, an opacity applies to each thing drawn, and parts that overlap show through each other
  ([known debt](../../debt.md)). ([ADR-0171](../../adr/0171-effects-of-the-interface.md))
- **Glass** shows what lies behind an element blurred, on images made smaller for it, bent along the element's edges, tinted, and
  lit by a highlight. It is a material of uwui's, which any program lays on its panels, not a theme. An example shows the first.
  ([ADR-0171](../../adr/0171-effects-of-the-interface.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **Glass bends what the application draws, nothing else.** The desktop behind the window is the compositor's to blur, since a
  program under Wayland cannot read other programs' windows. Over a video that uwui cannot read, [glass falls back](outside.md).
  ([ADR-0171](../../adr/0171-effects-of-the-interface.md))
- **Also drawn:** vector shapes that *morph*, one turning smoothly into another; a font's weight or width that moves; an element
  that becomes another, as a card that grows into the page it opens, or that flies from one screen to the next. How the GPU
  draws the shapes is decided by measuring, as the stage that brings them starts. ([ADR-0171](../../adr/0171-effects-of-the-interface.md),
  [ADR-0190](../../adr/0190-uwuis-requirements.md))
- **They are drawn in render passes.** A compute shader comes only if a measure asks for one.
  ([ADR-0171](../../adr/0171-effects-of-the-interface.md))
- **Five come sooner, for uwui's first program, Pluto,** each before the screens that draw it. At Stage 4: gradients of several
  stops, straight and radial, dithered, with a grain; a straight fade at the edge of what scrolls; motion that lasts, at a capped
  rate. At Stage 5: a blur behind an element that is held, the element kept as an image and scaled; motion that follows the
  finger. ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### What an effect may cost

- **Each has a way to be lightened.** A person asks for [less motion or less transparency](preferences.md); on the modest and
  handheld [tiers](../engine/tiers.md), effects lighten. Pluto's five each have a *plain form* for these cases and for saving
  power. One that cannot hold its budget keeps its plain form, and the owner is told.
  ([ADR-0171](../../adr/0171-effects-of-the-interface.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Effects stop while the window has lost the focus or is hidden.** ([ADR-0171](../../adr/0171-effects-of-the-interface.md))
- **On battery, or in the system's saving mode, effects lighten by themselves:** less blur and motion, and a capped rate. Two
  points are not settled: whether an application may refuse it, and whether motion that lasts then slows or stands still.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **Each effect's power is measured,** the GPU's and the processor's, at rest and in motion, on the owner's machine and on a modest
  one, beside its time and its memory. Its figure comes from [uwui's lead](budgets.md).
  ([ADR-0171](../../adr/0171-effects-of-the-interface.md))

### How often a motion asks for a frame

Until these are built, what moves asks for every frame ([known debt](../../debt.md)).

- **When what it draws changes visibly:** for an item placed on whole pixels, when its place on them changes; for a smoothed edge,
  every quarter of a pixel of the screen; for a colour, every step of the image's encoding. Glass, blur and a font whose axes
  move magnify motion: they take every frame of their cap. These thresholds are checked as they are built, by uwui's measure
  of smoothness. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **The time of the next visible change is bounded from the motion's speed,** never searched for.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Each animation has a cap: one frame in every n of the display's,** n whole, so that it never judders. A rate that does not
  divide the display's takes the nearest n, one at least; on a display whose rate varies, it is taken as it is. The cap is the
  display's rate, unless the author lowers it. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Motion that follows the input,** scrolling or dragging, keeps the display's rate, even while saving power, unless the system
  caps it. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **A capped motion moves at its own steps alone,** so that its group, kept as an image, is drawn again only at them.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **Where the platform takes a rate for a surface,** as Apple's and Android do, the host gives it the highest that its motions ask,
  so that the display may refresh slower. ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))

### How motion behaves

- **A motion interrupted goes on without a jump, its speed kept.** The first to move so, at Stage 4, are a place, a size and an
  opacity. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **A finger or the touchpad may drive a motion,** as Android's gesture to go back does, and lets it go without a jump: at Stage 5.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Scrolling has each platform's own physics,** Android's at Stage 5. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **What moves runs no code of the application's.** It is read as it is drawn: a [live value](state.md), a *phase* that moves at a
  speed from a start in whole nanoseconds, a curve, a spring. Code that must truly run at each frame is a task that awaits
  [`next_frame`](time.md). ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))
- **A motion's target has a name that stays, and its time can be set from outside,** for the engine's visual timeline.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))

## See also

- [The time that motion reads](time.md): late frames, pauses, a paused game
- [When uwui's desktop host draws](frames.md)
- [The canvas and its display list](canvas.md)
- [uwui's budgets](budgets.md): the screen of reference that is rich in effects
