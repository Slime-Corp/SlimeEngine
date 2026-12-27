# The rules in force

One page for each topic: every rule in force on it, in plain words, with the decision that made it. Read the page to know what a
change must respect; follow its link to the [ADR](../adr/README.md) to know why, what was rejected, and the exact words
([ADR-0410](../adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md)).

- **The ADR is the decision; the page tells where it stands today.** Where they differ, the ADR that decided last is right: correct the page.
- [`uwui/`](uwui) holds the pages of the user-interface library, which leave with it at
  [M6d.11](../stage-6d.md#m6d11--the-move); [`engine/`](engine), the engine's.
- What an item of the API promises, its figures and its errors are in the rustdoc, not here
  ([one home per fact](../adr/0053-one-home-per-fact.md)).

## Changing a rule

The change that brings an ADR changes the pages of its topics too: the new rule in the place of the old one, never beside it.
Every ADR in force has a rule on a page, or a line in [Decisions without a rule](#decisions-without-a-rule).
`scripts/adr-index.py` checks it, and writes the index below and the pages named in the ADRs' own index.

## Pages not checked yet

D1 stopped here on 2026-12-28. **For a topic of this list, the ADRs rule, not the page;** a milestone that touches one checks its page first,
ADRs in hand, and takes it off the list.

- Written, not reread by another agent: [engine/characters](engine/characters.md), [engine/dependencies](engine/dependencies.md),
  [engine/editor-agents](engine/editor-agents.md), [engine/editor-core](engine/editor-core.md),
  [engine/editor-journal](engine/editor-journal.md), [engine/editor-look](engine/editor-look.md),
  [engine/editor-play](engine/editor-play.md), [engine/licence](engine/licence.md), [engine/light-ahead](engine/light-ahead.md),
  [engine/lints](engine/lints.md), [engine/market](engine/market.md), [engine/measures](engine/measures.md),
  [engine/physics](engine/physics.md), [engine/quality-bar](engine/quality-bar.md), [engine/stages](engine/stages.md),
  [engine/tiers](engine/tiers.md), [engine/time](engine/time.md), [engine/windows](engine/windows.md),
  [engine/workspace](engine/workspace.md), [engine/worlds-content](engine/worlds-content.md), [uwui/dock](uwui/dock.md),
  [uwui/public](uwui/public.md), [uwui/time](uwui/time.md).
- Drafts, which their author did not finish: [engine/aims](engine/aims.md), [engine/editor-level](engine/editor-level.md),
  [engine/editor-program](engine/editor-program.md), [engine/engine-channel](engine/engine-channel.md),
  [engine/engine-families](engine/engine-families.md), [engine/engine-tools](engine/engine-tools.md),
  [engine/following](engine/following.md), [engine/promises](engine/promises.md), [engine/stage-6d](engine/stage-6d.md),
  [uwui/accessibility](uwui/accessibility.md), [uwui/agent-interface](uwui/agent-interface.md),
  [uwui/agent-protocol](uwui/agent-protocol.md), [uwui/agent-rights](uwui/agent-rights.md), [uwui/budgets](uwui/budgets.md),
  [uwui/canvas](uwui/canvas.md), [uwui/clipboard](uwui/clipboard.md), [uwui/desktop](uwui/desktop.md), [uwui/documents](uwui/documents.md),
  [uwui/fields](uwui/fields.md), [uwui/frame-bar](uwui/frame-bar.md), [uwui/frames](uwui/frames.md), [uwui/host-api](uwui/host-api.md),
  [uwui/input-methods](uwui/input-methods.md), [uwui/input](uwui/input.md), [uwui/linux](uwui/linux.md), [uwui/macos](uwui/macos.md),
  [uwui/mcp](uwui/mcp.md), [uwui/measures](uwui/measures.md), [uwui/motion](uwui/motion.md), [uwui/offer](uwui/offer.md),
  [uwui/parts](uwui/parts.md), [uwui/platforms](uwui/platforms.md), [uwui/preferences](uwui/preferences.md), [uwui/reload](uwui/reload.md),
  [uwui/resume](uwui/resume.md), [uwui/scope](uwui/scope.md), [uwui/screens](uwui/screens.md), [uwui/stages](uwui/stages.md),
  [uwui/start](uwui/start.md), [uwui/state](uwui/state.md), [uwui/styles](uwui/styles.md), [uwui/targets](uwui/targets.md),
  [uwui/text](uwui/text.md), [uwui/themes](uwui/themes.md), [uwui/tree](uwui/tree.md), [uwui/windows-bar](uwui/windows-bar.md),
  [uwui/windows-input](uwui/windows-input.md), [uwui/windows](uwui/windows.md), [uwui/yuna](uwui/yuna.md).
- Not written: uwui/actions, uwui/agent-acts, uwui/widgets.

## Writing a page

```markdown
# When the engine draws

Which question this page answers, in a sentence or two, and the crates concerned.

## In force

- **A window at rest** draws nothing until something asks. ([ADR-0185](../../adr/0185-….md))

## Decided, not built

- **The display's rate** replaces the cap of 60 images a second at M6c.Q2f. ([ADR-0271](../../adr/0271-….md))

## See also

- [The engine's windows](windows.md)
```

- **A rule is what a change must respect.** It says what holds, then why in a few words when a newcomer would undo it. One to three
  sentences; a page stays under about 1,000 words. Groups of rules take `###` headings.
- *In force* is what the code does. What is decided and not built says what brings it and, where it matters, what holds until then.
- **Each rule names its ADR**, the one that decided it last; two when both are needed. A precision decided in a milestone names its
  sheet instead.
- A rule has one page; a page that needs another's links to it.
- No history: neither what the rule was before, nor milestones done.
- Words that the project coined are in the [glossary](../glossary.md).

## Index

<!-- index: written by scripts/adr-index.py --write -->

### The engine

- [`slime-mcp`: the engine's tools for agents](engine/engine-tools.md)
- [A frame that owns what it draws, its views and their settings](engine/views.md)
- [A GPU device, a window's surface or GPU memory lost](engine/gpu-loss.md)
- [A save's file, and what an update keeps](engine/save-files.md)
- [A simulation and a presentation: steps, commands, inputs](engine/simulation.md)
- [Agents in the editor](engine/editor-agents.md)
- [Assets asked for, loaded, copied and dropped](engine/loading.md)
- [Audits, releases and the radar](engine/audits.md)
- [Building within budgets](engine/build.md)
- [Characters, performances and what the runtime's files hold](engine/characters.md)
- [Checks and CI](engine/ci.md)
- [Creating, placing and arranging in a level](engine/editor-level.md)
- [Documents: text, binary, versions, bounds](engine/serialization.md)
- [Errors, logs, assertions, panics and crash reports](engine/errors.md)
- [From light to the image: exposure, samples, bloom, tone curve, dithering](engine/hdr-image.md)
- [Hardware tiers and the GPU's floor](engine/tiers.md)
- [How the engine computes: the task pool, a step's systems, the same bits](engine/tasks.md)
- [How the engine follows uwui, and when it is ported](engine/following.md)
- [How the engine reaches the GPU](engine/gpu-layer.md)
- [How times and resources are measured](engine/measures.md)
- [Identities and references](engine/identities.md)
- [Light, geometry and learned models from Stage 9a](engine/light-ahead.md)
- [Light: its units, which lights are drawn, the sky's light](engine/lights.md)
- [Lints, `unsafe` and panics](engine/lints.md)
- [Materials: their kinds, the physically based one, the unlit one](engine/materials.md)
- [Physics](engine/physics.md)
- [Play: a game run, edited and built again from the editor](engine/editor-play.md)
- [Reference images](engine/image-tests.md)
- [Reflection: types described at run time](engine/reflection.md)
- [Scenes, prefabs and levels of several files](engine/scenes.md)
- [Shadows](engine/shadows.md)
- [Stage 6d: uwui leaves the engine](engine/stage-6d.md)
- [The asset pipeline: source files, cooking, textures](engine/cooking.md)
- [The channel to a running game or editor](engine/engine-channel.md)
- [The dev overlay and its panels](engine/dev-overlay.md)
- [The editor's core: steps, undo, and saving a level](engine/editor-core.md)
- [The editor's journal](engine/editor-journal.md)
- [The editor's look and layouts](engine/editor-look.md)
- [The editor: its program, its window and its operations](engine/editor-program.md)
- [The engine measured against the market](engine/market.md)
- [The engine's colours: one linear type, and its bridge to uwui's](engine/colour.md)
- [The engine's licence, contributions and vulnerabilities](engine/licence.md)
- [The engine's stages and releases still to come](engine/stages.md)
- [The engine's window, on winit](engine/windows.md)
- [The engine, a host of uwui](engine/engine-host.md)
- [The files read and written](engine/files-read.md)
- [The headless compositors that the checks run in](engine/compositors.md)
- [The platforms that the engine runs on](engine/platforms.md)
- [The quality bar: budgets, machines, what CI checks](engine/quality-bar.md)
- [The render graph: passes ordered and submitted](engine/render-graph.md)
- [The run: how it starts, stops and fails](engine/main-loop.md)
- [The time of a frame and of a game](engine/time.md)
- [The toolchain, dependencies and their licences](engine/dependencies.md)
- [The viewport: cameras, selection, handles](engine/editor-view.md)
- [The workspace: crates, games and their names](engine/workspace.md)
- [The world: entities, components, what changed](engine/world.md)
- [Transforms and the hierarchy](engine/transforms.md)
- [What a change of file does to a running program](engine/hot-reload.md)
- [What a save holds](engine/saves.md)
- [What an agent asks of a game, its world and the editor](engine/engine-families.md)
- [What SlimeEngine is for, and the games that lead it](engine/aims.md)
- [What the engine's systems promise](engine/promises.md)
- [What the GPU layer gives: resources, bindings, passes, submissions](engine/gpu-resources.md)
- [What the renderer draws: instances, culling, depth, projections](engine/renderer.md)
- [What the renderer gives the editor: lines, outlines, picking](engine/editor-drawing.md)
- [What the world draws](engine/world-draws.md)
- [When the engine draws](engine/frames.md)
- [Where a fact is written; how decisions and documents are kept](engine/documentation.md)
- [Worlds by density, and how content is made](engine/worlds-content.md)

### uwui

- [`uwui-mcp`: a program given to an MCP client](uwui/mcp.md)
- [A GPU device or a window's surface lost in uwui's desktop host](uwui/gpu-loss.md)
- [An application started in one call](uwui/start.md)
- [Applications and rivals measured from outside](uwui/measures.md)
- [Code and files reloaded in development](uwui/reload.md)
- [Content from outside the tree: videos, windows of other programs](uwui/outside.md)
- [Docks, their regions and their kept layouts](uwui/dock.md)
- [Errors, open enumerations, panics and crash reports](uwui/errors.md)
- [Fields and secrets](uwui/fields.md)
- [How uwui reaches the GPU, and what a host lends it](uwui/gpu.md)
- [Input and focus](uwui/input.md)
- [Input methods: one contract for every platform](uwui/input-methods.md)
- [Keys, touch and the mouse on Windows](uwui/windows-input.md)
- [Layers: menus, lists, dialogs, floating panels](uwui/layers.md)
- [Linux: Wayland and X11](uwui/linux.md)
- [Motion and effects at their lowest cost](uwui/motion.md)
- [Screen readers](uwui/accessibility.md)
- [Screens in Rust; in files for games](uwui/screens.md)
- [Signals, live values, tasks and other threads](uwui/state.md)
- [Style sheets, an element's own style, transitions](uwui/styles.md)
- [Targets: where an interface draws, its size, its input and its end](uwui/targets.md)
- [Text laid out and drawn, and its fonts](uwui/text.md)
- [The agents' protocol: messages, versions, requests, events, long lists](uwui/agent-protocol.md)
- [The canvas and its display list](uwui/canvas.md)
- [The clipboard](uwui/clipboard.md)
- [The contract between uwui and Yuna, the owner's compositor](uwui/yuna.md)
- [The host's API: what a host gives uwui, asks it and does for it](uwui/host-api.md)
- [The system's resume and the session's end](uwui/resume.md)
- [The time that motion reads](uwui/time.md)
- [The tree of elements: keys, layout, lists, what a frame does again](uwui/tree.md)
- [The user's layer: what a person chose over every look](uwui/preferences.md)
- [The window's frame and uwui's bar](uwui/frame-bar.md)
- [Themes, tokens and looks](uwui/themes.md)
- [uwui's bar on Windows](uwui/windows-bar.md)
- [uwui's budgets, its screens of reference and its lead](uwui/budgets.md)
- [uwui's colour, blending and HDR](uwui/colour.md)
- [uwui's desktop host and its windowing layer](uwui/desktop.md)
- [uwui's documents in KDL, and their versions](uwui/documents.md)
- [uwui's platforms](uwui/platforms.md)
- [uwui's repository, licence, launch and names](uwui/public.md)
- [uwui's repository: its rules, its checks, its numbers](uwui/repository.md)
- [uwui's stages to its 1.0, and the programs that end them](uwui/stages.md)
- [uwui's windows on macOS](uwui/macos.md)
- [uwui's windows on Windows: opened, paced, held while hidden](uwui/windows.md)
- [What agents see of an interface, and wait for](uwui/agent-interface.md)
- [What draws a component, and who may replace it](uwui/parts.md)
- [What uwui is, and what may enter it](uwui/scope.md)
- [What uwui offers an application, at its 1.0 and after](uwui/offer.md)
- [When uwui's desktop host draws](uwui/frames.md)
- [Who lets an agent in](uwui/agent-rights.md)

<!-- end of the index -->

## Decisions without a rule

ADRs in force that hold no rule for a change to respect: their work is done, or later decisions replaced all they said.

| ADR | Why |
|---|---|
