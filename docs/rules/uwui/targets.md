# Targets: where an interface draws, its size, its input and its end

Concerns: `crates/uwui/src/host.rs`, `crates/uwui/src/tree.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

A *target* is where uwui draws: a window, a part of its host's image, or a texture. An interface (`Ui`) is made of trees of
elements, each from its *root*, stacked on one target or spread over several. The [host](host-api.md), the program that owns the
windows, names the targets, gives them their size and their input, and removes them. Crate: `uwui`.

## Roots and targets

- **Each root names its target** as it is made (`RootSettings::on`); no default hides it. A target is not a surface of the GPU: a
  game's display and its menus share its window, and a root placed in the game's world has no window.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **The host numbers its targets** (`TargetId`): the first is `TargetId::MAIN`, and no number is ever used again.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **uwui knows a target from its first root,** `MAIN` from the start, until the host removes it. An event for one that it does not
  know is not taken and changes nothing but the time; its outputs are empty. A known target whose roots are all gone still takes
  the release of a press that it took, and the shortcuts that need no focus. An answer of the clipboard is taken on any target.
  ([ADR-0257](../../adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md))
- **Each target keeps its own** pointer, with what it hovers, holds and drags; held modifiers; focus; modal roots; layers; and
  what its host was last told. All share the actions that wait for the program, and the shortcuts.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))
- **Code names the target that it reads:** the event's, the element's or the active one's. None is ever made *current* for the
  time of an event or a frame: a call within would read the wrong one.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md),
  [ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))

## The active target

- **It is the one of the last key or button given,** or of the system's focus as it is given; `MAIN` until then. Neither the
  system's focus lost, nor a focus that the program gives an element, changes it.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))
- **What names no element follows it:** the focus that the program reads (`Ui::focus`) or takes away, the modifiers that it reads,
  the palette of commands and the sheet of shortcuts, an action without an element, the program's own use of the clipboard.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))
- **A new notification shows on it.** One already shown stays on its window, and moves to the active one if its window closes.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **The system's focus is an event,** `Input::Focus`, in its order among the keys and buttons whose meaning it changes, and never
  taken. The host gives its loss before the releases of keys and buttons that its platform then makes. The loss ends what a
  release in another window would end wrongly: Alt, let go alone, no longer reaches the bar of menus, and a drag is given up. The
  pointer keeps its place, and [the element in focus](input.md) its focus.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## Its size

- **The host gives it** (`Ui::set_target_size`): the pixels of the image that it draws into, which may be smaller than the window,
  and the scale.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **A bad size is refused, and never panics:** a side of zero, a scale that is not a finite number above zero (`TargetSize::new`).
  While a window has no area, as one minimized, its host gives nothing: the target keeps its size, and its roots their layout.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **It may be given at any time,** before the target's first root too. Given again unchanged, it does nothing and asks for no
  frame, so a host may give it at each. A target that was never given one lays its roots out at one pixel, at scale 1.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **The target's next frame lays its roots out at it.** Until then, whoever reads boxes, the host's questions, an agent, a screen
  reader or the program, counts at the size of the last layout (`Ui::laid_out_size`). What the next frame will lay out, a palette
  opened or a panel placed, counts at the size given.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **Every root that is no layer fills its target,** less the margins and the bar of [the window's frame](frame-bar.md) where uwui
  draws one. Only a [layer](layers.md) stands in a part of it.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md),
  [ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md),
  [ADR-0328](../../adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md))

## Moving a root

- **`Ui::set_root` moves a root to another target at once,** with the layers over it. What the old target's input held in them
  lets go first, as if that input had left: a button is released, a slider, a splitter or a part of a colour picker commits its
  value, a field commits its text and drops its reads of the clipboard, the hover clears. The root takes its new target's size and
  scale.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md),
  [ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **A dialog keeps its window:** a root moved without a modal root among its layers, nor modal itself, stands below the lowest
  modal root there. One that is modal gives the focus back on the old target, and [keeps the input](layers.md) of the new one.
  ([ADR-0257](../../adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md))
- **A layer has no target of its own to set:** it follows the root that it opens over.
  ([ADR-0257](../../adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md))

## Its frames

- **A frame is one target's** (`Ui::frame`). It styles, lays out, draws and moves on that target's roots alone; what changed on
  another waits for that one's frame. Two things run for all in any frame: layers closed or moved with what they open over, and
  the list of builders asked to run.
  ([ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))
- **Each change marks its target,** so that `Ui::needs_frame` asks for its frame: an element's style, layout or drawing, a list's
  rows, a scroll, a root added, removed or moved, a builder asked. A window is then drawn only when it changes, at [its own
  time](time.md).
  ([ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))

## Its end

- **The host removes the target of a window that closes** (`Ui::remove_target`), once it has served its outputs. Its roots and
  their layers go, with all that uwui kept of it.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **Its number is refused from then on:** an event, a size or a time given there changes nothing, and a root added or moved there
  panics.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **When the active one goes,** the last active of those left takes its place.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **When none is left,** as in an application that [stays open without a window](macos.md), a notification, a text for the
  clipboard and a read of it wait. The next target that has a root becomes the active one and takes them; a notification's time
  counts from there.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))

## Not built yet

- **A root's own zoom,** a factor over its target's scale, as for a screen seen from a couch: it waits for its first use.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))

## See also

- [Layers](layers.md): what a modal root blocks, a menu or a dialog across windows
- [Input and focus](input.md): which of the roots stacked on a target the pointer reaches, a person's seat
- [A device or a surface lost](gpu-loss.md): a target lost, then made again
- [uwui's desktop host](desktop.md): windows opened and closed, how a run ends
- [Themes, tokens and looks](themes.md): the look that each root is given
