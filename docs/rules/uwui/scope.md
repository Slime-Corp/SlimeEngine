# What uwui is, and what may enter it

Concerns: `crates/uwui`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

uwui is the library that draws user interfaces: those of SlimeEngine's editor and games, and those of *applications*,
programs that are neither. This page says where it stands beside them, what it may depend on, and what it takes in or leaves
to them.

## What it is

- **The base of every interface of the owner's projects.** One framework, one way to build an interface: an application
  builds its tree of elements, styles it and reads its actions as the editor does.
  ([ADR-0170](../../adr/0170-applications-on-the-ui-framework.md), [ADR-0181](../../adr/0181-uwuis-scope.md))
- **A framework of its own, on building blocks.** uwui adopts no other framework and forks none. parley lays out its text,
  taffy its boxes, and AccessKit speaks to screen readers. The types of parley and taffy stay inside the crate `uwui`; those
  of AccessKit stay out of it, in `uwui-accesskit` and the hosts. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0146](../../adr/0146-screen-readers.md))
- **Its name is uwui,** in prose as in code; its crates are `uwui` and `uwui-…`.
  ([ADR-0179](../../adr/0179-the-framework-named-uwui.md))
- **It renders no HTML:** web sites stay in HTML. ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **It sends nothing over the network of its own accord, ever:** no telemetry.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))

## Where it stands

- **A host calls it.** uwui's *core*, the crate `uwui`, never owns the loop of events: the web drives its own, and Android
  its lifecycle. Its *host* runs it, through [an API made for it](host-api.md): [uwui's desktop host](desktop.md), in which
  uwui runs a whole program, is one among others, and [the engine](../engine/engine-host.md) another.
  ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **The core runs without a window or a GPU:** its tree, layout, text, focus, meaning for screen readers, and what agents
  read and do. `scripts/check.sh` refuses it any library of windows or of the GPU.
  ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **The engine depends on uwui, never the reverse.** What binds the two, such as drawing over a game's image, is on the
  engine's side or in an adapter. Until [uwui leaves this repository](public.md), its crates may use `slime-input` and
  `slime-color`, and no other crate of the engine's. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md))
- **A program on uwui alone compiles nothing else of the engine's:** neither its renderer, its world, a game's host, the
  editor nor a game. `scripts/check.sh` checks it on `uwui-desktop`.
  ([ADR-0170](../../adr/0170-applications-on-the-ui-framework.md),
  [ADR-0180](../../adr/0180-one-canvas-and-the-frameworks-foundations.md))
- **A project's logic never depends on uwui.** ([ADR-0181](../../adr/0181-uwuis-scope.md))

## What may enter

- **Only a general need:** one that several kinds of applications have. It serves a game or the editor too, or costs them
  nothing. What serves one application alone stays in it, as do its services; what serves the engine alone [stays in the
  engine](../../uwui-needs.md#how-to-read-it). ([ADR-0170](../../adr/0170-applications-on-the-ui-framework.md),
  [ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))
- **A component that one program asks is built by that program,** on uwui's public API: see [heavy
  components](offer.md#heavy-components).
  ([ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))
- **What the owner's desktop needs,** its shell Hollow or its compositor Yuna, reaches the core only as a general need of
  hosts. The rest stays in Hollow and in Yuna.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md))
- **Each new target is a layer, a host or a crate of its own:** none weighs on the core. It brings its CI, and its checks by
  hand on its platform. ([ADR-0190](../../adr/0190-uwuis-requirements.md))

## The core and the rest

- **The core holds what every application uses, and what may never be missing:** the tree, layout, styles and themes, text,
  focus, every kind of input, shortcuts, motion, accessibility, what agents read and do, and, once built, [what runs the
  interface's tasks](state.md). ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **The limits on content from outside cannot be turned off,** nor can the rest: nothing is drawn while nothing changes.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **What is optional is a feature or a crate of uwui's,** held to the same bar and checked in CI. The core never depends on
  it. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **Tools of development are absent from a build that ships:** `uwui-mcp`, the server of tools for AI agents, and, once
  built, the reloading of code and files and the live inspector. Whether a shipped program answers agents is [each
  application's choice](../../adr/README.md#topics-without-a-page). ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))

## Not built yet

### The parts beside the core

- **The library of components becomes a crate apart from the core,** which an application has by default. Until then, uwui's
  components are in the crate `uwui`; [M6d.10b](../../plan/m6d.10b.md) says when they leave it.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **An application also has by default** the GPU's drawing, its platform's host and the crash report, which exist, and, to
  come: uwui's [look and its densities](themes.md), the common images, translation, its settings, its window's state, a
  canvas, and a view drawn by its own shader. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **It asks for the rest, each a feature or a crate:** the renderer on the CPU; the hosts of a shell, of a compositor, and of
  login and lock screens; video and HDR; one crate for the system's integrations; the adapter for tokio, which runs heavy
  work; extensions; updates. [What uwui offers](offer.md) says what they are.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))

### Whom it serves next

- **The owner's desktop:** Hollow, on Yuna alone; its login and lock screens; and what Yuna itself draws, its picker of what
  to share, its bar while capturing, its bar of tabs, its overview, its Alt and Tab. Yuna's first interface comes once Pluto,
  the owner's client for driving agents, runs on uwui on the desktop, on Android and on the web; Hollow, after uwui's 1.0.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Heavy creative tools.** The design also keeps in view messaging, an editor of code and notes, a manager of files, a
  terminal, system tools and settings, 2D games and playful applications, and tools of drawing and music.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **A wide public,** at [the public launch](public.md), after a 1.0 that is for the owner's own projects. uwui is judged as a
  whole, never on one feature or one benchmark alone, against GPUI and gpui-kit, Flutter and Jetpack Compose, SwiftUI,
  Electron and Tauri, Qt and Slint. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## See also

- [uwui's platforms](platforms.md), and [its stages to its 1.0](stages.md)
- [The contract between uwui and Yuna](yuna.md): a fault of uwui never takes its host down
