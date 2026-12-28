# Plan

This file holds the current stage's status, the milestone in progress, and
the checks by hand that wait for the owner; [`glossary.md`](glossary.md) defines a *stage* and a
*milestone*.

- The stages in progress, whole: [`stage-6d.md`](stage-6d.md), and [`stage-7.md`](stage-7.md) beside it.
- The known debt still open: [`debt.md`](debt.md).
- The finished stages: [`history.md`](history.md).
- Direction beyond this stage: [`ROADMAP.md`](ROADMAP.md).
- Decisions: [`adr/`](adr/README.md).

Every milestone meets [`AGENTS.md`](../AGENTS.md#definition-of-done)'s definition of done,
Windows checked ([ADR-0014](adr/0014-amend-roadmap-for-stage-2-and-windows.md)).

## Current

- Stage 6d, uwui leaving the engine, for 0.7: [`stage-6d.md`](stage-6d.md), its whole plan.
- Stage 7, the runtime's systems, opened beside it on 2026-12-24 ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)): Track D.
- The radar ([ADR-0323](adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md)):
  read on [2026-12-13](radar/2026-12-13.md); next, before 2027-02-13.
- As many tracks as can advance at once (the owner, 2026-12-24), one session each:
  - Track A, uwui's core: M6d.9a, cut in five
    ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)):
    done whole; [M6d.9b1](stage-6d.md#m6d9b1--the-declaration-and-the-editor-its-first-client) and [M6d.9b2](stage-6d.md#m6d9b2--agents-run-the-declared-actions) done; [E1](stage-6d.md#e1--the-elements-contract) and
    [M6d.10a](stage-6d.md#m6d10a--what-the-move-needs) done; next, D1.
  - Track B, Windows, on hosted machines:
    done to M6d.7c3b and M6d.8, with [F1](stage-6d.md#f1--images-that-never-queue-up) and
    [H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines).
  - Track C, macOS, likewise: done to [M6d.7d2b](stage-6d.md#m6d7d2b--macoss-sizes-several-windows-and-an-application-without-one);
    the rest waits for uwui's 1.0. [What wakes a program at rest](measurements.md#what-wakes-a-program-at-rest-on-macos) found.
  - Track D, the runtime: [`stage-7.md`](stage-7.md), its order and rules; its
    design, M7.1, M7.2a and M7.2b1 done; next,
    [M7.5a to M7.5d](stage-7.md#the-new-crates-during-uwuis-move); the rest after the move.
  - Track E, levels of several files, beside Track D: M6c.6a1 and M6c.6a2a done; next,
    [M6c.6a2b](stage-6c.md#m6c6--levels-of-several-files-and-links).
  - Track G, uwui off wgpu ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)): done; what only real GPUs tell, in [uwui's plan](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md).
  - Next, the owner's order of 2026-12-28: D1; M6d.11 in two; M6d.10b, M6d.12. Then two tracks: [O1](stage-6d.md#o1--the-editors-state-each-part-with-one-owner),
    [O2](stage-6d.md#o2--the-development-channel-a-file-for-each-family-of-requests); and [K1](stage-7.md#k1--a-presentation-given-by-the-engine), M7.4, M7.2b2, M7.2b3.
    Then M7.6, and Stage 7's systems.
  - After M6d.11, beside the others: [T1](stage-6d.md#t1--the-tools-ready-for-agents-that-write-scripts), the owner's request.
  - Timed measures and shared files: one session at a time.
- Waiting for the owner: deleting the branches `m6d1b-bench`, `m6d4a-prototype` and
  `m6d5a-prototype`, the last two linked by measurements; `e1b-prototype`, run by the laptop, and `e1c-prototype`, linked by measurements; the
  [checks by hand](#checks-by-hand-waiting-for-the-owner).
- Then, beside uwui's stages: Stage 6e's first milestone, Stage 7's systems, and the rest of
  Stage 6c ([`stage-6c.md`](stage-6c.md)), each part that draws an interface after the stage of
  uwui's that it needs.

## Status

| Milestone | Status |
|---|---|
| [M6d.0a to M6d.3c3, and C1](stage-6d.md#where-it-stands) | Done |
| [M6d.4, M6d.5, M6d.6 — The canvas, the host's API, the compositors](stage-6d.md#m6d4--the-canvas-in-uwui-on-wgpu) | Done |
| [M6d.7a1 to M6d.7e2c2 — The host: core, Wayland, X11, Windows, several windows, uwui's frame](stage-6d.md#m6d7a1--the-hosts-core-and-its-wayland-window) | Done |
| [M6d.7d — The rest of M6d.7](stage-6d.md#m6d7d--macos) | M6d.7d1 and M6d.7d2 done; M6d.7d3 and M6d.7d4 after uwui's 1.0 |
| [M6d.8 — The desktop host: clipboard, input methods, accessibility](stage-6d.md#m6d8--the-desktop-host-clipboard-input-methods-accessibility) | Done |
| [M6d.9a — One core for agents, and its MCP server, to previews in the editor](stage-6d.md#m6d9a1a--the-new-wire-under-todays-meaning) | Done |
| [M6d.9b — Actions declared once](stage-6d.md#m6d9b--actions-declared-once) | Done |
| [V1, S1a to S1c, R1 — Documents versioned, saves migrated, Rust 1.100](stage-6d.md#v1--uwuis-documents-versioned) | Done |
| [F1 — Images that never queue up](stage-6d.md#f1--images-that-never-queue-up) | Done |
| [H1 — Windows' checks by hand, on hosted machines](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines) | Done |
| [E1 — The element's contract](stage-6d.md#e1--the-elements-contract) | Done |
| [M6d.10a — What the move needs](stage-6d.md#m6d10a--what-the-move-needs) | Done |
| [D1 — The decisions consolidated](stage-6d.md#d1--the-decisions-consolidated) | Planned |
| [M6d.11 — The move](stage-6d.md#m6d11--the-move) | Planned |
| [T1 — The tools, ready for agents that write scripts](stage-6d.md#t1--the-tools-ready-for-agents-that-write-scripts) | Planned, after M6d.11 |
| [M6d.10b — uwui's first stage planned](stage-6d.md#m6d10b--uwuis-first-stage-planned) | Planned |
| [M6d.12 — The audit of Stage 6d](stage-6d.md#m6d12--the-audit-of-stage-6d) | Planned |
| [M7.0a to M7.0c — Stage 7's design: minutes of play, a trial, the contracts](stage-7.md#the-design) | Done |
| [M7.1 — An asset kind in one place](stage-7.md#m71--an-asset-kind-in-one-place) | Done |
| [M7.2a — The simulation's host apart](stage-7.md#m72a--the-simulations-host-apart) | Done |
| [M7.2b1 — Steps and commands alone change the world](stage-7.md#m72b1--steps-and-commands-alone-change-the-world) | Done |
| [M7.2b2 to M7.3 — The simulation's contract, what agents compare](stage-7.md#the-foundations) | Planned |
| [M7.4 to M7.17 — The systems of Stage 7](stage-7.md#the-order) | Planned |

## Decisions for the owner's review

None waits.

## Ideas waiting for their milestone

From two outside reviews, kept by the owner on 2026-11-10; each joins its milestone at its start.

- uwui's first stage: a channel's capacity, and its messages told apart, last value, kept events,
  large changes in parts ([ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md)).
- A milestone that fixes a huge text's costs in a field, the owner's choice of 2026-11-13
  ([ADR-0255](adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)): placed
  when Stage 6d's audit plans uwui's first stage.
- Later: cells loaded under a budget before Stage 10a's formats; a view's durable state keyed
  apart from its path; themes' parts tried on hard components; few concepts to start with; early
  trials of mobile and web life cycles.

From the review of the architecture of 2026-11-16 ([`debt.md`](debt.md#left-by-the-review-of-the-architecture-before-m6d10)):

- M6d.10b: the milestone that versions agents' families by major and minor
  ([ADR-0278](adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)).

## Checks by hand waiting for the owner

The owner makes them together (2026-10-20). A milestone adds its own once done; a check
made leaves the list, its result in its milestone, then in [`history.md`](history.md). The game
runs with `--new --save <a file of its own>`. After Stage 6e's first milestone, a check naming
*Hunna Wood* runs on `games/open-world` ([ADR-0219](adr/0219-test-games-in-place-of-hunna-wood.md)).

No virtual machine for Windows (the owner, 2026-12-24), but for the first measure below: hosted machines made its checks,
in [H1](stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines), which answers each card that
names one; the owner keeps what they cannot tell.

- **Frames just in time on Windows** (M6d.7c3b): on a graphics card, in the virtual machine that the
  owner offered on 2026-12-24 and starts alone, the other sessions' work pushed first.
  From the artifact `slime-examples-windows` of `main`'s last CI run, unpacked in one folder:
  `powershell -ExecutionPolicy Bypass -File windows-host-times.ps1`; its `times.txt` decides the default
  ([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).
- **A Windows PC with a graphics card, if any** (H1): speed and a real driver, reset by
  `dxcap -forcetdr`, sixteen passes to a submission included; the GPU chosen among several; raw motion
  and the cursor held; displays of two scales and rates, another GPU's included; Windows 11 itself,
  Win+V and Game Bar; Narrator on the editor's hierarchy, one title bar, a password never spelled; a
  sleep and a hibernation, their time in the log; a restart with the example open; a touch screen, a
  pen; the firewall as Play starts; how a resize looks, how the editor feels ([Checkpoint A](stage-6c.md#checkpoint-a--the-owner-tries-the-editor)).
- **Input methods on Windows 11** (M6d.8c), in uwui's `application` example: dictation; the touch
  keyboard's corrections; Bopomofo, left mid-word for another program and back; its window on a
  second screen of another scale.
- **Orca, Narrator** (M6d.8d), in that example.

- **An agent's proposal in the editor** (M6d.9a3b3): how *Keep*'s half second feels, whether the bar
  reads well at 4K on the graphics card, and what a screen reader says as a step is proposed.
- **The very modest laptop** (M6d.0c): its inventory lacks its display's size and rate, its storage and its Vulkan driver, which
  `nix-shell -p inxi pciutils vulkan-tools --run "inxi -GDz; vulkaninfo --summary"` and
  `niri msg outputs` give; then its measures, [E1b's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#on-the-lowest-machine)
  before M6d.10b.
- **The music player's Android prototype** (M6d.0c): written in Compose and measured on the Pixel.
- **The system's dialog, the cursor held and the raw motion** (M6c.1b): on the owner's Linux
  desktop; the cursor and the motion also on X11 through XWayland.
- **Flying and orbiting in the zone** (M6c.2a): on the owner's Linux desktop and through XWayland.
- **Picking in the zone** (M6c.2b): on the owner's Linux desktop and X11 through XWayland; Alt and a click
  with a mouse of a fine resolution, which must not read it as an orbit.
- **Copy and paste in uwui's `application` example** (M6d.8a1, M6d.8a2): with the owner's own programs, on the Linux
  desktop, on Xwayland too (`env -u WAYLAND_DISPLAY`); on Windows 11, the text found by Win+V.
- **Two viewports and Blender's way** (M6c.2c): on Linux.
- **The handles** (M6c.3a): their feel, their hit areas and the snapping, in the yard and the zone.
- **Creating and arranging** (M6c.3b): creating, duplicating, copying between the yard and the
  zone, grouping and nudging, on Linux.
- **Placing prefabs and the history panel** (M6c.3c), with agents' names: in the yard and the zone, on Linux.
- **A level in several files** (M6c.6a2a): on a copy of the yard, *File > Make a file of the level…*, a lamp moved there, saved.
- **Play, and edits while playing** (M6c.4a, M6c.4b): Play, Pause, Step and Stop with *Hunna
  Wood* and the yard, on Linux.
- **Building the game again** (M6c.4c): a change of *Hunna Wood*'s rules built and started again,
  on Linux.
- **The hierarchy** (M6c.5a): on the zone; read by Orca on Linux.
- **Reparenting by drags** (M6c.5b): on the zone.
- **Hiding and locking** (M6c.5c): parts of the zone, on Linux.
- **The regions of tabs** (M6c.5d): resized and rearranged, on Linux.
- **Layouts kept, floating and closed panels** (M6c.5e): a layout kept across starts, a panel
  floated, moved and sized by its bar and its corner, closed and opened again where it was, on
  Linux.
- **macOS**, in the virtual machine (M6d.3c1): the editor's menus, shortcuts' sheet, `⇧⌘Z`, Apple's
  symbols; in a field, ⌘C, ⌘V, ⌘Z, Option with arrows, letters; `Alt+A`; Option alone.
  On a real Mac, `application`: resized without flash or stretch, 120 Hz, Retina; two GPUs,
  `UWUI_POWER_PREFERENCE=high` too; an external GPU unplugged, drawing, resting; wide-gamut colors.
- **Layouts migrated** (M6d.3c2): the editor's layout as kept before 0.7, on Linux, shown as it was at the first start of an editor of 0.7, then kept in
  `<program's name>.layout.kdl`; an editor before 0.7 started after it, which keeps its own.
- **Input methods as the host's outputs** (M6d.5c1): on the owner's Linux desktop with an input
  method of Japanese or Chinese: a composition in a field of the editor, its window beside the moving caret; the focus moved to
  another field and back, mid-composition: each kept as typed, the next starting clean. The same in uwui's `application` example (M6d.8b).
- **The clipboard through the outputs** (M6d.5c2): on the owner's Linux desktop, copy, cut and paste in a field of the editor, by the keys and between it and
  another program; the editor's own copy and paste of entities; on macOS, whether ⌘V asks the
  person before the engine reads, in a field and for the editor's paste.
- **A suspend counted** (M6d.5b): the editor on Linux, a
  notification shown, the machine suspended for a minute, the pointer moved as it wakes: the
  notification gone at that frame, and the log telling the time suspended.
- **Play by events** (M6d.9a1b2): `play.zone` on the owner's desktop, its time to control from the first
  `play/time` whose `held` is false.
- **A covered window at rest** (M6d.5c3b): *Hunna Wood* paused, its dev overlay open, the pointer
  leaving its window as another covers it, on macOS and on
  bare X11 (M6d.5e1): no frame asked while covered, drawn again once shown.
- **Each window's size and scale** (M6d.5e2): the editor moved between a Windows PC's displays of
  two scales: laid out at once, sharp.
- **An application on uwui's desktop host** (M6d.7a1 to M6d.7e2c2): `UWUI_TRACE=<file> cargo run
  -p uwui-desktop --example application -- --commands` on the owner's desktop: its window and bar,
  pointer on its buttons, list and dialog, rest; two windows, the bar:
  [M6d.7e1a](stage-6d.md#m6d7e1a--several-windows-on-linux)'s and
  [M6d.7e2a](stage-6d.md#m6d7e2a--uwuis-bar-under-weston-and-mutter)'s cards; closed by its button, then Ctrl+C; typing
  with the owner's layout: dead keys, Compose, a key held, the I-beam over its field; sharp on
  displays of two scales; its list scrolled fast, variable refresh on and off, smooth, few `missed` in its trace.
  On GNOME, [M6d.7e2b2](stage-6d.md#m6d7e2b2--wayland-gives-the-frame-its-margins)'s, in its card.
  On Xwayland (`env -u WAYLAND_DISPLAY`): pointer, wheel, rest; resized mid-scroll, `shown`
  lagging its frame as before; typing, layouts, cursors, `Xft.dpi` 144, touch.
  Suspended, deep then s2idle, at rest, Wayland, Xwayland: `resumed after <seconds> s`.
  On the owner's Windows devices, [M6d.7e2c2](stage-6d.md#m6d7e2c2--windows-buttons-and-snap-layouts)'s.
- **A secret field heard** (M6d.9a3a1): the `interface` example's, by Orca: a password, nothing spelled.
- **Focus** (M6d.5e1): the editor on Linux, left by Alt and Tab, Alt held or mid-drag: no bar in
  focus, nothing dropped.

## Known debt

The open known debt is in [`debt.md`](debt.md).
