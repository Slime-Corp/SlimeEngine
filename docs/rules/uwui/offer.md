# What uwui offers an application, at its 1.0 and after

Concerns: `crates/uwui`, `docs/uwui-needs.md`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

The features that uwui is to bring to a program beside its tree of elements, its styles, its text and its input, which have
pages of their own: when each comes, and what stays the program's. What works today on each system is on [the page of
platforms](platforms.md).

## Heavy components

- **A component that one program asks is built in that program's repository:** in a crate of its own, on uwui's public API
  alone and under uwui's licences, so that it can move later.
  ([ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))
- **It joins uwui when a second program asks it, or for [the public launch](public.md),** the owner deciding each time. To
  copy it into a second program instead is a fault.
  ([ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))
- **Pluto, the owner's client for driving agents, builds** the terminal, the view of code with its small edits, differences
  of files, Markdown, conversations with AIs, the field that composes a message, web pages and PDF. It chooses its web engine
  and its reader of PDF itself.
  ([ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))

## What uwui does not hold

- **Withdrawn, back if one of the owner's projects asks,** as a work of its own: images in AVIF, JPEG XL and HEIC, and
  Lottie's animations; spelling checked; a stylus's pressure and tilt, so that a stylus acts as a mouse; the map of tiles;
  shortcuts that work without the focus; one service of files and the network for every platform.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **No editor of code, and no visual designer of interfaces.** ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))

## Safety

- **Content from outside is read within limits of size, memory and time, is fuzzed in CI, and never crashes a program.**
  Today that is uwui's own [documents](documents.md), whose reader random inputs test; no fuzzer guided by coverage does yet
  ([known debt](../../debt.md)). ([ADR-0190](../../adr/0190-uwuis-requirements.md))

## Not built yet

[uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) gives each feature its
[stage](stages.md) ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)).
Stage 4 is Pluto on the desktop.

### In the interface

- **What heavy components share is uwui's:**
  ([ADR-0355](../../adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md))
  - one virtual list, which builds only the rows that show: rows of any height, in one or two axes, each named by a key, and
    a selection that reaches rows not built;
  - text styled by ranges, at Stage 4
    ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)), with
    elements within its lines; a grid of glyphs drawn fast; popups anchored to a range of text;
  - an image that comes from outside, which takes the pointer, the keyboard and an input method, and tells what it means by a
    tree of its own;
  - one simple chart.
- **Components still to come:** a table of millions of rows, its columns sized, moved, sorted and filtered, its header kept,
  its rows selected and edited in place; a grid of thousands of thumbnails; shelves and carousels; dates and times;
  suggestions as one searches; forms validated; drawers and sheets; an application's navigation, a sidebar, tabs at the
  bottom of a phone, a stack of screens with its back and its transitions. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **Images** in JPEG, PNG, WebP, GIF and SVG, animated ones played. From Stage 4, they are decoded aside, in a bounded cache,
  and a texture may be updated at each frame. A decoder written in C runs in a process of its own.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Drawing by the application:** a canvas for its paths, shapes and images, and a view drawn by its own shader; [how it
  gives the shader](gpu.md) is still to decide. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **Tests without a window,** by the paths of an application's elements, which uwui gives already, by images of reference in
  CI for each theme and density, and by counters. ([ADR-0190](../../adr/0190-uwuis-requirements.md))

### Around the interface

- **The system's integrations are in one crate, apart from the core.** At Stage 4: notifications, with an image; an icon in
  the tray; the system's dialogs that choose and save files; one instance of the program, brought to the front. Beside them:
  dragging between applications, both ways, Wayland included; links and files that open the program; a start with the
  session; media keys and the system's player; the system's own menus, as an option beside uwui's.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **An application asks for the least that it needs,** through the system's portals, Flatpak's sandbox and Android's
  permissions. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **What is kept for the person:** settings, where each system keeps them, written atomically, versioned and migrated; the
  window's state, its size, place, panels, tabs and scroll. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **A transparent window,** blurred over the desktop where the compositor allows it, opaque otherwise.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **An adapter for tokio,** at Stage 4. Heavy work runs where the application chooses, on tokio or elsewhere, and its result
  comes back [through a channel](state.md). ([ADR-0211](../../adr/0211-the-executor-and-other-threads-through-channels.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))

### After the 1.0

- **A renderer on the CPU,** its effects reduced, for a machine without Vulkan or Direct3D 12, which does not run uwui until
  then. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **The live inspector:** as a browser's tools, it picks an element, shows and changes its style and its layout, and measures
  its frames; agents use it too. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Extensions** in WebAssembly, isolated, which add screens and components.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Updates installed by an application are not promised:** at most an optional crate for Windows and macOS, decided when a
  program needs it. Linux, Android and the web update through their own channels.
  ([ADR-0199](../../adr/0199-uwuis-targets-tools-and-references-narrowed.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Images in [HDR](colour.md), and [video without a copy](outside.md).**
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Packages, at [the public launch](public.md),** by `uwui bundle`: Flatpak, AppImage and Nix; MSIX or a signed installer,
  winget and the Store; APK and AAB; for the web, a static site with its service worker. `uwui run` starts a program on
  Android or on the web. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## See also

- [What uwui is, and what may enter it](scope.md): the core, and what is optional
- [What draws a component, and who may replace it](parts.md)
- [Code and files reloaded in development](reload.md): `uwui dev`
- [Text](text.md): translation, languages; [Screens in Rust; in files for games](screens.md)
