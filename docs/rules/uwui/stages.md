# uwui's stages to its 1.0, and the programs that end them

Concerns: `crates/uwui`, `docs/ROADMAP.md`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

In what order uwui grows to its version 1.0, which program ends each stage, what the 1.0 promises, and what comes after it. What
a stage holds in full is in [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages).

The programs are the owner's: *Pluto*, a client that drives AI agents; *Slatty*, a launcher of games; *Opium*, a music player;
*Yuna*, a compositor, the program that puts every window on the screen.

No stage has begun: [Stage 6d](../../PLAN.md) first takes uwui out of the engine's repository.

- **The 1.0 is for the owner's own projects:** the engine and its games, and the programs below. [The public launch](public.md)
  is a stage of its own, after it.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **A stage ends when a program runs on it.** What they all share comes first, then a game's interface and the owner's programs,
  before anything is frozen.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **"At least as good as today"** is judged on figures measured before the program's port.
  ([ADR-0206](../../adr/0206-slatty-ported-again-the-daw-later.md))
- **The stages keep their numbers,** which many documents name, whatever their order.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **"uwui's first stage", in an older text,** means the stage where uwui's roadmap puts the thing named, and Stage 1 where it
  says nothing. ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **A trial is thrown away:** two milestones at most, a written report, and what it corrects in the API. One that overflows
  stops and reports. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))

## Not built yet

### The order

- **The stages run in the order of this table.** Pluto comes first, on its three platforms; the engine's editor and Yuna's first
  interface wait until all three are done.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

| Stage | What it is | It ends when |
|---|---|---|
| 1 | Writing an application | "Hello, World!" and Slatty's library take no more lines nor concepts than with GPUI, a Rust framework, and gpui-kit, its components; one value changed in an inspector written on uwui alone draws one element again |
| 4 | Pluto on the desktop | its native client no longer holds egui, which draws it today, and is at least as good as today |
| 5 | Pluto on Android phones | it is at least as good as its Kotlin application on each figure |
| 5b | Pluto on the web | the desktop's interface runs in a browser, on Pluto's server |
| — | [The engine ported](../engine/following.md), in its repository | its editor runs whole on uwui as it is then |
| — | [uwui hosted by Yuna](yuna.md), beside that port | the choice of what to share, Yuna's first interface, shows in Yuna on the GPU that it lends |
| 2 | A game's interface | a HUD and a pause menu are driven by a gamepad alone within their budgets, and the owner judges the menu |
| — | A trial: [a plane under glass](outside.md) | its report is written |
| 3 | Slatty | it runs on uwui, on Linux and Windows, at least as well as today |
| 6 | Opium on the desktop, then the 1.0 | Opium runs on it, and no program asked a break of the core for four weeks |

### What the stages hold

- **Stage 1 times paths, a mask and a blur,** since what tries the renderer hardest comes after Pluto.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Stage 4 takes what Pluto needs of Stages 2 and 3:** text styled by ranges, images decoded aside in a bounded cache, a
  texture updated at each frame, a short motion of a place, a size or an opacity; notifications, the tray, choosing files, one
  instance, and the adapter for the library tokio.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Pluto's five effects are each built before the screens that draw them,** so that no screen is taken up again for its look.
  Each has a plain form, for a modest machine, for saving power, and for less motion or transparency. One that cannot hold its
  budget keeps that form, and the owner is told.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
  - Stage 4: gradients of several stops, straight and radial, dithered, with a grain; a straight fade at the edge of what
    scrolls, over a ground that is not one colour; motion that lasts, at a capped rate, still while saving power. Stage 5b draws
    these three.
  - Stage 5: what lies behind a held element blurred, the element kept as an image and scaled; motion that follows the finger,
    let go without a jump.
- **Stage 5 opens with a trial on the owner's phone, a Pixel:** uwui in a Kotlin activity; its surface lost and made again,
  rotation; the system's keyboard with composition; a suspend and a resume; scrolling by touch; the screen reader TalkBack;
  frame times, a blur's among them, and power, in a release build. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Stage 2 has two halves:** the drawing and the motion, played by the keyboard on a scene that stands for the game's; then the
  gamepad, several players, and [screens written in files](screens.md). Its end confirms
  [games' interfaces on uwui](../engine/engine-host.md), or gives them a framework of their own. An inventory of 500 items
  driven by gamepad comes with Stage 3's grid, a dialogue with Stage 4's text.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **From Stage 2, a motion's target has a name that stays,** and its time can be set from outside, for the engine's visual
  timeline. ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Still open,** for [M6d.10b](../../plan/m6d.10b.md): Stage 1's milestones, the sizes of Pluto's
  effects and of Stage 5b, and whether Pluto begins with one thin slice, a list of threads, a conversation read and a message
  sent, on Linux, on the Pixel and in a browser.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### The 1.0

- **It freezes the core alone,** the crates `uwui` and `uwui-types`, which reach it together: elements and their contract,
  state, tasks, text, styles, focus and input, motion, roots with their clocks, and meaning, which screen readers and agents
  read. ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **The rest may still change after it:** the renderer, the hosts, the components, and `uwui-app`, the crate that an application
  names, have versions of their own.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md),
  [ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **From then on, the core keeps semantic versioning strictly.** A 2.0 comes after a deprecation announced, with a tool that
  migrates code and themes. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **uwui then builds with the stable Rust of the last six months.** Until then, it asks for
  [the version pinned](../engine/dependencies.md). ([ADR-0190](../../adr/0190-uwuis-requirements.md))

### After the 1.0

- **Magnolia, an audio workstation, and Aerith, a media client.** The core's shape is checked against their needs before.
  ([ADR-0206](../../adr/0206-slatty-ported-again-the-daw-later.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Hollow, the shell of the owner's desktop.** Amane, today's, serves meanwhile.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **[Content from outside the tree](outside.md),** a video or another program's window.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))

## See also

- [uwui's platforms](platforms.md), and [what uwui offers an application](offer.md), at its 1.0 and after
- [uwui's budgets, screens of reference and lead](budgets.md)
- [The engine's stages](../engine/stages.md): what each waits for
