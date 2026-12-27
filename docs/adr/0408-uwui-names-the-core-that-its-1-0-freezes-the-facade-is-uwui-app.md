# 0408. `uwui` names the core that its 1.0 freezes; the facade is `uwui-app`

- Status: Accepted; supersedes in part
  [0226](0226-an-application-started-in-one-call-each-root-given-its-look.md) (the facade's name, and the paths that
  the documentation shows)
- Date: 2026-12-27

## Context

An application names one crate, its *facade*, which stands above uwui's core, renderer, look and hosts and starts it
in one call
([ADR-0226](0226-an-application-started-in-one-call-each-root-given-its-look.md)). Libraries of components, hosts and
the engine name the core. ADR-0226 left the names to M6d.10. The facade is built in uwui's Stage 1.

- One of the two takes the short name, `uwui`. Today it is the core's.
- uwui's 1.0 freezes "the core alone, the crate `uwui`"; the renderer, the hosts and the components may still change
  ([ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)). The facade gives the
  hosts' `run`, `App` and window settings again. Rust's guidelines for libraries say that a crate cannot be stable
  while a crate whose types it shows is not
  ([C-STABLE](https://rust-lang.github.io/api-guidelines/necessities.html#c-stable)).
- Others, read on 2026-12-27: `ratatui`, `iced` and `dioxus` give the short name to the facade, `ratatui-core` and
  the like to the core; `egui` and `gpui` give it to the core, with `eframe` and `gpui_platform` beside it.

## Decision

The owner's decision of 2026-12-27.

**`uwui` is the core,** as today: what the 1.0 freezes, with the types that it gives again from `uwui-types`
([ADR-0407](0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)). Libraries of components, uwui's renderer and hosts, and the
engine name it.

**`uwui-app` is the facade,** with a version of its own, which may break after uwui's 1.0. An application names it
alone:

```rust
use uwui_app::uwui;

#[uwui_app::main]
fn main() {
    uwui_app::run(look, hello)
}
```

**The facade gives the core again as a module, `uwui_app::uwui`,** never its items one by one. The documentation of
the core and of components then writes `uwui::…` everywhere, and the same line works in a component's crate, in an
application after `use uwui_app::uwui;`, and in a game after `use slime_app::uwui;`.

**The rest of ADR-0226 stands:** what `run` and the attribute do, how the facade chooses its host, and that the
engine depends on neither the facade nor uwui's hosts.

## Alternatives considered

- **`uwui` the facade, `uwui-core` the core:** the short name for what most people type. But at the 1.0 `uwui` stays
  at 0.x, or freezes the windows and the start too; the core's examples show `uwui_core::…`, which an application
  that names the facade alone cannot compile; and a component's author who names the wrong crate brings uwui's hosts
  into a game.
- **One crate `uwui`, its start behind a feature marked unstable,** as Slint marks what it shows of wgpu and winit: one name for all. But two promises
  in one crate, harder to read and to check; the core must still become a crate of its own, below the renderer; and a
  feature that one crate turns on is on for all.

## Consequences

- Nothing is renamed: the code, the engine and the ADRs keep `uwui`.
- An application writes `uwui_app::run`. Someone who adds `uwui` alone finds no `run`: its first page of
  documentation must send them to `uwui-app`.
- A macro of uwui's that programs use must write its paths as `uwui::…`, found in scope. Of the three ways tried,
  naming the core's crate, naming the facade's, or `uwui` in scope, the last alone compiled in an application on the
  facade alone, in a library on the core and in a game through `slime-app`. uwui's Stage 1 settles it with its first
  such macro.

## Validation and reconsideration

Tried, on a toy workspace: the three paths of a derive, in four ways of depending on uwui, with the names the
other way round, which changes nothing to it. Read: the crates
named above and their documentation. Attacked by a reviewer before the owner decided: the draft gave `uwui` to the
facade. Not tried: the attribute, `run`, and what a newcomer types first. Another decision is justified if the owner
wants the start and the windows frozen with the core.
