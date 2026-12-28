# An application started in one call

Concerns: `crates/uwui`, `crates/uwui-desktop/src/app.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Which crate an application on uwui names, and how it starts. The *core* is the crate `uwui`: elements, state, styles, text, input. A
*host* gives it a window, or a surface to draw on, and runs its loop. The *facade* is the crate that will hold the one call,
`uwui-app`.

- **Until the facade exists,** an application starts with [uwui's desktop host](desktop.md):
  `uwui_desktop::run(look, window, app)`. It takes the look first, and never returns.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **An application on uwui builds nothing of the engine's** renderer, world or editor, and the engine
  [builds none of uwui's hosts](../engine/engine-host.md), nor the facade once it exists. `scripts/check.sh` checks both ways.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))

## Not built yet

The facade comes at [uwui's Stage 1](stages.md), and each host with [its platform](platforms.md).

```rust
use uwui_app::uwui;

#[uwui_app::main]
fn main() {
    uwui_app::run(look, hello) // `hello` is the application's view
}
```

### Which crate to name

- **An application names one crate, `uwui-app`.** It stands above uwui's core, its renderer, its components, its one look and the
  host. Any other look is [its program's](themes.md).
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md),
  [ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **Libraries of components, uwui's renderer and hosts, and the engine name the core, `uwui`,** never the facade.
  ([ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **The facade has a version of its own,** which may break after uwui's 1.0. The core is [what the 1.0 freezes](public.md).
  ([ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **It gives the core again as a module, `uwui_app::uwui`,** never its items one by one. So the documentation of the core and of
  components writes `uwui::…` everywhere, and the same line works in a component's crate, in an application after
  `use uwui_app::uwui;` and in a game after `use slime_app::uwui;`.
  ([ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **The first page of the core's documentation sends whoever writes an application to `uwui-app`:** with `uwui` alone, they find no
  `run`. ([ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))
- **A macro of uwui's that programs use writes its paths as `uwui::…`,** found where it is called. Of three ways tried, it alone compiled
  in an application, in a library of components and in a game. Stage 1 settles it with its first such macro.
  ([ADR-0408](../../adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md))

### How it starts

- **An attribute on the entry function writes each platform's entry:** `main` on the desktop and the web, the native entry of uwui's
  activity on Android, and iOS's. The same code builds on each.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **`run` chooses the host by the target:** the desktop's on Linux, Windows and macOS, the web's on wasm32, uwui's own activity on
  Android, a UIKit view on iOS. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **`run` never returns,** on any target, so that no code after it differs by platform.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **`run` takes the look first,** and [none is chosen in silence](themes.md).
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0356](../../adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md))
- **A start that finds no usable GPU** falls back on uwui's renderer on the CPU where the program is built with it; that renderer comes
  after the 1.0. Any other failure, a missing display among them, is reported by the host as its platform does.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Left open: Windows' console.** An attribute on a function cannot write a crate's `windows_subsystem`. How a program starts there
  without a console beside its window, and where the error of a failed start then goes, is decided by the milestone that builds the
  facade. ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A Kotlin program attaches uwui to a surface that it gives,** by a call of the Rust side that names the look.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))

## See also

- [Themes, tokens and looks](themes.md): the look that a root names, and what stacks over it
- [Roots, targets, their sizes, notifications and end](targets.md): a host that embeds uwui
- [uwui's documents](documents.md): the macro that names an application's files
- [uwui's repository, licence, launch and names](public.md)
