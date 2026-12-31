# The engine, a host of uwui

Concerns: `crates/slime-app/src/interface.rs`, `crates/slime-app/src/host_clock.rs`, `crates/slime-app/src/drawing.rs`,
`crates/slime-app/src/drawing`, `crates/slime-platform`

uwui, the interface library, neither owns a window nor runs a loop. Its *host* does: it gives events, times and sizes, and does
what the interface asks. The engine is one: `slime-app` drives the interface of a game, of the editor or of an example, in the
window of `slime-platform`. What uwui asks of any host is in [the host's API](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/host-api.md).

## The interface and its window

- **The engine is a host of its own.** No crate of the engine depends on uwui's desktop host, `uwui-desktop`, nor will any on the
  crate to come that starts an application in one call. Until [the engine's port](following.md), none depends on uwui's windowing
  layer either. `scripts/check.sh` checks it.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md))
- **A presentation has one interface,** which `Presentation::ui` gives: once given, the same at every call until the run ends,
  since the window is told only what changed. What else a program shows, as [the dev overlay](dev-overlay.md), is added to it.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md),
  [ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **Everything is given on `TargetId::MAIN`,** uwui's name for the one window that [the engine opens](windows.md).
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))
- **A program leaves the window to the engine:** it neither translates the window's events for its interface, nor reads the
  window's size or scale to lay it out. ([ADR-0145](../../adr/0145-text-edited.md),
  [ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **A game keeps the Tab key:** it turns `Ui::set_tab_enters` off. Its interface then takes Tab only while it holds a focus that
  takes the keys, given by F6, an agent, or the game as it opens a menu, or while something modal is open.
  ([ADR-0153](../../adr/0153-tab-and-f6-in-a-games-interface.md))

## What the engine gives the interface

- **Each event of the window, before the game.** One that [the interface takes](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/input.md) reaches neither
  `Presentation::on_event` nor the game's input; but the input always hears a key or a button let go, so that none stays held. The
  pointer's moves, the modifiers and the window's focus are never taken, nor is a key let go, but for Alt pressed alone, which a
  bar of menus answers.
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md), [ADR-0145](../../adr/0145-text-edited.md),
  [ADR-0150](../../adr/0150-layers.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))
- **The pointer's moves of a frame as one:** the last, at the time it came, before the interface's next event or the frame. Each
  move given costs a walk of the tree.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **Times of the host's clock,** `HostClock`, which on Linux and Windows counts the time that the machine sleeps: each event's
  reception and each frame's start, since winit, the windowing library, tells nothing better. The loop's own waits stay on
  `std::time::Instant`, as winit's do. ([ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md))
- **The size of the window's images,** not the window's own, which may pass the largest image of the GPU, and the window's scale:
  at each frame, before its phases. A program that draws an interface without a window, as the benchmarks, gives both itself.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **Nothing that nobody reads.** uwui is not told that its window is covered or that its [surface](gpu-loss.md) was lost and made
  again, nor of the system's sleep or lack of memory, which winit does not tell on a desktop.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## What the engine does for the interface

- **`slime-app` alone reads `Ui::outputs`,** what the interface asks of its window: the pointer's shape, the input method, the
  clipboard. Each change is told once: what another reader takes, the window never shows.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **It does so after each frame, with an image or without, and right after each event that the interface took.** So a copy does
  not wait for a hidden window to come back.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **The clipboard is the system's:** written first, then read, so that a paste gives what was just copied. A read is always
  answered, with no text where the system gives no clipboard. The program that copied gives the text, and may be hung: a
  thread waits for it, and the window 50 ms at most, so that a paste lands in the step of its key. A text that comes
  seconds later is not pasted.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **The input method is allowed only while a field takes text,** beside its caret: it takes keys that a game reads. As a field
  starts to take text, it is turned off then on, to end what it composed for the field before.
  ([ADR-0145](../../adr/0145-text-edited.md),
  [ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))

## Drawing

- **Every interface is drawn through one bridge,** `slime_app::InterfaceRenderer`: a game's, the dev overlay's, the editor's, the
  benchmarks' too. It draws by uwui's own renderer [on the engine's Vulkan](gpu-backends.md#uwui-on-the-engines-vulkan), or by wgpu through [the door](gpu-layer.md), which no program opens itself.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md))
- **`slime-app` itself draws the person's roots,** what [asks about an agent](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md) and names those attached:
  over the image once the captures have read it, so that no agent sees them, and in every build, `development` or not.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))

## Screen readers

- **They read a program built with `slime-app`'s feature `accessibility`.** The examples have it, the editor's among them. Games
  leave it out until Stage 7: `scripts/check.sh` checks it on *Hunna Wood*. ([ADR-0146](../../adr/0146-screen-readers.md))
- **`uwui-accesskit` translates for them.** `slime-app` only describes the window, and passes what is asked and what changed
  between that crate and the system's adapter, in `slime-platform`.
  ([ADR-0262](../../adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md))
- **What a reader does carries the host's time.** At rest, no frame has told it, and a button guarded for its first half second
  would refuse the reader for ever.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))

## Not built yet

- **Games' interfaces on uwui's core, under a layer of the engine's** for what games alone need: drawing in the render graph with
  the game's materials, interfaces in the world, 3D in an interface, the game's time, its pause and its slowing. Until then, no
  part of an interface follows a game's clock. The end of uwui's Stage 2 confirms the choice on a HUD and a pause menu,
  [measured](../../uwui-needs.md#the-measure-of-games-interfaces). If they fail, and uwui cannot take the fix as a general need,
  games' interfaces get a framework of their own. The layer comes at [M7.13](../../plan/m7.13.md). At Stage 11, a visual editor of the engine's own makes them, over uwui's format
  of layouts, which agents write too.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0251](../../adr/0251-the-engines-host-clock-and-its-times.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **The time at which each frame shows,** in place of its start, at
  [M6c.Q2f](../../plan/m6c.q2f.md).
  ([ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **The system's preferences,** as contrast, less motion and the size of text: from [the engine's port](following.md) on,
  `slime-platform` calls the crate of uwui's that reads them. Until then, the engine gives uwui none. Light or dark alone reaches
  the program, on Windows, where winit tells it (`Window::color_scheme`); on Linux, it follows its user's choice.
  ([ADR-0149](../../adr/0149-the-looks-foundations.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## See also

- [When the engine draws](frames.md): the frames that an interface asks for
- [How the engine follows uwui](following.md): its commit, its port, one windowing layer for both
- [The engine's colours, and their bridge to uwui's](colour.md)
- [The channel to a running game or editor](engine-channel.md)
