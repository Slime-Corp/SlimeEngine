# Stage 6d, uwui leaves the engine

This file holds Stage 6d's whole plan: its rules, and each milestone in full, done and planned.
[`PLAN.md`](PLAN.md) holds its status, the milestone in progress and the checks by hand. When the
stage ends, its summary goes to [`history.md`](history.md) and this file is removed; its text stays
in git.

## Where it stands

- Planned with the owner on 2026-11-06, released with 0.7. Its decisions:
  [ADR-0194](adr/0194-stage-6d-uwui-leaving-the-engine.md),
  [ADR-0195](adr/0195-a-series-of-headless-compositors.md),
  [ADR-0196](adr/0196-checks-by-hand-on-macos.md),
  [ADR-0197](adr/0197-uwuis-repository-public-from-now.md),
  [ADR-0198](adr/0198-screens-of-reference-and-the-rivals-measured.md),
  [ADR-0199](adr/0199-uwuis-targets-tools-and-references-narrowed.md),
  [ADR-0200](adr/0200-applications-measured-from-outside.md),
  [ADR-0201](adr/0201-the-rivals-narrowed.md),
  [ADR-0202](adr/0202-how-m6d1-compares-ways-of-writing-an-application.md),
  [ADR-0203](adr/0203-pilots-replaced-pluto-and-a-daw.md),
  [ADR-0204](adr/0204-signals-written-by-hand-for-the-prototypes.md),
  [ADR-0205](adr/0205-signals-change-uwuis-interface.md),
  [ADR-0206](adr/0206-slatty-ported-again-the-daw-later.md),
  [ADR-0210](adr/0210-signals-named-for-a-reload.md),
  [ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md),
  [ADR-0212](adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md),
  [ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md),
  [ADR-0215](adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0216](adr/0216-light-geometry-and-the-gpus-floor.md),
  [ADR-0217](adr/0217-worlds-by-density-generated-and-destroyed.md),
  [ADR-0218](adr/0218-one-core-for-agents-in-uwui.md),
  [ADR-0219](adr/0219-test-games-in-place-of-hunna-wood.md),
  [ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md),
  [ADR-0221](adr/0221-compiling-within-its-budgets.md),
  [ADR-0222](adr/0222-what-a-theme-is.md),
  [ADR-0223](adr/0223-styles-written-in-code-through-tokens.md),
  [ADR-0224](adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md),
  [ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md),
  [ADR-0227](adr/0227-the-time-that-motion-reads.md),
  [ADR-0229](adr/0229-styles-typed-as-declarations.md),
  [ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md),
  [ADR-0231](adr/0231-an-elements-own-style-written-in-code.md),
  [ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md),
  [ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md),
  [ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md),
  [ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md),
  [ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md),
  [ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md) and
  [ADR-0247](adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md).
- Widened on 2026-11-07 by the market's decisions
  ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md#decision)): M6d.1d, M6d.2, M6d.3,
  M6d.4, M6d.5, M6d.7, M6d.10 and M6d.11 gain what those decisions need of them; M6d.9 is cut in
  two ([ADR-0218](adr/0218-one-core-for-agents-in-uwui.md)).
- Done: [M6d.0](#m6d0--the-figures-before), the figures before, cut in three at its start
  ([ADR-0198](adr/0198-screens-of-reference-and-the-rivals-measured.md)):
  [M6d.0a](#m6d0a--the-screens-and-the-owners-programs),
  [M6d.0b](#m6d0b--measured-from-outside-and-ten-hello-world) and
  [M6d.0c](#m6d0c--the-applications-of-the-market).
- Done: [M6d.1](#m6d1--how-an-application-is-written), cut in four at its start.
  - Done: [M6d.1a](#m6d1a--the-survey-and-the-protocol), and
    [M6d.1b](#m6d1b--how-state-changes-the-interface): signals chosen with live values
    ([ADR-0205](adr/0205-signals-change-uwuis-interface.md)), checked against Slatty's list
    ([ADR-0206](adr/0206-slatty-ported-again-the-daw-later.md)).
  - Done: [M6d.1c](#m6d1c--rusts-code-reloaded-and-the-executor), on signals, cut in three at its
    start ([ADR-0210](adr/0210-signals-named-for-a-reload.md)):
    [M6d.1c1](#m6d1c1--signals-named-and-a-types-state-migrated), signals named by their authors
    and kept through `serde`; [M6d.1c2](#m6d1c2--the-executor-and-other-threads), the interface's
    executor and other threads through channels
    ([ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md)); M6d.1c3, cut in two
    at its start ([ADR-0212](adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md)),
    [M6d.1c3a](#m6d1c3a--a-functions-body-reloaded-through-subsecond), a function's body reloaded
    through `subsecond` and `dx`, and [M6d.1c3b](#m6d1c3b--the-rivals-reloads-timed), the rivals'
    reloads timed beside it, which closed M6d.1c.
  - Done: [M6d.1d](#m6d1d--layouts-styles-and-the-host), cut in two at its start, on
    2026-11-09 ([ADR-0222](adr/0222-what-a-theme-is.md)): done,
    [M6d.1d1](#m6d1d1--themes-and-styles-written-in-code), themes and styles written in code
    ([ADR-0223](adr/0223-styles-written-in-code-through-tokens.md),
    [ADR-0224](adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md));
    M6d.1d2 cut in two at its start, on the same day
    ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)): done,
    [M6d.1d2a](#m6d1d2a--layouts-their-notation-and-their-reload), layouts, their notation and
    their reload; M6d.1d2b cut in two at its start, on the same day
    ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)): done,
    [M6d.1d2b1](#m6d1d2b1--an-applications-start-and-its-look), an application's start and its
    look, and [M6d.1d2b2](#m6d1d2b2--the-time-that-motion-reads), the time that motion reads
    ([ADR-0227](adr/0227-the-time-that-motion-reads.md)), which closed M6d.1 on 2026-11-10.
- Done: M6d.2, typed styles, cut in two at its start, on 2026-11-10
  ([ADR-0229](adr/0229-styles-typed-as-declarations.md)):
  done, [M6d.2a](#m6d2a--the-typed-cascade), the typed cascade;
  [M6d.2b](#m6d2b--tokens-defaults-and-styles-in-code), tokens, defaults and styles in code, cut
  in two at its start, on the same day
  ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)): done,
  [M6d.2b1](#m6d2b1--the-roles-and-each-kinds-defaults), the roles and each kind's defaults;
  [M6d.2b2](#m6d2b2--styles-written-in-code), styles written in code, cut in two at its start, on
  the same day ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)): done,
  [M6d.2b2a](#m6d2b2a--an-elements-own-style-written-in-code), an element's own style written in
  code; [M6d.2b2b](#m6d2b2b--tokens-and-the-users-layer), tokens and the user's layer, cut in
  three at its start, on 2026-11-11
  ([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)): done,
  [M6d.2b2b1](#m6d2b2b1--transitions-and-the-frame-of-a-change-of-theme), transitions and the
  frame of a change of theme; done,
  [M6d.2b2b2](#m6d2b2b2--the-users-layer-over-what-code-writes), the user's layer over what code
  writes ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md));
  done, [M6d.2b2b3](#m6d2b2b3--tokens), tokens
  ([ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)), which closed M6d.2
  on 2026-11-11.
- Done: [M6d.3](#m6d3--documents-in-kdl), documents in KDL, cut in three at its start, on
  2026-11-11 ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)): done,
  [M6d.3a](#m6d3a--uwuis-reader-of-kdl), uwui's reader of KDL, on the same day; then
  [M6d.3b](#m6d3b--themes-and-style-sheets-in-kdl), cut in two: done,
  [M6d.3b1](#m6d3b1--themes-in-kdl), themes, on the same day, and
  [M6d.3b2](#m6d3b2--style-sheets-in-kdl), style sheets, on 2026-11-12; then
  [M6d.3c](#m6d3c--shortcuts-docks-and-reflection-out), shortcuts, docks and reflection out, cut
  in three on 2026-11-12: done, [M6d.3c1](#m6d3c1--shortcuts-in-kdl), shortcuts, and
  [M6d.3c2](#m6d3c2--docks-layouts-in-kdl), docks' layouts, and
  [M6d.3c3](#m6d3c3--reflection-out-of-uwui), reflection out, on the same day, which closed M6d.3
  on 2026-11-12.
- Done on track B: [M6d.4](#m6d4--the-canvas-in-uwui-on-wgpu), the canvas in uwui on wgpu,
  cut in three at its start, on 2026-11-11
  ([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)): done,
  [M6d.4a](#m6d4a--the-canvass-prototype-and-its-adr), the canvas's prototype and its ADR, on
  2026-11-12 ([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)); then
  M6d.4b1, the canvas on wgpu as it is, cut in two on 2026-11-12
  ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)): done,
  [M6d.4b1a](#m6d4b1a--the-canvas-moved-into-uwui-render), the canvas moved, and
  [M6d.4b1b](#m6d4b1b--the-canvas-on-wgpu), the canvas on wgpu, on the same day; then
  [M6d.4b2](#m6d4b2--the-canvass-layout-chosen), its layout chosen, on the same day, which closed
  M6d.4 on 2026-11-12
  ([ADR-0247](adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)).
- In progress on track A: [M6d.9a](#m6d9a--one-core-for-agents-and-its-mcp-server), one core for
  agents and its MCP server, cut in five at its start, on 2026-11-12
  ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)): done,
  [M6d.9a1a](#m6d9a1a--the-new-wire-under-todays-meaning), the new wire, on the same day; then
  [M6d.9a1b](#m6d9a1b--requests-in-flight-and-events), cut in three on 2026-11-13
  ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)):
  done, [M6d.9a1b1](#m6d9a1b1--requests-in-flight), requests in flight, on the same day, and
  [M6d.9a1b2](#m6d9a1b2--events), events; then
  [M6d.9a1b3](#m6d9a1b3--long-lists-and-the-interfaces-family), cut in two on 2026-11-14
  ([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md)):
  done, [M6d.9a1b3a](#m6d9a1b3a--the-interfaces-family-in-uwui), on the same day; then
  [M6d.9a1b3b](#m6d9a1b3b--long-lists), cut in two on 2026-11-14
  ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)): done,
  [M6d.9a1b3b1](#m6d9a1b3b1--lists), on the same day, and
  [M6d.9a1b3b2](#m6d9a1b3b2--the-editors-journal), the editor's journal, on the same day; then
  [M6d.9a2](#m6d9a2--uwuis-mcp-library-and-families), cut in three on 2026-11-15
  ([ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)):
  done, [M6d.9a2a](#m6d9a2a--the-library), on 2026-11-15; then
  [M6d.9a2b](#m6d9a2b--the-engine-on-the-library), cut in two on 2026-11-15
  ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)):
  done, [M6d.9a2b1](#m6d9a2b1--the-engines-families-on-the-library), on the same day, and
  [M6d.9a2b2](#m6d9a2b2--the-servers-game-off-its-lock), on 2026-11-17, M6d.9a2b whole; then
  [V1](#v1--uwuis-documents-versioned), done on the same day, and
  [S1](#s1--saves-migrated-from-layout-5), cut in three on 2026-11-18
  ([ADR-0303](adr/0303-s1-cut-in-three-safe-files-the-editors-journal-saves-migrated.md)):
  [S1a](#s1a--safe-files), [S1b](#s1b--the-editors-journal) and
  [S1c](#s1c--saves-migrated-and-a-panics-end), all three done on the same day, S1 whole; then
  [R1](#r1--rust-1100), the toolchain
  bumped ([ADR-0304](adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)),
  done on the same day; then
  [M6d.9a2c](#m6d9a2c--waiting), cut in four on 2026-11-18
  ([ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)):
  [M6d.9a2c1](#m6d9a2c1--each-family-described) and
  [M6d.9a2c2](#m6d9a2c2--the-journal-that-waits), done on the same day;
  [M6d.9a2c3](#m6d9a2c3--waits-in-uwui), done on 2026-11-19; next,
  M6d.9a2c4, cut in two on 2026-11-19
  ([ADR-0314](adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)):
  [M6d.9a2c4a](#m6d9a2c4a--the-library-that-waits-on-the-interface), done on the same day, and
  [M6d.9a2c4b](#m6d9a2c4b--the-engine-that-waits-on-the-interface), done on 2026-11-25, closing
  M6d.9a2; then M6d.9a3a, cut in two on 2026-12-12
  ([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)): done,
  [M6d.9a3a1](#m6d9a3a1--secrets-and-what-a-person-types), on the same day; then M6d.9a3a2, cut
  in five on the same day
  ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)):
  done, [M6d.9a3a2a](#m6d9a3a2a--the-windowed-checks-in-yuna) and
  [M6d.9a3a2b](#m6d9a3a2b--the-channels-transport-in-uwui), on 2026-12-14, then
  [M6d.9a3a2c1](#m6d9a3a2c1--consent-in-the-core) and, cut in two on the same day
  ([ADR-0333](adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)),
  [M6d.9a3a2c2a](#m6d9a3a2c2a--attaching-to-the-engines-programs), then, on 2026-12-24,
  [M6d.9a3a2c2b](#m6d9a3a2c2b--uwuis-desktop-host-serves-agents) and
  [M6d.9a3a2d](#m6d9a3a2d--the-author-kept); then M6d.9a3b, cut in three on the same day
  ([ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)): done,
  [M6d.9a3b1](#m6d9a3b1--an-agent-looks-or-acts), then
  [M6d.9a3b2](#m6d9a3b2--the-persons-choice) and
  [M6d.9a3b3](#m6d9a3b3--previews-in-the-editor) on 2026-12-25, closing M6d.9a; next,
  [M6d.9b](#m6d9b--actions-declared-once).
- Done between M6d.1c3b and M6d.1d: [C1](#c1--compiling-within-its-budgets), the engine's
  compiling within its budgets ([ADR-0221](adr/0221-compiling-within-its-budgets.md)).
- The bench's branch, `m6d1b-bench`, waits for the owner's go to be deleted: uwui's measurements
  link to its code. M6d.1c's prototypes go on from it, on `m6d1c-bench`.
- [uwui's repository](https://github.com/Slime-Corp/uwui) holds its direction, its quality bar and
  its open decisions; its code moves there at M6d.11.
- Done on track B: [M6d.5](#m6d5--the-hosts-api), the host's API, cut in five at its
  start, on 2026-11-12
  ([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)): done,
  [M6d.5a](#m6d5a--the-apis-adr-and-its-table), the API's ADR and its table, on 2026-11-13
  ([ADR-0249](adr/0249-the-hosts-api-its-items-and-their-table.md)), and
  [M6d.5b](#m6d5b--the-times), the times, on 2026-11-13
  ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)); then
  [M6d.5c](#m6d5c--input-and-output-in-uwui), cut in three on 2026-11-13
  ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)): done,
  [M6d.5c1](#m6d5c1--events-and-outputs-on-one-target) and
  [M6d.5c2](#m6d5c2--the-clipboard-and-the-hosts-questions), on 2026-11-13; then
  [M6d.5c3](#m6d5c3--the-targets), cut in two on 2026-11-14 ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)): done,
  [M6d.5c3a](#m6d5c3a--input-and-outputs-per-target) and
  [M6d.5c3b](#m6d5c3b--frames-and-times-per-target), on 2026-11-14, M6d.5c whole; then
  [M6d.5d](#m6d5d--accesskits-translation-in-uwui), cut in two on 2026-11-14 ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)): done,
  [M6d.5d1](#m6d5d1--each-reader-its-changes-each-target-its-tree) and
  [M6d.5d2](#m6d5d2--the-translation-in-uwui-accesskit), on 2026-11-14, M6d.5d whole; then
  [M6d.5e](#m6d5e--slime-app-a-host-through-the-api-alone), cut in two on 2026-11-14 ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)): done,
  [M6d.5e1](#m6d5e1--the-lifecycle) and
  [M6d.5e2](#m6d5e2--each-targets-size-and-scale-from-its-host), on 2026-11-14, M6d.5e whole, and
  with it M6d.5, the host's API.
- In progress on track B: [M6d.7](#m6d7--the-desktop-host-its-window-and-its-frames), the
  desktop host's window and frames, cut in six on 2026-11-15 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)): done,
  [M6d.7a1](#m6d7a1--the-hosts-core-and-its-wayland-window), on 2026-11-15; then
  [M6d.7a2](#m6d7a2--wayland-whole-and-the-host-measured), cut in three on 2026-11-15 ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)): done,
  [M6d.7a2a](#m6d7a2a--waylands-input-and-window), on 2026-11-17; then
  [M6d.7a2b](#m6d7a2b--the-host-made-robust), cut in three on 2026-11-17 ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)): done,
  [M6d.7a2b1](#m6d7a2b1--the-seam-and-the-pointers),
  [M6d.7a2b2](#m6d7a2b2--a-lost-device-and-a-lost-surface) and
  [M6d.7a2b3](#m6d7a2b3--crashes-and-panics), on 2026-11-18, M6d.7a2b whole; then
  [M6d.7a2c](#m6d7a2c--frames-and-the-host-measured), cut in two on 2026-11-18 ([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)):
  done, [M6d.7a2c1](#m6d7a2c1--the-host-measured) and
  [M6d.7a2c2](#m6d7a2c2--frames-in-step-with-the-display), on 2026-11-18, M6d.7a2 whole; then
  [M6d.7b1](#m6d7b1--x11s-window-frames-and-pointer) to [M6d.7b3](#m6d7b3--a-resumes-notice-on-linux), M6d.7b whole; then
  M6d.7c, cut in three on 2026-11-25 ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)): done,
  [M6d.7c1](#m6d7c1--windows-window-frames-and-pointer) and
  [M6d.7c2](#m6d7c2--windows-keyboard-focus-and-touch), on 2026-12-12; then M6d.7c3, cut in three on
  2026-12-12 ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)): done,
  [M6d.7c3a](#m6d7c3a--a-windows-life-on-windows), on 2026-12-12, and
  [M6d.7c4](#m6d7c4--a-window-covered-by-others-on-windows), on 2026-12-13; then M6d.7e, before
  [M6d.7c3b](#m6d7c3b--the-images-times-on-windows), put after it,
  the owner's choice of 2026-12-13, cut in three that day ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)):
  [M6d.7e1a](#m6d7e1a--several-windows-on-linux) and
  [M6d.7e1b](#m6d7e1b--several-windows-on-windows) done on 2026-12-13, then M6d.7e2, cut in three
  that day ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)): done,
  [M6d.7e2a](#m6d7e2a--uwuis-bar-under-weston-and-mutter), on 2026-12-13; then
  [M6d.7e2b](#m6d7e2b--the-frames-shadow), cut in two on 2026-12-14
  ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)): done,
  [M6d.7e2b1](#m6d7e2b1--uwuis-frame-with-margins-drawn-cheaply), on 2026-12-14; then
  [W1](#w1--the-hosts-windows-job-made-reliable), done on 2026-12-14; then
  [M6d.7e2b2](#m6d7e2b2--wayland-gives-the-frame-its-margins), done on 2026-12-14; then
  [M6d.7e2c](#m6d7e2c--windows-bar-in-uwuis-layout), cut in two on 2026-12-14
  ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)): done,
  [M6d.7e2c1](#m6d7e2c1--windows-frame-around-uwuis-bar), on 2026-12-14; then
  [M6d.7e2c2](#m6d7e2c2--windows-buttons-and-snap-layouts), then M6d.7c3b, done on 2026-12-24, and
  with it M6d.7c and M6d.7e whole; what is left of M6d.7 is M6d.7d, on track C.
- In progress on track C: [M6d.7d](#m6d7d--macos), macOS, cut in four on 2026-12-24
  ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)): done,
  [M6d.7d1](#m6d7d1--uwui-tested-on-macos-its-channel-there), that day; then
  [M6d.7d2](#m6d7d2--macoss-window-frames-and-pointer), cut in two that day
  ([ADR-0342](adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md)): done,
  [M6d.7d2a](#m6d7d2a--one-whole-window-on-macos), that day, and
  [M6d.7d2b](#m6d7d2b--macoss-sizes-several-windows-and-an-application-without-one), on 2026-12-25.
  M6d.7d3 and M6d.7d4 wait for uwui's 1.0.
- Stage 6c, paused since 2026-11-06, M6c.Q2e its last milestone done: its plan is in
  [`stage-6c.md`](stage-6c.md), with what each milestone left waits for
  ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).
- Beside this stage: [Stage 7](stage-7.md)'s design, trial and foundations, on Track D.
- After Stage 6d: uwui's stages, in its repository, to its 1.0
  ([`ROADMAP.md`](ROADMAP.md#uwuis-stages)); beside them, *Hunna Wood* moved out for
  `games/open-world`, the first milestone of Stage 6e
  ([`ROADMAP.md`](ROADMAP.md#stage-6e--the-market-measured)), then Stage 7's systems and the rest
  of Stage 6c ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).

## Stage 6d — uwui leaves the engine

Exit criterion ([`ROADMAP.md`](ROADMAP.md#stage-6d--uwui-leaves-the-engine)): uwui's code in its
repository, its CI green on Linux, Windows and macOS and its builds for the web and Android;
the engine depending on it, the editor's and the game's checks and budgets unchanged; how an
application is written decided; uwui's Stage 1 cut into milestones
([ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)).

Each milestone:

- records the design of a part in a new ADR;
- adds a dependency only when it first uses it, put to the owner first;
- keeps the editor and *Hunna Wood* working, their checks and budgets run at each push;
- measures the budgets of the [quality bar](ROADMAP.md#4-quality-bar) that it touches, and of
  [uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#2-quality-bar), and records how long CI's jobs take in
  [`measurements.md`](measurements.md), each within its limit of 20 minutes, and the times of
  compiling ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md));
- from M6d.4, adds to uwui's benchmarks the counters and the discriminating cases of each phase
  that it touches, checked in CI ([ADR-0199](adr/0199-uwuis-targets-tools-and-references-narrowed.md));
- may be cut in two at its start.

Figures of the programs that leave other frameworks belong to uwui: they go to its repository's
`docs/measurements.md`. GPU measures wait while the owner plays on the machine.

Out of scope: what uwui's first stage builds after the move, the trials, touch, fonts given as
bytes, the authoring API built, drawing, images, motion, components and the four ports
([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages)); the editor moved onto uwui's components,
by the engine's ports.

Open risks:

- The canvas in a browser: not tried until the web's trial, after uwui's 1.0, through WebGPU alone
  ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- `slime-color` stays in the engine, uwui gets a colour of its own: the engine's lowest crate,
  `slime-reflect`, depends on nothing of uwui's
  ([ADR-0296](adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)).
- Docks' layouts and shortcuts saved by users, read by a new reader.
- KWin and Mutter headless in CI: a session bus each, events dropped before a device is resumed, a
  first key lost; no tool of libei's drives them.
- The history filtered at the move must hold no personal data.

### M6d.0 — The figures before

The stage starts from figures measured, and from screens of reference chosen before any work and
never tuned for. Each screen has two figures: the owner's program gives the floor, the port's
check; the rivals give the bar to beat, the best of them criterion by criterion
([ADR-0198](adr/0198-screens-of-reference-and-the-rivals-measured.md)). The screens are written in
[uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#screens-of-reference).
The programs' and the rivals' figures go to uwui's
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md); the
engine's, to [`measurements.md`](measurements.md). The other repositories are read, never written:
their programs are built from clones. Cut in three at its start.

### M6d.0a — The screens and the owner's programs

- **Goal.** The screens frozen; the floor of the owner's programs and the engine's own costs
  measured.
- **Crates.** `slime-render`'s tests; `scripts/`; Slatty's and Opium's repositories, read only.
- **Delivers.** The four screens of reference, written in uwui's quality bar. Slatty's library
  measured again by `slatty-measure`, as on 2026-11-05. Opium's table of songs measured on a fake
  library of 8,500 local songs, with Opium's own scripts: its start to its first frame, its memory
  with the table open; its rest, frames and power need a person's input to open the table without
  the screenshot mode, which repaints five times a second, and wait for M6d.0b. [ADR-0180](adr/0180-one-canvas-and-the-frameworks-foundations.md)'s
  figures: what `Renderer::new` costs an application in start, memory and video memory against the
  canvas alone; what a program on uwui compiles, its crates, its build time and its size; its two
  others, a start and the rest, at M6d.0b.
- **Done when.** Each figure is measured, or says why not; the screens are written down.
- **How to test.** `slatty-measure`, Opium's own scripts through uwui's `scripts/opium-measure.sh`,
  `scripts/canvas-cost.sh --gpu` and `scripts/uwui-program.sh`, on a machine at rest.
- **Measured.** The engine's figures in
  [`measurements.md`](measurements.md#m6d0a-the-renderer-against-the-canvas-and-a-program-on-uwui);
  Slatty's and Opium's in
  [uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md). Slatty's scrolling,
  on the owner's display, was measured with its window beside others, not alone on the output.

### M6d.0b — Measured from outside, and ten "Hello, World!"

- **Goal.** Any application measured the same way, without a probe in its code.
- **Crates.** None; uwui's `scripts/`; the programs' repositories, read only.
- **Delivers.** A method, and its scripts in uwui's repository, that read from outside an
  application's frames, start, memory, rest and power; checked against Slatty's probe. In motion,
  while it scrolls and animates, it reads too the application's CPU, thread by thread, the
  compositor's CPU, which shows a window that sends its whole content at each frame, and the GPU's
  load and power: a rate held can hide their cost. Memory after a list is scrolled and after it
  is closed; the 95th percentile of frames beside the 99th; presentations missed. A person's input given in a headless
  compositor: ADR-0191's `wlrctl` in sway moved and clicked a pointer that never reached Opium's
  window, why not established. Opium's table of songs at rest, scrolled, and its wave moving,
  measured by it. ADR-0180's two figures that M6d.0a left: the `widgets` example's start to its
  first useful frame, against the bar's budget, and its rest under Wayland and under Xwayland. gpui-kit's
  "Hello, World!", and the same written with GPUI and gpui-kit, Flutter, Compose for the desktop,
  Electron, Tauri, Qt Quick, Slint, Iced and egui, as each one's documentation shows, measured;
  and GPUI alone, the tenth ([ADR-0200](adr/0200-applications-measured-from-outside.md)).
- **Done when.** The method agrees with Slatty's probe within a stated margin; each program is
  measured, or says why not.
- **How to test.** The method run on Slatty beside its probe: uwui's `scripts/slatty-check.sh`.
- **Measured.** The method, its check against Slatty's probe, Opium's table and the ten
  "Hello, World!" in [uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md);
  the `widgets` example's start and rest in
  [`measurements.md`](measurements.md#m6d0b-a-program-on-uwuis-start-and-rest-measured-from-outside).
  The `widgets` example never rests, its progress bars moving; the processor's power is not
  measured, its sensor read by root alone. Opium's table scrolled on the owner's display, at
  M6d.0c, in
  [uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#opiums-songs-on-the-owners-display-2026-11-06):
  as smooth as in sway, Umbriel spending nearly twice sway's processor.

### M6d.0c — The applications of the market

- **Goal.** The bar to beat, measured on the same screens.
- **Crates.** None; uwui's `scripts/`.
- **Delivers.** Measured by M6d.0b's method, through uwui's `scripts/market.sh`: Steam on the
  owner's account, Nautilus and gThumb on Slatty's 10,000 covers; Spotify and Cider on the
  owner's accounts; Zed scrolling a file of 100,000 lines. Each figure names the application's
  version, its date, and the size of the library it ran on. Strawberry, Elisa, GNOME Music and
  Heroic set aside by the owner during the milestone
  ([ADR-0201](adr/0201-the-rivals-narrowed.md)).
- **Done when.** Each figure is measured, or says why not; the bar of each screen is written in
  uwui's quality bar.
- **How to test.** M6d.0b's method, pointed at each rival.
- **Measured.** The rivals and Opium's table on the owner's display in
  [uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-applications-of-the-market-2026-11-06);
  the bar of each screen in
  [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#the-bar-of-each-screen).
  `measure.py`'s stillness, wrong when a busy thread ended, was fixed on the way; Electron's and
  Tauri's starts of M6d.0b, measured again, stand. Not measured: the processor's power, read by
  root alone.
- **By hand.** The owner: the very modest laptop's inventory and its measures; the music player's
  Android prototype in Compose, on the Pixel. The laptop's inventory was given on 2026-11-06, from
  `lshw -short` and `inxi`, and is written in
  [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#machines);
  what it lacks and its measures wait for the owner (below).

### M6d.1 — How an application is written

The owner decides how an application on uwui is written, from prototypes measured on the screens
of reference. No code is kept: the prototypes live on a branch of this repository, where uwui's
tree still is, then are thrown away; their figures go to uwui's
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md). Each
question is put to the owner, recorded in an ADR, and uwui's open decisions are updated as each
ADR lands. Cut in four at its start, on 2026-11-06, in the order of the questions' dependencies:
the state model decides whether Rust's code can be reloaded and who owns the interface's tasks
([ADR-0202](adr/0202-how-m6d1-compares-ways-of-writing-an-application.md)). How the models are
compared, the criteria, the screens and their scripted interactions, is that ADR's.

### M6d.1a — The survey and the protocol

- **Goal.** What the field does on each question, and how the models will be compared.
- **Crates.** None; a document in uwui's repository.
- **Delivers.** [The survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md),
  each reference read on what it brings, each fact with its source, version and date: Floem for
  signals; GPUI with gpui-kit for views that say they changed, and its executor; Iced for
  messages; Makepad and Slint for the format of layouts; Dioxus, Flutter and Jetpack Compose for
  Rust's code reloaded; [Rune](https://github.com/anomalyco/rune) for motion that runs no view
  again; SwiftUI read only, without a Mac to measure it
  ([ADR-0199](adr/0199-uwuis-targets-tools-and-references-narrowed.md)). The protocol of
  comparison, put to the owner one question at a time and recorded in
  [ADR-0202](adr/0202-how-m6d1-compares-ways-of-writing-an-application.md).
- **Done when.** The survey covers each question; the protocol is decided and recorded.
- **Measured.** Nothing: a milestone of documents. The references' figures in the survey are their
  authors'.

### M6d.1b — How state changes the interface

The owner chooses the state model from four, today's rebuild by keys as the control, signals,
views that say they changed, and messages, each prototyped over uwui's tree and measured as
[ADR-0202](adr/0202-how-m6d1-compares-ways-of-writing-an-application.md) says. Cut in three at its
start, on 2026-11-06: the ideal code is put to the owner before any prototype, and the bench is
checked on the control before the other models are compared on it.

ADR-0202's method, refined at its start:

- Counts, of work, allocations, bytes and items dirtied, are exact: the prototypes run on one
  thread, on data made in the program, without chance. Each is taken once, and checked equal on a
  second run, which shows any that is not. Times are the median of 21 runs, with their range, in
  release builds on the high tier's machine: enough runs for a median that a few slow ones do not
  move, in seconds.
- Lines are counted after rustfmt with its defaults, edition 2024, by uwui's
  [`scripts/count_code.py`](https://github.com/Slime-Corp/uwui/blob/main/scripts/count_code.py);
  concepts as each file's header lists them, one bullet each.
- Whether a model allows each reload is answered without `subsecond` or `serde`, whose ADRs are
  M6d.1c's: a function's body by a table of the entry points' addresses that the test swaps, as
  `subsecond` does; a type's state by a form that does not depend on its layout, written by hand
  and read into the changed type. The state is then checked: the scroll, the selection, a field's
  text, the filter and a page open. How long a reload takes is M6d.1c's.

### M6d.1b1 — The ideal code

- **Goal.** Each screen's code as an application's author would want to write it, in each model,
  before any prototype.
- **Crates.** None; files in uwui's repository.
- **Delivers.** For each of the four models and the four screens of
  [ADR-0202](adr/0202-how-m6d1-compares-ways-of-writing-an-application.md), in uwui's
  [`docs/ideal-code/`](https://github.com/Slime-Corp/uwui/blob/main/docs/ideal-code/README.md),
  the screen's code, formatted by rustfmt, its lines and its concepts counted; beside it, the
  references' own examples of the same kind of screen, their lines and concepts. ADR-0202's method
  reviewed.
- **Done when.** The owner has read the code and agreed that the prototypes start: done on
  2026-11-06.
- **Measured.** Lines and concepts, in the ideal code's README; no program runs.

### M6d.1b2 — The bench, on the control

- **Goal.** ADR-0202's instruments, checked on today's model before the others are compared on
  them.
- **Crates.** None kept but the benchmarks' allocator, which counts bytes too; the rest on a
  branch, thrown away.
- **Delivers.** Each phase of a frame timed and counted; the display list's items changed, out of
  all; the time from an input to the display list that shows it, on a clock that the test moves;
  the memory held open and after a close; a frame where nothing changed; the display list compared
  with a new interface's after each scripted interaction; the screens' data made in the program.
  What the four models share, built once on the branch, as
  [the ideal code](https://github.com/Slime-Corp/uwui/blob/main/docs/ideal-code/README.md#what-the-prototypes-must-add-to-uwuis-tree)
  lists it: elements made without a style, a grid, the selection of a grid and a list, a theme by
  its name, frames asked for, each frame's time, an element's style as it appears, the wave. The
  control prototyped from its ideal code and measured on each screen. The command that runs
  the measures, documented for the owner's very modest laptop.
- **Done when.** The control's figures are in uwui's
  [`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md), and
  the bench shows the control's own mistake, a revision not moved, as a wrong render: done on
  2026-11-06.
- **Measured.** Each criterion of ADR-0202 for the machine, for the control, without a window:
  [the control's figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-control-on-m6d1bs-bench-2026-11-06),
  with how the bench measures, the command for the owner's laptop, and the lines that the
  prototype forced to change.
- **Where.** The bench and the control's prototype on the branch
  [`m6d1b-bench`](https://github.com/Slime-Corp/SlimeEngine/tree/m6d1b-bench/benches/src/prototypes),
  `slime-benches --prototypes`, which M6d.1b3a extends and which is thrown away once M6d.1b ends;
  on `main`, the benchmarks' allocator, which counts bytes too.

### M6d.1b3a — Three models on the bench

M6d.1b's third part, cut in two at its start, on 2026-11-06: the three models measured together on
one bench, then the choice, which waits for what Opium's, Pluto's and the DAW's long-term
directions ask of uwui ([ADR-0203](adr/0203-pilots-replaced-pluto-and-a-daw.md)).

- **Goal.** Signals, views that say they changed, and messages, measured on the control's bench.
- **Crates.** None kept.
- **Delivers.** The three prototyped on the bench from their ideal code, the lines that it forced
  to change counted; the signals' runtime written by hand for the prototypes, no library added
  ([ADR-0204](adr/0204-signals-written-by-hand-for-the-prototypes.md)). Elements nested as tuples, which the three write and the control
  does not, added to the bench's shared parts; the bench's delay ended by each model's own pending
  work too, not only by a builder asked. Each model's small cases of wrong renders and panics. In
  each, whether a function's body can be reloaded, a type's state migrated, and a task cancelled
  with its component. What moving the editor and *Hunna Wood* to each model would cost, counted in
  their code.
- **Done when.** The three models' figures are in uwui's
  [`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md),
  beside the control's, and each mistake of the ideal code's README shows as a wrong render or a
  panic: done on 2026-11-07, but for three, each shown otherwise. A key forgotten passes the
  focus to another item, which the bench's comparison does not see; a subscription not given up
  costs at rest; and the control's id kept after its builder ran again is no mistake, its
  generation keeping it from naming another element.
- **Measured.** Each criterion of ADR-0202, for each model, screen and scripted interaction,
  without a window:
  [the four models' figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#three-models-beside-the-control-on-m6d1bs-bench-2026-11-07),
  with what the bench added, the mistakes, the reloads, a task cancelled, the lines forced to
  change and the move's cost.
- **Where.** The prototypes on the branch
  [`m6d1b-bench`](https://github.com/Slime-Corp/SlimeEngine/tree/m6d1b-bench/benches/src/prototypes),
  thrown away once M6d.1b ends.

### M6d.1b3b — The choice

- **Goal.** The owner chooses the state model.
- **Crates.** None kept.
- **Delivers.** What the lists of Opium, Pluto's client and the DAW, each of what it asks of uwui,
  mark as general, read in their repositories once written and pushed
  ([ADR-0203](adr/0203-pilots-replaced-pluto-and-a-daw.md)): for each model, whether it covers
  each such need, text that streams in, data in real time at 240 Hz, timelines of great length,
  long tasks cancelled and several windows among them. A need that no
  model covers is put to the owner, with options, before the choice. The screens of reference and
  ADR-0202's criteria stay as they are. The figures of M6d.1b3a put to the owner.
- **Done when.** The model is decided and recorded in an ADR; uwui's open decisions are updated:
  done on 2026-11-07. Signals, with live values, a primitive of uwui's tree for the frame's values
  that no model covered ([ADR-0205](adr/0205-signals-change-uwuis-interface.md)).
- **Slatty's check.** Slatty, back among uwui's first programs
  ([ADR-0206](adr/0206-slatty-ported-again-the-daw-later.md)), wrote its list after its interview,
  in [its repository's `docs/uwui-needs.md`](https://github.com/Slime-Corp/Slatty/blob/main/docs/uwui-needs.md).
  Each need that it marks as general was checked against signals and live values on 2026-11-07:
  none left uncovered. Three rest on what ADR-0205 leaves to later milestones: changes from other
  threads gathered into the next frame and a signal's state migrated across a reload (M6d.1c),
  and timers at the granularity that they show (uwui's first stage). The one that it marks new,
  signals fed by a state outside uwui in batches, by parts and by key, is a list fed by its
  changes and a batch of sets gathered into the frame, as the prototype's bindings wait for the
  frame's build.
- **The engine's check.** The engine's own list, [`uwui-needs.md`](uwui-needs.md), was checked the
  same way on 2026-11-07: none left uncovered. A HUD's values at each frame are live values; the
  editor's hierarchy of 100,000 entities is a list fed by its changes by key; a clock for each root,
  the game's paused or slowed, feeds signals' timers and motion; an interface's state kept in a
  save and rewound rests, as the reload does, on a signal's state named (M6d.1c).
- **Measured.** Nothing new: M6d.1b3a's figures.

### M6d.1c — Rust's code reloaded, and the executor

Rust's code reloaded with its state kept, and the interface's tasks, on signals. The prototypes go
on from M6d.1b's bench, on the branch `m6d1c-bench`, thrown away once M6d.1 ends. Cut in three at
its start, on 2026-11-07, one question and one review each, in the order that ADR-0210 gives
([ADR-0210](adr/0210-signals-named-for-a-reload.md)); M6d.1c3 cut in two at its start, on the same
day ([ADR-0212](adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md)). Done on
2026-11-07, with M6d.1c3b.

### M6d.1c1 — Signals named, and a type's state migrated

- **Goal.** A signal's state kept across a reload of its type.
- **Crates.** None kept. On the branch, `slime-benches` takes `serde` and `serde_json`, already in
  the lock file.
- **Delivers.** Signals named by their authors in their scopes, `RwSignal::kept` and
  `Stored::kept`, their values written through `serde` by their scopes' paths and their names, and
  read again into their types; a signal not named starts again. Shown by tests on Slatty's library:
  a body changed, a signal added before the others, a signal renamed, a value that no longer
  reads; and apart: a field added to a kept type, a grid's cell whose state follows its item, a
  document's lines kept with their signals, a read that fails midway, two names alike, a value
  that cannot be written; and the two limits of a scope's path, a part used twice in one scope and
  an element added before a dynamic view.
- **Done when.** Decided and recorded: done on 2026-11-07, in
  [ADR-0210](adr/0210-signals-named-for-a-reload.md).
- **Measured.** The reload timed in the program, from its call to the frame that shows it, without
  the compiler's part, which M6d.1c3a times; the state kept; what names cost the bench's screens.
  In [uwui's `docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#signals-named-across-a-reload-2026-11-07).

### M6d.1c2 — The executor, and other threads

- **Goal.** The interface's tasks, and other threads' changes, on signals.
- **Crates.** None kept.
- **Delivers.** The interface's executor, its tasks bound to components and cancelled with them,
  run on time simulated in tests, and its waker; other threads' changes to signals gathered into
  the next frame, the interface's thread never waiting; another thread's handle on a signal kept
  valid across a reload.
- **Done when.** Each question is decided and recorded: done on 2026-11-07, in
  [ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md). Tasks owned by their
  scopes, their timers on the frame's clock, the host waiting for the next deadline; other threads
  holding a channel's sender, never a signal; the receiver made outside the view, so that a reload
  keeps it. Shown by tests: on Slatty's downloads, 10,000 games whose progress another thread
  sends, a burst and a batch shown whole in the next frame, and a sender valid across a reload,
  nothing lost; apart, a timer that the host waits for, a frame at rest while 1,000 tasks wait,
  senders on four threads while frames run, a task's budget of values a poll, a channel made
  within a view closed with it, a task cancelled in its own poll, and an application closed with
  tasks waiting.
- **Measured.** A change from another thread to the frame that shows it; what a frame at rest costs
  with tasks waiting. In
  [uwui's `docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-interfaces-executor-and-other-threads-2026-11-07).

### M6d.1c3a — A function's body reloaded through subsecond

- **Goal.** A function's body reloaded with its state kept, timed.
- **Crates.** None kept. On the branch, `slime-benches` takes `subsecond` and `tungstenite` behind
  its feature `hot`, and its thread-locals move to a crate of their own, `slime-bench-locals`.
- **Delivers.** Slatty's library reloaded under `dx serve --hot-patch`, its view's body changed
  and saved by the bench, the patch applied between two frames and the view run again through
  `subsecond`'s table, the kept signals keeping the state; on a crate of the size of Slatty's
  interface, views of the library's shape added by its `build.rs`. Each run fails if the frame
  does not show the change with the scroll, the selection, the filter and the page kept. The same
  change built again by cargo, timed beside it. Whether the reload works on the web and on
  Android, weighed from the survey.
- **Done when.** Decided and recorded: done on 2026-11-07, in
  [ADR-0212](adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md). A body reloaded
  through `subsecond`, its patches compiled and sent by `dx`, applied by the host between two
  frames; `uwui dev` compiling with line tables alone, which keeps the budget of a change seen;
  no thread-local in the crates that a patch links again, uwui's reached through functions
  neither generic nor inlined; the web and Android covered by `subsecond` and `dx`, not tried.
- **Measured.** The time from a change saved to the frame that shows it, at two sizes and two
  levels of debug information; the state kept across each reload; the same change built again by
  cargo. In
  [uwui's `docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#a-functions-body-reloaded-through-subsecond-2026-11-07).

### M6d.1c3b — The rivals' reloads, timed

- **Goal.** The rivals' reloads of a function's body timed, beside uwui's.
- **Crates.** None kept. In uwui's repository, a step of `scripts/measure.py`.
- **Delivers.** A step of `measure.py` that saves a change to a file and times the first frame
  that the compositor shows changed; the reloads of Dioxus, Iced, GPUI, Makepad, Slint, Flutter and
  Compose Hot Reload timed with it on their own examples, as each runs here: uwui's frozen
  "Hello, World!" where one exists, Dioxus's and Makepad's added. Each download outside the
  package managers put to the owner first.
- **Done when.** Each rival's reload timed, or why it could not be; uwui's open decision on
  Rust's code closed; M6d.1c marked done. Done on 2026-11-07: six rivals timed, Makepad's change
  never shown here, its cause not found;
  [ADR-0212](adr/0212-a-functions-body-reloaded-through-subsecond-and-dx.md) stands, none of the
  rivals timed reloading Rust faster than `dx` allows; the open decision closed in
  [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages).
- **Measured.** From a change saved to the first frame that shows it, the median of 21; the state
  that each keeps, measured as its process and its window kept, the rest read in uwui's survey. In
  [uwui's `docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-rivals-reloads-2026-11-07).

### C1 — Compiling within its budgets

Not a milestone of uwui's: the engine's compiling, between M6d.1c3b and M6d.1d, as
[ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md) has it done now.

- **Goal.** A change of a game's code to the game running again within its budget in a debug build,
  and every budget of compiling measured ([`ROADMAP.md`](ROADMAP.md#budgets)).
- **Crates.** The workspace's `Cargo.toml` and profiles; no crate's code.
- **Delivers.** One set of features for the whole workspace, so that an engine change is compiled
  once for the game and the editor; dependencies optimised in debug builds; a faster linker chosen
  by measure, put to the owner as a dependency before it is added; a profile for shipping, with
  optimisation across crates; the times of compiling measured.
- **Done when.** The figures are in [`measurements.md`](measurements.md), each budget within or its
  debt written in [`debt.md`](debt.md); CI is green on Linux and Windows.
- **Measured.** The steps of the section "Compiling, Ryzen 7 5800X" of `measurements.md`, before and
  after, and the shipping build.
- **Result.** Done on 2026-11-08, CI green on Linux and Windows
  ([ADR-0221](adr/0221-compiling-within-its-budgets.md)):
  - Dependencies optimised at the first level in debug builds.
  - mold links in the Nix shell.
  - The examples' editor's Play builds with the workspace's features, one line of
    `examples/editor.rs` changed on the owner's choice.
  - A profile `shipping`, optimised across crates.
  - Every budget measurable today within, the game's change by about a tenth, with mold; three
    sets of features remain, `cargo build --workspace`, a game with its editor, and the examples
    with the tests, in
    [`debt.md`](debt.md) ([`measurements.md`](measurements.md#c1-after-ryzen-7-5800x)).

### M6d.1d — Layouts, styles and the host

The rest of how an application is written, and what M6d.5's host API takes from it. Cut in two at
its start, on 2026-11-09, in the order of the questions' dependencies
([ADR-0222](adr/0222-what-a-theme-is.md)): the structure that a theme may change decides what a
layout describes, and the look that an application names at its start is a theme.

### M6d.1d1 — Themes, and styles written in code

- **Goal.** What a theme is, and how an application writes its styles.
- **Crates.** None kept. The prototypes go on from M6d.1c's, on the branch `m6d1c-bench`.
- **Delivers.** What a theme is: its values, its rules and the components' structure, which a
  theme may change, so that uwui's official themes are crates of their own
  ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)). Styles written in code
  beside the themes' files. A style's change reloaded while the application runs.
- **Done when.** Each question is decided and recorded; a theme that changes a component's
  structure is written in the decision's examples.
- **Measured.** A style's change seen, against the budget of 2 s.
- **Result.** Done on 2026-11-09, CI green on Linux and Windows:
  - A theme holds values, rules and each component's parts, written as data; the component keeps
    its behaviour, focus, keys and meaning; the example's switch is a box with a tick in the core's
    look and a pill with a thumb in Material 3 Expressive
    ([ADR-0222](adr/0222-what-a-theme-is.md)).
  - An element's own style written in code, with its states, naming the themes' values by tokens,
    under the user's layer ([ADR-0223](adr/0223-styles-written-in-code-through-tokens.md)).
  - `uwui dev` watches the files and sends them over its one connection, which relays `dx`'s
    patches
    ([ADR-0224](adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md)).
  - A style sheet's change, the program's part, within the budget of 2 s by far, the state kept
    ([uwui's figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#a-style-sheets-change-seen-2026-11-09));
    the tool's whole, when it is built.
  - [uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#9-themes-that-change-a-components-structure)
    reads what ten references let a theme change of a component's parts.

M6d.1d2 was cut in two at its start, on 2026-11-09, layouts first: a look holds parts, written in
their notation ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)).

### M6d.1d2a — Layouts, their notation and their reload

- **Goal.** How an application writes its layouts, and how a layout's change reaches it.
- **Crates.** None kept. The prototypes go on from M6d.1d1's, on the branch `m6d1c-bench`, which
  takes `kdl` 6.7.1 on the owner's go.
- **Delivers.** The format of layouts and their reload, the same format describing a theme's parts
  ([ADR-0222](adr/0222-what-a-theme-is.md)); its files sent by `uwui dev` as a theme's are
  ([ADR-0224](adr/0224-a-files-change-reaches-the-application-through-the-development-tool.md)).
- **Done when.** Each question is decided and recorded; uwui's open decision on the format of
  layouts is closed.
- **Measured.** A layout's change seen, against the budget of 2 s.
- **Result.** Done on 2026-11-09, CI green
  ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)):
  - A layout is a screen's structure as data: elements, names, classes, literal texts, slots, and
    the commands that its buttons run; no expression, no style.
  - Code binds a named element by its name, through methods that a macro generates and the
    compiler checks; a name keys its element and the scopes below it.
  - Layouts and a theme's parts are KDL 2.0, the engine's UI documents among them, read by a
    reader of uwui's own; the other documents stay TOML.
  - A layout's change, the program's part, within the budget of 2 s by far, the state kept and the
    view's function not run again
    ([uwui's figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#a-layouts-change-seen-2026-11-09)).
  - `kdl` 6.7.1 overflows its stack on some inputs: the prototype guards the cases found, not
    every input.

M6d.1d2b was cut in two at its start, on 2026-11-09, the start and the look first: the two halves
share no decision
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)).

### M6d.1d2b1 — An application's start and its look

The first half of M6d.1d2b, cut in two at its start
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)). It follows
the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** How an application starts, and the look that each of its roots names.
- **Crates.** None kept.
- **Delivers.** Each of these decided:
  - an application started in one call, and where the call lives, the engine compiling no second
    desktop host beside `slime-platform`'s;
  - the look named at every way of starting: the one call, and a host that embeds uwui, as the
    engine, a Kotlin activity that gives a surface, or a web page that exists; none chosen in
    silence ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)), and ADR-0190's
    "the default" amended;
  - what a look is, as a theme of [ADR-0222](adr/0222-what-a-theme-is.md); how an application's
    sheets and parts stack over it; one macro for an application's files;
  - the system's preferences that a look follows, and on Linux the desktop's portal;
  - blank, named Plain, defined, usable and accessible from its first frame, its name told apart
    from the *blank window*;
  - M6d.5 updated for them.
- **Done when.** Each question is decided and recorded.
- **Measured.** Nothing.
- **Result.** Done on 2026-11-09, CI green
  ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)):
  - An application in the core's look names one crate, a *facade*, which holds `run` and chooses
    the host by platform; an attribute writes each platform's entry; `run` never returns; the
    engine depends on neither the facade nor uwui's hosts, which a check of M6d.7 proves.
  - Every root is given its look and its target when it is made, never by default; a look is a
    value, from code or from texts that the host gives, replaced while the root runs, its state
    kept.
  - An application's themes, sheets and parts stack over its look in ADR-0223's order; its parts
    for a component replace the look's whole; one macro, `files!`, embeds every file in every
    build.
  - A look follows the system's preferences, forced colours and saving power among them, read by
    one crate of uwui's that the engine's platform layer calls too; less motion keeps brief fades.
  - Blank is *Plain*, a variant of the core's look in forced colours' roles; the blank window
    keeps its name.
  - What each platform gives of a frame's time, of input's and of its preferences, read for
    M6d.1d2b2, is in
    [uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#10-the-systems-preferences).

### M6d.1d2b2 — The time that motion reads

The second half of M6d.1d2b
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)). It follows
the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The time of each frame that motion reads, and what timers, the executor and input's
  events read.
- **Crates.** None kept.
- **Delivers.** Each of these decided, as the attack on M6d.1d2b's draft raised them: the time
  that a frame's motion reads, for each target; what follows a late frame, and the engine's real
  time that reached uwui uncapped against [ADR-0107](adr/0107-the-execution-model.md); what a
  root's clock drives; what timers and tasks read; how often motion asks for frames; input's
  events' times; `frame_time`, the time's types and the time of day; M6d.5 updated.
- **Done when.** Each question is decided and recorded.
- **Measured.** Nothing: whether each compositor gives presentation times, and how much frames'
  starts vary at 240 Hz, come at M6d.6 and M6d.7.
- **Result.** Done on 2026-11-10, CI green
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)):
  - Motion reads when its frame shows, one time for each window: given, predicted from past
    presentations, asked, ready under a variable refresh, on the display's grid, or simulated in
    tests; never back. The engine gives the frame's start until M6d.7.
  - Each input event carries a time in the host's clock, converted; winit gives none, so the
    desktop host stamps reception, debt measured at M6d.7. A fling starts at its input's time, a
    transition at its first frame.
  - One host clock that counts a suspend, on every platform but the web.
  - No cap after a late frame: motion placed by its formula; the engine's interface reads real
    time uncapped by decision, and the debt on its clock closes.
  - A root's clock is its time and speed at each frame, a game's interpolated between its steps;
    hover, press, focus and uwui's own timings stay on the host's clock; what runs during a pause
    is a root of its own.
  - Two kinds of deadline: what changes the drawing waits while its root does not show; a task's
    timer, and a task woken outside a frame, wake the host without a frame.
  - A motion asks for a frame when its drawing changes visibly, under a cap that divides the
    refresh, halved for lasting motion while saving power.
  - `frame_time` gives way to `now`, `shown_at` and `next_frame`; two types, `Instant` and
    `RootTime`; the civil time, its zone and offset through the timer at a granularity.
  - What each platform gives of X11's Present, Android's past presentations, Windows'
    presentation manager, saving power, clocks across a suspend and the time of day is in
    [uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#more-of-a-frames-time-of-power-and-of-clocks).

M6d.1d2b2 closed M6d.1d2b, M6d.1d2, M6d.1d and M6d.1. Next, [M6d.2](#m6d2--typed-styles).

### M6d.2 — Typed styles

- **Goal.** uwui's styles cascade as typed values, without the engine's reflection.
- **Crates.** `uwui`, `slime-editor`, `hunnawood-editor`.
- **Delivers.** Styles typed per component, as typed declarations
  ([ADR-0229](adr/0229-styles-typed-as-declarations.md)), merged by the cascade; the themes' named
  values resolved by type; no colour hidden in a component's defaults, each taken from its theme;
  styles written in code as M6d.1 decides: an element's own style with its states, the themes'
  values named by tokens, under the user's layer
  ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md),
  [ADR-0223](adr/0223-styles-written-in-code-through-tokens.md)). The part of a style that a theme
  adds, and rules typed for each of a component's parts, move to uwui's first stage
  (ADR-0229).
- **Done when.** A property test: any style written as before reads the same through the typed
  cascade; a test finds no colour in the components' defaults; the look's image tests and counters
  are unchanged; CI is green.
- **Measured.** The editor's interface and its counters; a frame that styles again after a change
  of theme.

Cut in two at its start, on 2026-11-10, the cascade first: the tokens, the defaults and the styles
in code are changes of behaviour that the old cascade cannot check
([ADR-0229](adr/0229-styles-typed-as-declarations.md)).

### M6d.2a — The typed cascade

The first half of M6d.2, cut in two at its start, on 2026-11-10
([ADR-0229](adr/0229-styles-typed-as-declarations.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's styles cascade as typed declarations; reflection stays only to read the
  documents, until M6d.3.
- **Crates.** `uwui`, a new proc-macro crate of uwui's, its name settled at M6d.10a;
  `slime-benches`. The editor's and the game's checks run unchanged.
- **Delivers.**
  - A derive that generates, from `Style` and its nested types, nested enums of declarations; a
    rule's part as a list of them; the cascade applying them to a `Style`, a `match` each, its
    readers unchanged. An element's own style stays a whole `Style` until M6d.2b, its declarations
    those of its fields whose bits differ from the default's.
  - A rule sets a colour whole; a part that sets a channel alone is refused.
  - A table of what each kind of element reads; a rule that names a kind and sets what it does not
    read is refused; the look's `[scroll]`, `[list]` and `[split]` trimmed.
  - One equality, by the floats' bits, for an own style's difference and for the styles made that
    elements share: today two own styles that differ only by `-0.0` share one style.
  - `whole_colors` and the reflected cascade removed from `Ui`.
- **Done when.**
  - A property test: random rules and own styles over every leaf, `-0.0` and NaN among their
    values, compose the same through the reflected cascade and the typed one, compared by bits.
  - The styles of the `widgets` example's tree under the look, in every theme of colours and
    density, and of the editor's window on the yard, kept as fixtures that outlive the reflected
    cascade.
  - A test checks the table: a leaf changes a kind's drawing exactly where the table says that the
    kind reads it; tests of the two refusals.
  - The look's image tests unchanged; the counters unchanged, but the allocations and bytes of a
    frame that styles again, which fall and are recorded; CI green.
- **How to test.** `cargo test -p uwui -p slime-editor`;
  `cargo run -p slime-benches -- --counters`; `scripts/check.sh`.
- **Measured.** `ui.tree.editor`, `ui.tree.look` (a frame after the look's colours changed, the
  frames of the transition that it starts) and the editor's counters, before and after, on the
  owner's machine at rest.
- **Result.** Done on 2026-11-10, CI green
  ([ADR-0229](adr/0229-styles-typed-as-declarations.md)):
  - A rule is a list of typed declarations, which `uwui-macros`'s derive generates from `Style`'s
    types; the cascade applies them, and no reflection runs when an element is styled. Reflection
    still reads the documents, until M6d.3.
  - A rule sets a colour whole. A rule for a kind sets only what that kind reads, after a table
    that a test checks against every kind's drawing; eleven rules of the look that set more were
    trimmed, no image changed.
  - Own styles are shared by their bits: two that differed by a signed zero shared one style.
  - A property test of 3 000 random cases, and two fixtures recorded through the reflected
    cascade, the `widgets` example's 1 212 elements in six looks and the editor's window's 103,
    read the same through the typed cascade.
  - Under the editor's look, the frame that styles every element again takes 27 % less time and
    allocates 7 % less; reading the look's documents allocates 7 % more until M6d.3, debt that the
    owner accepted ([measurements](measurements.md#m6d2a-the-typed-cascade)).
  - The part of a style that a theme adds waits for uwui's first stage, where a theme reads it.

### M6d.2b — Tokens, defaults and styles in code

The second half of M6d.2 ([ADR-0229](adr/0229-styles-typed-as-declarations.md)).

- **Goal.** A component's colours taken from its theme by typed tokens, and styles written in
  code as [ADR-0223](adr/0223-styles-written-in-code-through-tokens.md) decides.
- **Crates.** `uwui`, `slime-editor`, `slime-devui`, `hunnawood-editor`, the examples.
- **Done when.** Tests: a state set in code beats a rule's state; a field set in code to its
  default beats a rule; the size of text reaches every text but icons, and a list's rows; a
  missing token warns once; the call's place is kept; no colour in
  the components' defaults, each kind drawn on an empty theme and each colour traced to a token;
  the look's image tests and counters unchanged; CI green.
- **Measured.** The editor's interface and its counters; `ui.tree.look`'s frame after a change of
  theme and its transition.

Cut in two at its start, on 2026-11-10, the theme's side first: the styles written in code read
what the roles and the defaults decide
([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)).

### M6d.2b1 — The roles and each kind's defaults

The first half of M6d.2b, cut in two at its start, on 2026-11-10
([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** No colour hidden in a component's defaults: each kind's colours taken from its look
  through the core's roles.
- **Crates.** `uwui`, `slime-benches`, the examples. The editor's and the game's checks run
  unchanged.
- **Delivers.**
  - The core's seven roles and their fallbacks, read once as colours when the interface takes its
    themes; a role's value of another type refuses the themes; a role that the themes lack takes
    its fallback, with one warning for each role and interface, given only when themes are given.
  - Each kind's base style from the roles, in one table with what each kind reads;
    `Style::default()` without a colour but transparent; the styles made shared by kind too.
  - The look's themes and the `interface` example's giving each role.
  - The bench's own style that writes white text written again, since it would now win over the
    rules.
- **Done when.**
  - A test draws every kind, in each configuration of the test of what each kind reads, under a
    theme that gives each role a colour of its own: every colour drawn is a role's, transparent,
    or a literal that the test names; every colour that a kind reads draws its role.
  - Tests: an interface given no theme draws in the fallbacks; a role's value of another type is
    refused, by its theme and name; a role lacking takes its fallback and is warned of once.
  - The look's image tests unchanged; the two fixtures of styles recorded again where a kind's base
    changed a leaf that it does not draw, the images proving that nothing drawn changed; the
    counters unchanged but those of reading the look's documents, recorded again; CI green.
- **How to test.** `cargo test -p uwui --features editor-look`; `cargo test -p slime-examples
  --test widgets --test editor`; `cargo run -p slime-benches -- --counters`; `scripts/check.sh`.
- **Measured.** `ui.tree.editor`, `ui.tree.look` (a frame after the look's colours changed, the
  frames of the transition that it starts) and the editor's counters, before and after, on the
  owner's machine at rest.
- **Result.** Done on 2026-11-10, CI green
  ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)):
  - The core declares seven roles, read once as colours when the interface takes its themes. A
    role's value of another type, or a colour with a channel that is no finite number, refuses
    the themes; a role lacking takes its fallback, today's colour, with one warning.
  - Each kind starts from a base made from the roles, in one table with what the kind reads;
    `Style::default()` holds no colour but transparent; the styles made are shared by base too.
  - A test draws every kind, in each configuration of the test of what each kind reads, under a
    theme that gives each role a colour of its own: every colour drawn is a role's, transparent,
    or a literal that it names, the picker's content and markers and an image untinted; every
    colour that a kind reads is drawn in its role.
  - The images are unchanged. The fixtures of the styles were recorded again: 1 195 of their
    1 315 elements changed, only on colours that their kind does not draw.
  - No frame changed beyond the runs' spread. Reading the look's documents allocates 4 % more,
    and the frame of the change 288 bytes more, the card having expected only the first; the
    machine was not at rest during the measures
    ([measurements](measurements.md#m6d2b1-the-roles-and-each-kinds-defaults)).
  - Code that writes a colour transparent now takes its kind's role even where no rule selects
    the element: a known debt widened, followed at M6d.2b2 ([`debt.md`](debt.md)).

### M6d.2b2 — Styles written in code

The second half of M6d.2b ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)).

- **Goal.** Styles written in code, with their states and the themes' values named by tokens,
  under the user's layer, as [ADR-0223](adr/0223-styles-written-in-code-through-tokens.md)
  decides.
- **Crates.** `uwui`, `uwui-macros`, `slime-editor`, `slime-devui`, `slime-app`,
  `slime-benches`, `hunnawood`, the examples.
- **Delivers.** Decided at its start, with the owner: a declaration's payload holding at each
  colour and length whether it is a literal or a token, and whether it records the state that set
  it, which [ADR-0227](adr/0227-the-time-that-motion-reads.md)'s two clocks read; the token as a
  public type, and an application's own tokens and their lists; the derive's list of colours and
  lengths, which transitions then read in place of their list kept by hand, and the user's layer
  and forced colours later; styles written in code with their states and ADR-0223's order, the
  call's place kept; the user's layer: the size of text, the density's factor on the lengths that
  code writes, the colours that code writes giving way under high contrast; the debts that code
  cannot set a field to its default against a rule, and that an own style's arrays, lists and
  options replace the rules' whole; a field of text named by a theme; which of the 179
  `Style::default()` calls and 222 assignments of a style's field outside uwui move, and when;
  whether a style's change in code is timed through `subsecond`, which the workspace lacks.
- **Done when.** Tests: a state set in code beats a rule's state; a field set in code to its
  default beats a rule; the size of text reaches every text but icons, and a list's rows; a token
  that the themes lack warns once; the call's place is kept;
  transitions read the derive's list and move every colour that a style holds; the look's image
  tests unchanged, and its counters but those that fall; CI green.
- **Measured.** The editor's interface and its counters; `ui.tree.look`'s frame after a change of
  theme and its transition.

Cut in two at its start, on 2026-11-10, behaviour first, each abstraction with its first reader
([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)): the tokens and the payload have
no reader until the user's layer, which tells a literal written in code from a token.

### M6d.2b2a — An element's own style written in code

The first half of M6d.2b2, cut in two at its start, on 2026-11-10
([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An element's own style written in code, with its states, under the order of
  ADR-0231: a rule's state over a base set in code, the code's states over the rules'.
- **Crates.** `uwui`, `uwui-macros`, `uwui-render`, `slime-editor`, `slime-devui`, `slime-app`,
  `slime-benches`, `hunnawood`, the examples.
- **Delivers.**
  - The derive numbers a style's leaves, an array one for each element, and says which lay out.
  - An own style as the declarations that code wrote, with their states, built by
    `Element::style(|s| ...)`, which keeps its call's place; a hover or a press without the fields
    that lay out; a debug warning, once, for a hover or a press written for a kind that the
    pointer never reaches.
  - The constructors without a style, `Ui::add_root` and `Ui::open_layer` taking the builder's
    function; every call site of the repository moved, writing only what it wrote apart from the
    default before.
  - The cascade's mask order; the styles made shared by the own states that hold too.
  - The look's keyboard focus shown on a list's rows, a row's marks, links and a notification's
    close button, in a commit of its own.
- **Done when.**
  - Tests: a state set in code beats a rule's state; a rule's state beats a base set in code; a
    base set in code beats a stateless rule that follows a stateful one; a field set in code to its
    default beats a rule; a width set in code keeps the rule's height; an own hover shows where no
    rule names `Hovered`, and goes; a hover's builder offers no field that lays out (a doc test that
    fails to compile); the call's place read back against `file!()` and `line!()`; every leaf
    through the mask order; the property test's rules against reflection, as before.
  - The look's image tests and the two fixtures of styles unchanged; the counters unchanged but
    those recorded again, each with its reason; a counter of a frame that builds again; CI green.
  - A test draws each of the four buttons focused by the keyboard and finds `$focus`.
- **How to test.** `cargo test -p uwui --features editor-look`; `cargo test -p slime-examples
  --test widgets --test editor`; `cargo run -p slime-benches -- --counters`; `scripts/check.sh`.
- **Measured.** `ui.tree.editor`, `ui.tree.look` and the editor's counters, before and after, on
  the owner's machine at rest; `uwui`'s compile times, its derive grown
  (`scripts/compile-times.sh`).
- **Result.** Done on 2026-11-10, CI green
  ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)):
  - An element's code writes its own style, `Element::style(|s| ...)`, with its states; what it
    sets is kept whatever its value, an array by element. The place of each call is kept, which
    M6d.9a gives to agents.
  - The cascade takes the mask order: the rules in their order, then the own base where the last
    rule that set a field names no state, then the own states that hold. A random test checks it
    against a model; a test runs every one of the 66 leaves through it. A hover or a press written
    in code offers no setter that lays out.
  - The constructors lost their `Style`; every call site of the repository moved, writing only
    what it wrote apart from the default before: the fixtures of the styles and the images are
    unchanged.
  - The look shows the keyboard's focus on rows, marks, links and a notification's close.
  - A frame that builds again allocates 12 % more, each element's declarations in a list of its
    own; no frame's time changed beyond the runs' spread, the machine not quite at rest; the times
    of compiling were not measured, other sessions building
    ([measurements](measurements.md#m6d2b2a-an-elements-own-style-written-in-code)).
  - A change of a control's size, which a state may now write, lays the element out again.

### M6d.2b2b — Tokens and the user's layer

The second half of M6d.2b2 ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).

- **Goal.** The themes' values named in code by tokens, and the user's layer over what code
  writes, as [ADR-0223](adr/0223-styles-written-in-code-through-tokens.md) decides.
- **Crates.** `uwui`, `uwui-macros`, `slime-benches`, the examples.
- **Done when.** Tests: the size of text reaches every text but icons, and a list's rows
  ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md));
  a token that the themes lack warns once; a token's value of another
  type refuses the themes; transitions read the derive's list and move every colour that a style
  holds; the look's image tests unchanged, and its counters but those that fall; CI green.
- **Measured.** The editor's interface and its counters; `ui.tree.look`'s frame after a change of
  theme and its transition.

Cut in three at its start, on 2026-11-11, each abstraction with its first reader
([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)):
transitions and the frame of a change of theme, which no image test sees, apart; then the user's
layer, in which everything that code writes is a literal; then tokens, which the user's layer tells
from a literal.

### M6d.2b2b1 — Transitions and the frame of a change of theme

The first third of M6d.2b2b, cut in three at its start, on 2026-11-11
([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Transitions move every colour that a style holds, from the derive's list, and the frame
  after a change of theme and its transition stay within targets of allocations.
- **Crates.** `uwui`, `uwui-macros`, `slime-benches`.
- **Delivers.**
  - The derive lists a style's colours, from the fields marked `#[declare(color)]`; a colour
    unmarked fails to compile.
  - Transitions read that list in place of their own; the backdrop of a layer's root joins it.
  - Elements that move alike, from the same colours towards the same style since the same time,
    share one style shown, made once at each frame; an element styled again leaves them.
  - Drawing again a text that the cache of texts holds copies neither its style nor the cache's
    key.
  - `ui.tree.look` counts a frame of the transition; CI bounds both frames.
- **Done when.**
  - Tests: a transition moves every colour of the derive's list, the backdrop and a shadow's
    among them; elements that move alike show one style; an element styled again during its
    transition ends on its own target while the others end on theirs.
  - The targets of ADR-0232 met for the frame of the change and for the first frame of its
    transition, checked by `--counters`.
  - The look's image tests and the two fixtures of styles unchanged; the counters unchanged but
    those recorded again, each with its reason; CI green.
- **How to test.** `cargo test -p uwui --features editor-look`; `cargo test -p slime-examples
  --test widgets --test editor`; `cargo run -p slime-benches -- --counters`; `scripts/check.sh`.
- **Measured.** `ui.tree.look` and `ui.tree.editor`, before and after, on the owner's machine at
  rest, with the owner's go.
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)):
  - Transitions move every colour that a style holds, from the derive's list; a field that names
    `LinearColor` without its mark fails to compile. A modal layer's backdrop now fades with a
    change of theme.
  - Elements that move alike share one style shown, made once at each frame; three tests show that
    elements that differ by their target, by the colours they started from or by their start share
    nothing.
  - The cache of texts finds a text without copying its key, and paint lays a label's text out
    from its node.
  - Under the editor's look, the frame after a change of colours allocates 8.8 times for each
    element styled again, against 31.5 and a target of 20; the first frame of its transition 7.8
    for each element drawn, against 30.5 and a target of 19, which `--counters` checks
    ([measurements](measurements.md#m6d2b2b1-transitions-and-the-frame-of-a-change-of-theme)).
  - The images and the two fixtures of styles are unchanged. The frames' times were not measured:
    the owner's machine could not be at rest.
  - What drawing again still allocates is debt, followed at uwui's first stage
    ([`debt.md`](debt.md)).

### M6d.2b2b2 — The user's layer over what code writes

The second third of M6d.2b2b
([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)), its
questions decided at its start, on 2026-11-11
([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The size of text that the user chose reaches every text but icons, and a list's rows;
  the user's preferences are given as one value.
- **Crates.** `uwui`, `slime-benches`, the examples; `slime-editor`, which gives less motion.
- **Delivers.**
  - `Preferences` in uwui's core, the size of text and less motion, given by
    `Ui::set_preferences`, which replaces `Ui::set_reduced_motion`; every call site moved.
  - `TextSize`, a curve of sorted stops, linear by default, `TextSize::factor`; a stop or factor
    not finite, a ratio outside 0.5 to 3, or stops out of order refused.
  - The size of text applied in the cascade's fourth step to every text's size, the rules' and the
    code's, but a text whose first font is its style's font of icons; the styles made again when
    it changes.
  - A list's rows grown by the curve's ratio at the list's size of text, whole in pixels of the
    screen, read through one accessor.
  - uwui's and the `widgets` example's boxes of fixed width that hold a text made least widths.
  - `ui.tree.look` counts the frame after a change of the size of text; CI bounds it by the same
    tree's first frame at that size, for each element.
  - Density and more contrast leave what code writes as numbers: nothing built.
- **Done when.**
  - Tests: the size of text reaches a text sized by a rule or by code, not an icon; a curve
    interpolates its stops and refuses what it must; a list's rows grow and never overlap, at
    scales 1.25 and 2 and at 200 % text; less motion through `Preferences` ends transitions; a
    colour and a length written in code stay under high contrast and the compact theme.
  - At 200 %, no text of the `widgets` example, its layers open, cut by its box or by any ancestor
    up to the first that scrolls.
  - The images and the editor's fixture of styles unchanged, the `widgets` example's recorded
    again where it writes least widths; the other counters unchanged; CI green.
- **How to test.** `cargo test -p uwui --features editor-look`; `cargo test -p slime-examples
  --test widgets --test editor`; `cargo run -p slime-benches -- --counters`; `scripts/check.sh`.
- **Measured.** `ui.tree.look` and `ui.tree.editor`, and the editor's counters, before and after,
  on the owner's machine at rest, with the owner's go.
- **Found before its start:** in [ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md#context).
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)):
  - A program gives the user's size of text and less motion as one value,
    `Ui::set_preferences(Preferences { .. })`, in place of `Ui::set_reduced_motion`.
  - The size of text, a curve of stops or a factor, scales every text's size in the cascade's last
    step, whoever wrote it, but icons'; a list's rows grow with it, their height whole in pixels of
    the screen, read in one place, so that rows no longer overlap at a scale that is not whole.
  - Density and high contrast leave what code writes as numbers; a test checks it under the look's
    compact and high-contrast themes.
  - At 200 %, no label, button, toggle, segment, tab or check box of the `widgets` example is cut;
    uwui's sheet of shortcuts, the example's labels and values and its statistics were the five
    that were, and a field's, a menu item's or a title's text is not checked
    ([`debt.md`](debt.md)).
  - The frame after a change of the size of text allocates no more for each element than the same
    tree's first frame at that size, which CI checks; its times were not measured, the machine not
    at rest ([measurements](measurements.md#m6d2b2b2-the-users-layer-over-what-code-writes)).
  - The images are unchanged; the `widgets` example's fixture of styles was recorded again for its
    least widths alone.

### M6d.2b2b3 — Tokens

The last third of M6d.2b2b
([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)), its
questions decided at its start, on 2026-11-11
([ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)). It follows the rules
of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The themes' values named in code by tokens of four kinds, declared by each crate.
- **Crates.** `uwui`, `slime-benches`, the examples.
- **Delivers.**
  - `Token<K>` of the kinds `Color`, `Length`, `Duration` and `Number`, its fallback a value, an
    sRGB colour or another token; a crate's list, `Tokens`; `Ui::declare_tokens`, which refuses
    a name declared again with another kind or fallback.
  - The core's seven roles as public tokens, in place of `ColorRole`.
  - `set_style` reads each declared token once: a value of another kind, not finite, or a negative
    duration refuses the themes; a token lacking takes its fallback with one warning, only when
    themes are given; a token written but not declared, the same.
  - The own style's setters take a literal or a token of their kind; two own styles are the same
    only if they name the same tokens.
  - The `interface` example declares and writes its own tokens.
  - A counter of a tree whose own styles name tokens.
- **Done when.**
  - Tests of each refusal and warning above; a token follows the look's compact and high-contrast
    themes where a number written in code stays; a duration in a padding fails to compile; a token
    and a literal of the same value share no style.
  - The images and the two fixtures of styles unchanged; the counters unchanged but the new one;
    CI green.
- **How to test.** `cargo test -p uwui --features editor-look`; `cargo test -p slime-examples
  --test widgets --test editor`; `cargo run -p slime-benches -- --counters`; `scripts/check.sh`;
  the `interface` example drawn into an image on lavapipe, before and after.
- **Measured.** `ui.tree.look`, `ui.tree.editor` and the new counter; `uwui`'s compile times, its
  setters generic; on the owner's machine at rest, when track B builds nothing.
- **Found before its start:** in [ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md#context).
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)):
  - Code names a theme's value by a token of its kind, `s.padding(SPACE).background(FACE)`; a
    duration where a length goes does not compile. A crate lists its tokens and a program declares
    each list once; `set_style` reads each in its kind and refuses a value of another kind, a
    number that is not finite or a negative duration.
  - The core's seven roles are public tokens. A token that the themes lack, or that no list
    declared, takes its fallback, with one warning; the themes are read for the tokens declared
    alone. A cycle of fallbacks between `static` tokens is refused when its list is declared.
  - A token follows the look's compact and high-contrast themes through the names that a theme
    gives it, where a number written in code stays the author's. The `interface` example names its
    spaces by its own tokens; its image is unchanged.
  - A declaration of an own style keeps its 56 bytes, the place of its token held in the room
    that its state leaves: holding the token itself, the frame that builds the editor's inspector
    again allocated 1.5 % more bytes.
  - A tree whose own styles name tokens allocates 8.79 times for each element styled after a
    change of colours, within the target of 20. Two frames of `ui.tree.look` allocate 864 bytes
    more, each own style kept holding a list of its tokens, which the owner accepted; every other
    counter, the images and the two fixtures of styles are unchanged. The times were not measured,
    the machine not at rest, debt that `debt.md` follows
    ([measurements](measurements.md#m6d2b2b3-tokens)).
  - A theme's number that a rule names and that is not finite now refuses the themes too, the
    debt of the look's foundations paid where the milestone opened its code.
  - The look's own tokens and a text named by a theme wait for uwui's first stage and M6d.3; the
    tokens read by the canvas, planned for M6d.4, moved to uwui's first stage
    ([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md),
    [`debt.md`](debt.md)).

<a id="m6d3--documents-with-serde"></a>

### M6d.3 — Documents in KDL

- **Goal.** uwui reads and writes its documents in KDL with a reader of its own, and the files
  that users saved open as before.
- **Crates.** `uwui`, a new crate of uwui's for KDL, `uwui-macros`, `slime-cook`, `slime-assets`,
  `slime-editor`, `slime-color`, `slime-reflect`, `hunnawood`, the examples.
- **Delivers.** Themes, style sheets, shortcuts and docks' layouts written in KDL, read by uwui's
  own reader, without `serde`, `toml` or a feature; a rule's declarations read by code that their
  derive generates, unknown fields refused as reflection refuses them
  ([ADR-0229](adr/0229-styles-typed-as-declarations.md)); a theme's values in groups that give
  their kinds, and a field of text named by a theme; the cooked form the text, checked;
  `LinearColor`'s reflection in `slime-reflect`; the primary modifier `Primary`, Ctrl on Linux and
  Windows, ⌘ on macOS, and a menu's shortcut shown as its platform writes it
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
- **Done when.** Every document of the repository, converted, and the docks' layouts that the
  editor saved, kept as fixtures, read the same as before; a table that wrote Ctrl reads as the
  primary modifier, and its menu shows it as Linux, Windows and macOS write it; `cargo tree -p uwui`
  holds neither `slime-reflect` nor `slime-serialize`; CI is green.
- **How to test.** `cargo test -p uwui -p slime-cook -p slime-editor`.
- **Measured.** Reading the editor's documents at its start.

Cut in three at its start, on 2026-11-11, the reader first: every document of uwui becomes KDL, and
the reader that ADR-0225 planned for uwui's first stage comes first
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). Closed by
[M6d.3c3](#m6d3c3--reflection-out-of-uwui) on 2026-11-12.

### M6d.3a — uwui's reader of KDL

The first third of M6d.3, its questions decided at its start, on 2026-11-11
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). It follows the
rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui reads KDL 2.0 with a reader of its own, bounded, conformant to KDL's official
  tests, its errors at their line and column.
- **Crates.** A new crate of uwui's, below `uwui` and `uwui-macros`, its name settled at M6d.10a.
  Nothing else changes behaviour.
- **Delivers.**
  - A reader of KDL 2.0 into a flat tree: nodes and entries in arrays, a node's children a range,
    each with its span; strings borrowed where they hold no escape; type annotations; duplicates
    kept.
  - Its limits: the input's size, a depth of 64, a count of nodes and entries; the first error of
    syntax with its line, its column and what is wrong.
  - One writer of a tree, in the normal form of KDL's tests.
  - KDL's official tests, from `main` at `f490278`, in a folder of their own under CC BY-SA 4.0,
    out of uwui's published package, and their runner.
  - Random inputs from a seed printed on failure, run by `cargo test`, `bolero` refused by its
    pinned `indexmap`; the test of damaged files of
    [ADR-0102](adr/0102-a-damaged-file-gives-an-error.md); a round trip.
  - `.gitattributes` fixing the line endings of `*.kdl`.
- **Done when.**
  - Every valid case of the official tests reads and prints its expected normal form; every case
    meant to fail is refused.
  - Inputs deeper, larger or holding more nodes than the limits are refused at their place; no
    input of the random target or of the damaged files panics; a document read, written and read
    again gives the same tree.
  - CI green, Linux and Windows.
- **How to test.** `cargo test -p` the new crate; `scripts/check.sh`.
- **Measured.** The time and the allocations of reading, and the memory for each byte read, on a
  document of the editor's look's size and on a large one; the new crate's compile time.
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - `uwui-kdl` reads KDL 2.0 into a flat tree whose nodes, entries and strings name their place in
    the text, a string of one line without escapes borrowed; it never recurses, and refuses a text
    past its limits of size, depth and count of items at its place. It passes every case of KDL's
    official tests, kept with their licence out of uwui's package; its normal form reads again to
    the same tree.
  - Random inputs from a printed seed and the engine's damaged files never make it panic. `bolero`
    could not join the workspace, its derive pinning `indexmap` below `toml_edit`'s: a fuzzer
    guided by coverage waits for uwui's first stage ([`debt.md`](debt.md)).
  - It reads some 100 MB a second, a document of the look's size in 0.27 ms, in 28 allocations; a
    document holds some six bytes for each byte of its text, and the most nodes that its default
    limits allow 50 MB ([measurements](measurements.md#m6d3a-uwuis-reader-of-kdl)).
  - The frames of a transition after a change of colours, untimed since M6d.2b2b1, take 30 % less
    time than before it, measured under some load; the times of compiling `uwui` and `uwui-kdl`
    were not measured, the machine not at rest ([`debt.md`](debt.md)).
  - `uwui-kdl` and `uwui-macros` gained the licence files that uwui's crates hold.

### M6d.3b — Themes and style sheets in KDL

The second third of M6d.3 ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
Cut in two at its start, on 2026-11-11, themes first: some 2,700 lines before a first check, past
what ADR-0241 refused. Each document's cooked form, its text checked, comes with its half, not at
M6d.3c, and the precisions of the notation that the halves need were decided with the cut
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)'s status).

- **Goal.** uwui reads its themes and style sheets in KDL, through code that its derive generates,
  and reflection no longer reads them.

### M6d.3b1 — Themes in KDL

The first half of [M6d.3b](#m6d3b--themes-and-style-sheets-in-kdl), cut on 2026-11-11
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). It follows the
rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui reads its themes in KDL, each value of the kind that its group gives, and
  reflection no longer reads them.
- **Crates.** `uwui`, `uwui-kdl`, `slime-cook`, `slime-assets`, `slime-benches`, the examples; CI's
  cache keys, for the cooker's new dependency.
- **Delivers.**
  - A theme's values in the groups `color`, `length`, `duration`, `number` and `text`; a duration
    with its unit; a name taking its group's unit, a unit on a name refused; a share in a colour
    function named from `number` alone.
  - A stack's names resolved once, without recursion, chains and nested functions bounded; a name
    keeps the kind that the first theme gave it, the error naming both places; `#null` refused.
  - Tokens read from the values resolved; today's sheets, still TOML, read them through an adapter
    that M6d.3b2 removes.
  - Errors at their line and column, gathered up to a cap.
  - The repository's themes converted, `.theme.kdl`; a theme cooked as its text, checked; the
    cooker's two-part extensions, `.theme` refused by name; `Theme::from_binary` gone.
- **Done when.** Random themes resolve the same through the reflected reader and the new one, bit
  for bit; the fixture of the repository's documents, the two of styles and the look's images
  unchanged; tests of each refusal, a deep nesting refused without overflow; CI green.
- **Measured.** The allocations and the time of reading the look's documents.
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - uwui reads its themes in KDL, each value in its group's kind; a stack's names are followed once
    without recursion, a chain counted by its depth whatever the order of its names, colour
    functions nested eight deep at most; every refusal of the card, a number past an `f32` and a
    colour that is no finite number among them, at its line, the errors gathered up to sixteen, in
    time linear in the theme.
  - The reflected reader stays as a test's oracle: random stacks of themes give the same tokens
    and declarations bit for bit, and the repository's themes, converted to `.theme.kdl`, read to
    the fixture recorded before them. The reflected reader overflowed its stack on functions
    nested deep and on shares naming each other in a cycle.
  - A theme is cooked as its text, checked by `uwui-kdl`; the cooker reads two-part extensions and
    refuses a `.theme` of TOML by its name.
  - Reading the look's documents takes 47 % less time and allocates 25 % less, the sheet still read
    through reflection ([measurements](measurements.md#m6d3b1-themes-in-kdl)); uwui's core already
    passes its budget for the web before it reads a document, and the times of compiling `uwui`
    and `uwui-kdl` were not measured, the machine not at rest ([`debt.md`](debt.md)).

### M6d.3b2 — Style sheets in KDL

The second half of M6d.3b. It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui reads its style sheets in KDL, through code that its derive generates, and
  reflection reads no theme and no sheet.
- **Crates.** `uwui`, `uwui-macros`, `uwui-kdl`, `slime-cook`, `slime-assets`, `slime-benches`, the
  examples; `rust-toolchain.toml` and the development shell, for the web's target and brotli.
- **Delivers.**
  - The derive's readers of declarations from KDL's nodes, after ADR-0241's mapping, each number
    marked a length, a duration or a number; the readers of enums, shadows and selectors.
  - A dimension in pixels, bare or `(px)`, or a share, `(%)50`; a grid's track `(fr)1`; a share
    divided by 100 in `f64` and rounded once; a name there a length; `(%)` and `(fr)` refused
    elsewhere. A selector's numbered key written `key=3`.
  - A field of text named by a theme, `$$` for a text that starts with `$`; the look's icons
    moved to its theme.
  - The rules' errors at their line, gathered; M6d.3b1's adapter gone.
  - The look's sheet and the example's, `.style.kdl`, cooked as their text, checked;
    `StyleSheet::from_binary` gone; the sheets written in tests, benches and examples converted.
- **Done when.** A random test of sheets, and the fixture of the repository's documents, read the
  same through the reflected reader and the new one; the two fixtures of styles and the look's
  images unchanged; tests of each refusal; CI green.
- **Measured.** The allocations and the time of reading the look's documents; `uwui`'s compile
  time; the reading's weight in a build for the web, by difference, compressed with brotli.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - uwui reads its style sheets in KDL: `uwui-macros`'s `Declare` generates each struct's reader of
    its fields, a property or a child node, and `Identifiers` each enum's; each number is marked a
    length, a duration or a number, and a rule naming a theme's value of another kind is refused. A
    share `(%)0.7` reads as `0.007` did, divided in `f64`; a field of text names a theme's text, and
    the look's icons are its base theme's. Errors are placed at their line and gathered, in time
    linear in the sheet; a theme and a sheet read a number in its unit through one function.
  - The reflected reader stays the tests' oracle: random sheets over every leaf of a style read the
    same, bit for bit, and the repository's documents to the fixture recorded before them; the
    look's and the example's sheets are `.style.kdl`, cooked as their text, and the cooker refuses a
    `.style` of TOML. The closing review found a property `select=` on a rule dropped unread, now
    refused, and refusals untested, now tested.
  - The owner decided, as it ran, that a theme's value is never named in a name, in every document
    of uwui, a name that starts with `$` refused without an escape.
  - Reading the look's documents takes 0.8 ms, from 5 ms, and allocates 3 376 times, from 95 970
    ([measurements](measurements.md#m6d3b2-style-sheets-in-kdl)). Reading a sheet and a theme
    weighs 34 kB on the web, from 84 kB; uwui's core weighs 2.35 MB compressed against its budget
    of 1 MB, 1.93 MB of it `parley`'s dictionaries of words, which the owner kept as debt, followed
    at uwui's milestone of fonts given as bytes ([`debt.md`](debt.md)). `uwui` compiles again in
    0.95 s, from 0.89 s, measured as the load rose.
  - The toolchain gained the web's target, and the development shell brotli.

### M6d.3c — Shortcuts, docks and reflection out

The last third of M6d.3 ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).

- **Goal.** Shortcuts and docks' layouts in KDL, the cooked form the text, and reflection out of
  uwui.
- **Crates.** `uwui`, the reader's crate, `slime-cook`, `slime-assets`, `slime-editor`,
  `slime-devui`, `slime-color`, `slime-reflect`, `hunnawood`, the examples.
- **Delivers.** Shortcuts and docks' layouts in KDL, a layout written by a writer over values or by
  a builder of trees, decided at its start, its version written, read leniently; the editor's saved layouts migrated once; the primary modifier
  `Primary`, a text field's keys through it, the platform a value, chords compared as they resolve,
  a menu's shortcut shown as its platform writes it; a table of shortcuts cooked as its text,
  checked, `Shortcuts::from_binary` and the cooked binary gone; `LinearColor` described by
  `slime-reflect`; the `Reflect` derives, `S::named` and the
  registry gone from uwui, the tests that walked types by reflection written again.
- **Done when.** The editor's layouts as saved, its default and a user's with floating and closed
  panels, and one written before them, read the same; a scene as text, a scene cooked and the dev
  overlay's values read the same; a table that wrote Ctrl reads as `Primary`; a test shows each
  platform's way to write a shortcut; `cargo tree -p uwui` holds neither `slime-reflect` nor
  `slime-serialize`; the `interface` example's image unchanged; CI green.
- **Measured.** Reading the editor's documents at its start; the cooker's compile time.

Cut in three at its start, on 2026-11-12: shortcuts, then docks' layouts, then reflection out, each
reader compared with the reflected one before reflection leaves; shortcuts and docks first, since
M6d.4b1 touches their crates; a dock's layout written by hand over `uwui-kdl`'s printers of values
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)'s status).

### M6d.3c1 — Shortcuts in KDL

The first third of M6d.3c, cut at its start, on 2026-11-12
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)'s status). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui reads its tables of shortcuts in KDL, a chord names the primary modifier, and a
  shortcut shows as its platform writes it.
- **Crates.** `uwui`, `slime-cook`, `slime-assets`, `slime-editor`, the examples; `slime-devui`'s
  table alone, with the owner's go.
- **Delivers.**
  - Tables in KDL, `.keys.kdl`, read by hand, errors at their line, gathered; the repository's
    tables and those of tests converted, `Ctrl` written `Primary`.
  - `Primary`, Ctrl on Linux and Windows, ⌘ on macOS; the platform a value, from the target, that
    tests set; chords compared as they resolve on it; a text field's keys through it.
  - A menu's shortcut and the sheet of shortcuts as the platform writes them: `⇧⌘Z`,
    `Ctrl+Shift+Z`.
  - A table cooked as its text, checked; `.keys` refused; `Shortcuts::from_binary` gone; the
    reflected reader the tests' oracle until M6d.3c3.
- **Done when.** Random tables, and the editor's tables recorded before them, read the same
  through both readers; a table that wrote Ctrl reads as `Primary`; a test shows each platform's
  way; tests of each refusal; the `interface` example's image unchanged; CI green.
- **Measured.** Reading the editor's documents at its start; the cooker's compile time.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - uwui reads its tables of shortcuts in KDL, `scope global { Primary+Z edit.undo }`, by hand,
    each error at its line and gathered; what has no meaning yet, a chord that ends with a
    modifier or joins none, an empty name and a name that starts with `$` are refused, and so are
    two chords of a scope that are the same keys on any platform, found in time linear in the
    table, the error naming the line of the first.
  - `Primary` is Ctrl on Linux and Windows and ⌘ on macOS; the platform is a value of the
    interface, `Ui::set_platform`. A text field copies, pastes, undoes and redoes through it, and
    on macOS moves by words with Option and to a line's or the text's ends with ⌘ and the arrows,
    as Apple lists them. A menu, the sheet of shortcuts and the editor's first hint show a chord
    as the platform writes it: `⇧⌘Z` in Apple's order and symbols, `Ctrl+Shift+Z` in Microsoft's
    order, the Windows key first on Windows, Super last on Linux.
  - The repository's tables are `.keys.kdl`, `Ctrl` written `Primary`; a cooked table is its text,
    checked, and a `.keys` of TOML is refused by name; `Shortcuts::from_binary` is gone. The
    reflected reader stays the tests' oracle until M6d.3c3: random tables, half of them writing
    `Primary` for `Ctrl`, read the same both ways, and the editor's tables read to the fixture
    recorded before them, byte for byte. The `interface` example's image is unchanged.
  - The closing review found ⌘Y in a field falling through to the editor's redo on macOS, and the
    sheet of shortcuts failing on two chords that show alike, both fixed and tested.
  - Reading the editor's two tables allocates 324 times, from 1 117, and took half the time,
    some 45 µs ([measurements](measurements.md#m6d3c1-shortcuts-in-kdl)); the cooker's time of
    compiling again was not measured, the machine busy ([`debt.md`](debt.md)). What macOS shows and
    types waits for the owner's check on a Mac.

### M6d.3c2 — Docks' layouts in KDL

The second third of M6d.3c, its questions decided at its start, on 2026-11-12
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)'s status). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A dock's layout in KDL, and the layouts that the editor saved migrated once.
- **Crates.** `uwui`, `uwui-kdl`, `slime-editor`, `slime-benches`.
- **Delivers.**
  - A layout written and read by hand in `uwui::dock`: `version 1`, `default "editor 1"`, then
    its tree, `Split …` at the top; a later version left as it is; read leniently within its
    version, a default strictly.
  - `uwui-kdl`'s printers of names, texts and numbers, an `f32` read back to its bits.
  - The editor's layout in `<program>.layout.kdl`, migrated once from the TOML file, read a last
    time by copies of the layout's types in the editor, never written again.
  - The editor's default and `Program::layout` in KDL; `CHANGELOG.md`'s breaks.
- **Done when.** The editor's default, a user's layout with floating and closed panels, and one
  written before them, kept as fixtures, read the same as before; random layouts read the same
  both ways, bit for bit; a layout migrated comes back under its default; a damaged file is set
  aside; CI green.
- **Measured.** Reading the editor's documents at its start, `ui.tree.look`; the cooker's compile
  time, at rest.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - A dock's layout is a document of KDL that `uwui::dock` writes and reads by hand, `version 1`,
    then `default "editor 1"`, then its tree, `Split side_by_side=#true { children share=0.25 {
    Tabs chosen=0 { panels hierarchy } } … }`, then `floating` and `closed`. Read leniently, what
    it does not know is left out with a warning; strictly, an error; each error at its value's
    line. A later version is not read; a layout whose splits lie deeper than a document is read is
    not written.
  - `uwui-kdl` writes a name, a text and a number, the one place that writes KDL's values; an `f32`
    is written in its shortest decimal and read back rounded once, `Number::to_f32`, where a read
    through an `f64` rounded ±7.038531e-26 twice.
  - The editor keeps `<program's name>.layout.kdl`; where it finds none, it reads the file of TOML
    of earlier editors a last time, through copies of the layout's types, writes its layout in KDL
    and never writes the older file again. A layout of a later format is left as it is, not
    written over during the run. The editor's default and `Program::layout` are KDL, read strictly.
  - The editor's default, a user's layout with floating and closed panels and one written before
    them are fixtures, read and migrated as before; random layouts read the same through both
    readers, bit for bit. The editor ran in a headless compositor on a copy of a user's layout,
    which it migrated to the fixture's bytes, and left a later format's file untouched.
  - The closing review found a later format's file guarded by the window without a test, errors of
    a value of the wrong kind at its node's line, and the default written after a layout set aside
    where nothing called for it; each fixed and tested.
  - Reading the editor's default allocates 50 times; with its panels fitted, 76, from 1 872
    through reflection ([measurements](measurements.md#m6d3c2-docks-layouts-in-kdl)); its time and the cooker's time
    of compiling again were not measured, the machine never at rest ([`debt.md`](debt.md)).

### M6d.3c3 — Reflection out of uwui

The last third of M6d.3c, its questions decided at its start, on 2026-11-12
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)'s status). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Neither `slime-reflect` nor `slime-serialize` in uwui, and `slime-color` depending on
  nothing.
- **Crates.** `uwui`, `uwui-macros`, `slime-color`, `slime-reflect`, `slime-serialize`; one line
  of `scripts/check.sh`, with the owner's go.
- **Delivers.**
  - `LinearColor` described by hand in `slime-reflect`, which depends on `slime-color` with the
    owner's go; its name and fields unchanged.
  - The `Reflect` derives, `S::named`, the registry and the oracles gone from uwui, their verdicts
    on seeded inputs kept as fixtures first; the tests that walked types by reflection written
    again; `Fault::Reflected` and `References::value`, which no engine's type implements, gone.
  - A check in `scripts/check.sh` that `cargo tree -p uwui` names neither crate.
- **Done when.** A scene as text, a scene cooked and the dev overlay's values read the same,
  `LinearColor`'s description kept as a fixture in `slime-reflect`; the fixture of the documents,
  the two of styles, those of shortcuts and layouts, and the `interface` example's image unchanged;
  CI green.
- **Measured.** At rest: `uwui`'s and the cooker's compile times; reading the editor's default
  layout, before and after M6d.3c2.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)):
  - uwui depends on neither `slime-reflect` nor `slime-serialize`, which `scripts/check.sh`
    checks on every target and feature; its styles, selectors and docks' layouts derive no
    `Reflect`, and the registry, `S::named` and the oracles are gone. A document's error is
    `uwui-kdl`'s, `Fault` gone with its one variant left.
  - The oracles' verdicts on seeded inputs are fixtures, recorded beside them before they went:
    100 stacks of themes, 120 sheets, 150 tables of shortcuts and 60 layouts, each its documents
    in KDL and what reflection read from them or that it refused them. The readers of KDL replay
    them, every number bit for bit but a colour's, within 1e-5; Linux reads them to the bit,
    Windows within 3.84e-7. Random layouts are written and read back at each run.
  - The tests that walked a style by reflection walk it by its derive: its colours by the paths
    that `Colors` gives tests, a kind's variants by the names that `Identifiers` lists. The
    cascade's random test checks the typed cascade against a model, checked against the reflected
    cascade on its 3,000 cases before it went; the derive's `apply` and `declared`, which the
    model shares, are checked apart.
  - `slime-reflect` describes `LinearColor` by hand, its description, values and refusals those
    of the fixture recorded from its derive, the type's own prose aside, which stays its
    rustdoc's; `slime-color` depends on nothing, and ADR-0241's status amends ADR-0080 and
    ADR-0085. `References::value` is gone. Scenes, cooked or not, and the dev overlay read
    colours as before; the fixtures of documents, styles, shortcuts and layouts and the
    `interface` example's image are unchanged.
  - The closing review found the layouts' random round trip dropped with the oracle, the
    cascade's model sharing the code it checks, the colours' tolerance written otherwise than
    applied, the tree's check on the host platform alone, `Fault` of one variant and the ADRs'
    statuses silent; each fixed.
  - At rest, `uwui` compiles again in 0.85 s, from 0.93 s, the cooker in 0.57 s as before, and
    the editor's default layout reads in 9.4 µs, from 76 µs through reflection
    ([measurements](measurements.md#m6d3c3-reflection-out-of-uwui)).
  - It closes M6d.3.

### M6d.4 — The canvas in uwui, on wgpu

- **Goal.** uwui draws itself with a wgpu device and a target, without the engine's renderer, on a
  path that WebGL2 takes.
- **Crates.** `uwui-render`, `slime-render`, `slime-gfx`, `slime-app`, `slime-devui`,
  `slime-editor`, `hunnawood`; `AGENTS.md`.
- **Delivers.** First, a prototype thrown away: items handed on as values of instances, against
  items kept in a texture that the shader reads by their index, each counted against
  WebGL2's limits for the drawing that uwui's first stage plans, and measured; the prototype holds
  a blur of what lies behind, a group drawn apart, a transform per item and a path, and its ADR
  records the canvas's passes ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)). Then
  the canvas in `uwui-render` on the layout chosen, taking a device, its queue and a target; the
  engine handing it its device and composing it over its views; image tests on wgpu's GL backend
  at WebGL2's limits, if the owner accepts wgpu's `gles` feature; AGENTS.md's rule on wgpu's types
  naming `uwui-render`.
- **Done when.** The prototype's blur, group, transform and path are measured on its layouts, and
  the canvas's ADR records its passes; the editor, the dev overlay and *Hunna Wood*'s menus draw as
  before in their image tests; a test draws a tree of uwui with a bare wgpu device; CI is green.
- **How to test.** `cargo test --workspace`; `scripts/check.sh`.
- **Measured.** `render.canvas` and `ui.draw.menu`, before and after, at 3840 × 2160 on the
  RX 6900 XT, within the interface's 0.5 ms.

Cut in three at its start, on 2026-11-11: the prototype first, then the canvas moved as it is,
then its layout changed; a token and less motion read when a component is drawn move to uwui's
first stage, with live values
([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)). Closed
with [M6d.4b2](#m6d4b2--the-canvass-layout-chosen) on 2026-11-12.

### M6d.4a — The canvas's prototype and its ADR

The first third of M6d.4, its questions decided at its start, on 2026-11-11
([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)). It follows
the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The canvas's layout chosen by measure, on a path that WebGL2 takes, and its passes
  recorded.
- **Crates.** None of the workspace's: a crate thrown away, on wgpu alone, on the branch
  `m6d4a-prototype`, with wgpu's `gles` feature there alone.
- **Delivers.**
  - Three layouts drawing the screens of `render.canvas`: the storage buffers of today, the
    control; small instances, one format for each kind of item; items in a texture read by
    their index.
  - On each: a blur of what lies behind, a group drawn apart, a transform per item, a path, and
    sRGB's blending without a second view of the target; one element animated over a still screen
    that grows, its work counted.
  - Each run on Vulkan, on a device with WebGL2's limits, and on wgpu's GL backend; each counted
    against WebGL2's limits for the drawing that uwui's first stage plans.
  - The canvas's ADR: the layout, its passes, and what a target must allow.
- **Done when.** The four effects are measured on each layout that WebGL2 takes, their images
  compared with the control's; the ADR is written; CI is green.
- **How to test.** The prototype's runs, on lavapipe and on Mesa's GL.
- **Measured.** GPU and CPU time of each layout and effect at 1280 × 800, 1920 × 1080 and
  3840 × 2160, on lavapipe and on the RX 6900 XT; the bytes written each frame.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)):
  - The prototype, kept on the branch `m6d4a-prototype`, drew `render.canvas`'s two screens and
    the four effects, and one box moving over screens of up to 100,000 items, with four layouts:
    today's storage buffer, the same read field by field, a texture read by index, and instances
    of one format for each kind; on Vulkan, at WebGL2's limits and on OpenGL ES 3.0, on lavapipe,
    Mesa's GL and the RX 6900 XT. wgpu's `gles` feature stayed on that branch.
  - Instances draw once for each change of kind: 287 draws on the game's menu, 2.8 times the GPU
    and 9 times the CPU. The texture works everywhere, 13 to 20 % slower on the RX 6900 XT than
    the buffer read field by field. The canvas keeps one shader that reads either, as the device
    allows; its ADR records its passes and what a target must allow.
  - Every layout keeps the interface's 0.5 ms at 3840 × 2160 on its passes; the prototype's glass,
    four panels, keeps it there and misses the handheld tier's 50 µs
    ([measurements](measurements.md#m6d4a-the-canvass-prototype)); on lavapipe, the effects are
    recorded at 1920 × 1080 alone.
  - Debt, followed at uwui's first stage: turned images on radeonsi's OpenGL ES differ by up to
    10/255; every item is still written each frame ([`debt.md`](debt.md)). M6d.4a touched no
    phase of uwui, so it adds no counter to its benchmarks.

### M6d.4b1 — The canvas on wgpu, as it is

The second third of M6d.4
([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)): its goal,
`uwui-render` drawing with a wgpu device, its queue and a target, without the engine's renderer,
its images unchanged. Cut in two at its start, on 2026-11-12, the move first, then the GPU layer,
so that an image or a time that changes is traced to one of them; the engine lends its device
through a guarded door of `slime-gfx`, and draws uwui from `slime-app`
([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).

### M6d.4b1a — The canvas moved into uwui-render

The first half of M6d.4b1, cut at its start, on 2026-11-12
([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)). It follows the rules
of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The canvas and the glyphs' atlas live in `uwui-render`, still on `slime-gfx`'s
  handles, and the engine draws them through `slime-app`; images and figures unchanged.
- **Crates.** `uwui-render`, `slime-render`, `slime-app`, `slime-devui`, `slime-editor`,
  `slime-benches`, the examples; `scripts/`.
- **Delivers.**
  - The canvas's types, shader and renderer, and its tests, moved into `uwui-render`; a canvas's
    images given when it is drawn, so that a canvas is data alone; `uwui-render` without
    `slime-render`.
  - `Renderer::draw_canvas`, the canvas's types and its shader gone from `slime-render`.
  - `slime-app`'s bridge, which draws a display list or a canvas over the engine's target with its
    images; every caller through it, in the form that M6d.4b1b keeps.
  - The probe of the canvas's cost moved to the benchmarks; `CHANGELOG.md`'s breaks.
- **Done when.** The canvas's tests pass in `uwui-render`; the editor, the dev overlay, *Hunna
  Wood*'s menus and the `interface` and `widgets` examples draw their images unchanged;
  `slime-render` holds no canvas; CI is green.
- **Measured.** `render.canvas` and `ui.draw.menu` before and after, at 3840 × 2160 on the
  RX 6900 XT, within the interface's 0.5 ms; CI's jobs.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)):
  - `uwui-render` holds the canvas, its shader and its renderer, `uwui_render::canvas`, still on
    `slime-gfx`'s handles; a canvas is data alone, its images given when it is drawn; its
    `ImageKind` is the display list's own. `slime-render` holds no canvas.
  - `slime_app::InterfaceRenderer`, the engine's bridge to uwui, draws a display list or a canvas
    with the engine's images, `InterfaceImage`; the dev overlay, the editor, the examples and the
    benchmarks draw through it, the overlay and the editor making it at their first draw. The
    probe of the canvas's cost moved to the benchmarks.
  - Images unchanged: the canvas's tests, moved whole, the editor's and the `widgets` example's
    reference images, the dev overlay's tests, *Hunna Wood*'s menus among them, and the
    `interface` example's image, identical byte for byte to the one before.
  - `render.canvas` and `ui.draw.menu` kept their GPU time at 3840 × 2160 on the RX 6900 XT, and
    their CPU did not grow
    ([measurements](measurements.md#m6d4b1a-the-canvas-moved-into-uwui-render)). A program on
    uwui no longer compiles the renderer; every game compiles `uwui-render`.
  - Debt: none added. The items of [`debt.md`](debt.md) on the canvas that the move touched keep
    their milestones: transforms, and items written only when they change, at uwui's first stage;
    the store's size at M6d.4b2. No counter added: the items and draws counted are the same.

### M6d.4b1b — The canvas on wgpu

The second half of M6d.4b1
([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)). It follows the rules
of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** `uwui-render` draws with a wgpu device, its queue, an encoder and a target, and knows
  no engine crate; the engine lends its device through a guarded door.
- **Crates.** `uwui-render`, `slime-gfx`, `slime-app`; `scripts/`, `AGENTS.md`.
- **Delivers.**
  - `Gpu::with_wgpu`: the loss checked first, the closure in scopes of memory, validation and
    internal errors, the encoder submitted under the engine's lock, a window's image marked drawn,
    the device probed after, a loss before memory, any other error a panic; the engine's targets
    and textures, each checked to be of the device; the adapter's downlevel capabilities.
  - The canvas, the atlas and the canvas's GPU timer on wgpu, recording into the host's encoder;
    a shader checked in scopes of their own; none of wgpu's helpers that panic on a lost device.
  - `slime-app`'s bridge through the door; `uwui-render` without `slime-gfx`.
  - A check in `scripts/check.sh` that only `slime-app` and the engine's tests open the door;
    `AGENTS.md`'s rule on wgpu's types.
- **Done when.** The images of M6d.4b1a, unchanged; a test draws a tree of uwui with a bare wgpu
  device, and a lost one draws nothing without a panic; tests of the door: a loss, memory that
  runs out, an object of another device, a broken shader kept out; CI is green.
- **How to test.** `cargo test -p uwui-render -p slime-gfx -p slime-app`; `scripts/check.sh`.
- **Measured.** `render.canvas` and `ui.draw.menu` at 3840 × 2160 on the RX 6900 XT, against
  M6d.4b1a's, within the interface's 0.5 ms.
- **Result.** Done on 2026-11-12, CI green
  ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)):
  - `slime-gfx` lends its device through `Gpu::with_wgpu`, behind its `wgpu` feature, which
    `slime-app` turns on: a `WgpuLoan` of the device, its queue, the adapter's downlevel
    capabilities, an encoder that the door submits, and `EngineObjects`, the engine's targets and
    textures checked to be of the device. `Gpu::id` lets the bridge check that it draws with the
    device that made it. `scripts/check.sh` checks that only the bridge and the engine's tests
    open the door, and that `uwui-render` names no engine crate but `slime-color`.
  - `uwui-render` draws on wgpu, a `DrawContext` of its host's device, queue and encoder, into a
    texture, its images wgpu's views; its errors are its own, memory that runs out, a shader or a
    pipeline refused. It sets no handler, polls nothing, and times its pass with a readback mapped
    on submit. On a lost device, wgpu refuses to write through the queue a buffer made after the
    loss: the buffers that `uwui-render` makes are filled through their mappings, so that a
    renderer that drew before the loss records on and one made after it draws nothing, without an
    error. A host that opens its own device ignores wgpu's errors once it is lost.
  - Its tests draw on a bare device, a tree of uwui among them, and on a lost one; the door's
    tests lose the device before and inside the closure, run its memory out, lend an object of
    another device and keep a broken shader in the closure's own scopes. `Gpu::wgpu_device`,
    `RenderTarget::without_srgb`, `Gpu::write_texture` and `Blend::Premultiplied`, which nothing
    used any more, are gone.
  - Images unchanged: the canvas's and the drawing tests, the editor's and the `widgets`
    example's reference images, the dev overlay's tests, and the `interface` example's five
    images, identical byte for byte to M6d.4b1a's.
  - `render.canvas` and `ui.draw.menu` kept their GPU time at 3840 × 2160 on the RX 6900 XT; the
    canvas's CPU fell by some 40 %, each item's bytes now laid out in place, after the first form
    on wgpu had cost more than M6d.4b1a
    ([measurements](measurements.md#m6d4b1b-the-canvas-on-wgpu)).
  - Debt: `uwui-render` reads its error scopes at once, which a browser answers later, followed at
    the web's trial; the item on wgpu's worked-around behaviours names the door and
    `uwui-render`'s mappings ([`debt.md`](debt.md)). The items that the milestone's code touches,
    the canvas's transforms and its items written each frame, keep uwui's first stage. No counter
    added: the items and draws counted are the same.

### M6d.4b2 — The canvas's layout chosen

The last third of M6d.4
([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)). It follows
the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's canvas draws on a path that WebGL2 takes.
- **Crates.** `uwui-render`, `slime-benches`; `.github/workflows/`, `scripts/check.sh`, `flake.nix`.
- **Delivers.** The canvas on the layout that M6d.4a chose, one shader reading its items from a
  storage buffer or a texture as the device allows
  ([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)), each
  item's fields read when its kind needs them; image tests on wgpu's GL backend at WebGL2's
  limits, through a `gles` feature of `uwui-render` alone, the owner's choice, in a job other than
  `check (headless)`; uwui's counters and discriminating cases of the canvas checked in CI
  ([ADR-0199](adr/0199-uwuis-targets-tools-and-references-narrowed.md)).
- **Done when.** The canvas's images are those of M6d.4b1, by both ways of reading, on Vulkan and
  on GL; CI is green, each job within 20 minutes.
- **How to test.** `cargo test -p uwui-render`; `scripts/check.sh`.
- **Measured.** `render.canvas` and `ui.draw.menu` at 3840 × 2160 on the RX 6900 XT, against
  M6d.4b1's; then, added to them, what the interface adds to a frame over a view, its own span
  and the passes a frame takes, counted in CI
  ([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md)).
- **Result.** Done on 2026-11-12, CI green, which closed M6d.4
  ([ADR-0247](adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)):
  - One shader reads each item by its index, each field when its kind needs it, through one
    function, `word`, appended to it: from a storage buffer, or from a texture of `Rgba32Uint`
    2048 texels wide where the device's limits allow no storage buffer, or it refuses one to the
    vertex stage, tried in an error scope; a device carries no downlevel flags. The transforms
    follow the items in the same store. A store made anew is filled through a buffer's mapping, a
    texture then copied from it, so that a renderer made after a lost device draws nothing.
    `CanvasRenderer::item_store` and `max_items` say where and how many: 466,033 items in a
    texture at WebGL2's limits. Colours written into `Rgba8Unorm` and `Bgra8Unorm` are encoded, as
    into an sRGB target, the targets that OpenGL ES draws into.
  - wgpu's GL backend through `uwui-render`'s `gles` feature alone, the owner's choice: a part of
    `scripts/check.sh` and a job of CI, `check (gles)`, run the tests at WebGL2's limits on
    lavapipe and on Mesa's OpenGL ES 3.0 on the CPU, refusing any other context; a guard keeps GL
    out of the rest of the workspace. Seven crates join `Cargo.lock`, built by the feature alone.
  - Images: the `interface` example's five images identical byte for byte before and after; both
    stores draw the same bytes on lavapipe, on every kind of item and over the texture's rows, and
    OpenGL ES draws lavapipe's within 1/255 on 106 channels of 65,536.
  - `render.canvas` and `ui.draw.menu` measure what the interface adds to a frame over a view, its
    passes within it, and count its passes, 1, in CI
    ([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md)). The
    canvas's GPU time fell 4 to 11 % on the RX 6900 XT, each field read when needed; its CPU stayed
    within the runs' spread; every screen keeps the interface's 0.5 ms
    ([measurements](measurements.md#m6d4b2-the-canvass-layout-chosen)).
  - Discriminating cases: the stores' and OpenGL ES's images, the store's capacity and its parts
    are tests that CI runs; the benchmarks draw with the engine's device, which has storage
    buffers, so no benchmark runs the texture: its cost on a GPU was M6d.4a's prototype's.
  - Debt: the choice of a texture on a device that refuses storage buffers to the vertex stage,
    and GL's own storage buffers, run nowhere; the interface's budget is not measured without
    timestamps, and its frames alternate by blocks of three, not frame by frame as ADR-0245 writes
    ([`debt.md`](debt.md)). The items that the milestone touched, the canvas's own transforms and
    its items written each frame, keep uwui's first stage, which keeps items across frames.

### M6d.5 — The host's API

- **Goal.** A host drives uwui through one explicit API, and the engine is its first host.
- **Crates.** `uwui`, `slime-app`, `slime-platform`.
- **Delivers.** As [ADR-0181](adr/0181-uwuis-scope.md) decides and M6d.1 shapes: the surface
  created, lost, made again and resized, with its scale; the pointer, multi-touch, the keyboard and
  gamepads as events; the bridge to input methods; the lifecycle; the clipboard; requests for
  frames and the time of uwui's next change, its tasks' timers among them
  ([ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md)), the time of a frame,
  and a waker from any thread; the translation of meaning into
  AccessKit's tree moved into uwui; `slime-app` a host through this API alone. The API checked,
  item by item, against winit, Android, the web, UIKit and AppKit: a target for each root, input
  methods both ways, the insets, the system's preferences, an application's events, and a model of
  menus that macOS's menu bar takes
  ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)). Each root given its target, a
  window, a region of the host's image or a texture, and its look, which may be replaced while it
  runs; the system's preferences and their changes, from uwui's reader, which the engine's
  platform layer calls too; the facade, not the core, holding the one call, so that the engine
  depends on neither the facade nor uwui's hosts
  ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)).
  The times ([ADR-0227](adr/0227-the-time-that-motion-reads.md)): for each window that presents,
  its frame's time and its source, its deadline where given, the display's rate and whether it
  varies; the next frame due and the next wake, a wake running tasks without drawing; each root's
  time and speed; each event's time and its source; the time spent suspended; the types `Instant`
  and `RootTime`; the civil time, its zone, its offset from UTC and their changes; a rate asked for
  a surface.
- **Done when.** `slime-app` reaches uwui through the API alone; a table in the API's ADR says, for
  each item, how it maps or why it needs no mapping on each of the five, on the engine, and on
  winit, split into Wayland, X11, Windows and macOS where it gives nothing; the editor's and the game's
  sessions, rest and input to present are unchanged; CI is green.
- **How to test.** `cargo test --workspace`; `scripts/check.sh`.
- **Measured.** Rest; input to present; the editor's start.
- **Cut in five** at its start, on 2026-11-12
  ([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)): built where it is
  read, the rest described and checked in the table; three channels, events, questions and
  outputs, and one callback, the waker; AccessKit's translation in a crate of its own. The
  system's preferences come from uwui's reader at its first stage
  ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)); M6d.5
  carries those that uwui reads. Its parts run beside track A in the order that ADR-0248 gives.

### M6d.5a — The API's ADR and its table

The first fifth of M6d.5
([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)). It follows the rules
of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Every item of the host's API decided and checked against the five platforms before
  its code.
- **Crates.** None: `docs/adr/`; a prototype on a branch, thrown away.
- **Delivers.**
  - The API's ADR: each item of [M6d.5's card](#m6d5--the-hosts-api) in its channel,
    events, questions or outputs, what M6d.5 builds and what waits for its reader.
  - Its table: for each item, how it maps or why it needs nothing, on Android, the web, UIKit,
    AppKit, the engine, and winit, split into Wayland, X11, Windows and macOS where it gives
    nothing; each cell with its source.
  - The three seams with track A.
  - A prototype without a window, over `Ui`: an input method's synchronous question, a paste as
    the web gives it, two targets; thrown away, its findings in the ADR.
- **Done when.** The owner accepts the ADR; its table has no empty cell; the prototype's cases pass
  on its branch; CI is green.
- **Measured.** The prototype's questions, on one machine.
- **Result.** Done on 2026-11-13, CI green
  ([ADR-0249](adr/0249-the-hosts-api-its-items-and-their-table.md), accepted by the owner):
  - Every item of the card in its channel, with the part that builds it or the reader it waits
    for; an event's answer in three states; questions answered from uwui's live state, the
    edits of the same step included; positions in the target's physical pixels, the owner's
    choice; text in UTF-8, converted to the unit that the host names.
  - The table: 45 rows on winit, Android, the web, UIKit, AppKit and the engine, winit split by
    desktop where it gives nothing, each API with its source; the facts left unconfirmed listed
    in the ADR's consequences.
  - The prototype, branch `m6d5a-prototype`: the three hard cases passed; a range's rectangle in
    about 0.1 ms over 4,000 bytes
    ([`measurements.md`](measurements.md#m6d5a-the-hosts-api-tried-on-a-prototype)); where uwui
    assumes one surface, listed for M6d.5c and M6d.5d.
  - `cargo clippy -p uwui` passes on uwui built alone, its colours' paths compiled only with the
    tests that read them.

### M6d.5b — The times

- **Goal.** uwui reads the host's times as ADR-0227 decides, and the engine gives what it can.
- **Crates.** `uwui`, `slime-app`.
- **Delivers.** `Instant` and `RootTime`, in whole nanoseconds; each window's frame given its time
  and its source, the engine's the frame's start; each root its clock, its time and its speed;
  each event's time and its source, the engine's stamped at reception; the next frame due and the
  next wake in place of `Ui::next_change`, a wake running uwui's timers without drawing; the
  waker that the host gives uwui; the host's clock counting a suspend, and the time spent
  suspended, its dependency put to the owner at the start; a pause menu as a root of its own, in
  the documentation of the engine's layer for games' interfaces
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)).
- **Done when.** uwui's motion and timers read the host's times alone; the editor's and the game's
  rest are unchanged; CI is green.
- **How to test.** uwui's tests of motion and timers on times that the test gives;
  `cargo test --workspace`.
- **Measured.** The editor's and the game's rest.
- **Result.** Done on 2026-11-13, CI green
  ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md), its three questions decided by the
  owner):
  - `uwui::time`: `Instant` and `RootTime` in whole nanoseconds, which cannot be mixed; each
    frame's time and source (`Ui::set_frame_shown`, `FrameShown`), each event's
    (`Ui::set_event_time`), never back; `Ui::advance` gone.
  - Each root's clock and speed (`Ui::set_root_clock`): what answers a person on the host's
    clock, the rest on its root's, which a paused game holds without drawing or laying out; a
    layer on the clock of the root that it opens over, the owner's choice; a first clock or a
    clock gone back keeping each transition's place.
  - `Ui::next_frame_due` in place of `Ui::next_change`; the host's waker (`Ui::set_waker`). The
    next wake and a wake that draws nothing wait for uwui's executor, the owner's choice; one
    frame's time serves every root until M6d.5c's targets.
  - `slime-app`'s host clock, `CLOCK_BOOTTIME` through rustix and the performance counter through
    windows-sys, the owner's choice, and the time suspended logged; each frame's start and each
    event's reception given to uwui; the loop's own waits still end late after a suspend
    ([`debt.md`](debt.md)).
  - A pause menu as a root of its own, in [`uwui-needs.md`](uwui-needs.md#slimeengines-own).
  - Rest unchanged: the editor's and the game's checks of rest pass, no thread waking in 10 s;
    the frame of a change of look allocates 200 kB more, as many times
    ([`measurements.md`](measurements.md#m6d5b-the-times)).

### M6d.5c — Input and output in uwui

- **Goal.** A host gives uwui its input and reads what uwui asks of it through the three channels.
- **Crates.** `uwui`, `slime-app` (`interface.rs`), `slime-editor`, `slime-devui`.
- **Delivers.** Events with their target, time, source and answer: the pointer, its moves gathered
  for each frame, the wheel, the keyboard, input methods' composition and commit, copy, cut and
  paste. The host's questions: the text around the caret, the selection and the composition, a
  range's rectangle, the character at a point, whether a point is uwui's. The outputs for each
  target: the frame due and the next wake, the cursor, the input method's state with the field's
  purpose and its surrounding text, writes to the clipboard and requests to read it. The
  clipboard through events in place of the `Clipboard` trait; the editor's paste a request and
  its answer.
- **Done when.** M6d.5a's three hard cases pass in uwui's tests; the engine's input reaches uwui
  through the events; the editor's tests of input and the clipboard pass; CI is green.
- **How to test.** `cargo test --workspace`.
- **Measured.** Input to present; a pointer's move, counted in uwui's benchmarks.
- **Cut in three** at its start, on 2026-11-13 ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)):
  the events and the outputs on one target; the clipboard and the host's questions; the targets.
  The moves between two frames, the wheel's phase, a field's purpose, the pointer's entering and
  whether the cursor shows wait for their readers, the owner's choice.

### M6d.5c1 — Events and outputs on one target

The first third of M6d.5c
([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A host gives uwui its input as events and reads what uwui asks of it as outputs.
- **Crates.** `uwui`, `slime-app` (`interface.rs`; small steps in `app.rs`, `game.rs`,
  `windowed.rs`), `slime-editor` and `slime-devui` (their tests), *Hunna Wood*'s overlay, the
  examples' tests, the benchmarks.
- **Delivers.**
  - `uwui::host`: `Ui::event`, each event with its target, its time and its source, answered at
    once; the pointer, the wheel, the modifiers, the keys, input methods' composition and commit;
    `Ui::set_event_time` and the seven methods of input gone.
  - `Ui::outputs` for each target, only what changed: the cursor, the input method on as a
    field's input starts, its caret's box; `Ui::cursor` and `Ui::text_input` gone.
  - `host::Person`, a person's input in tests, behind uwui's feature `test-input`.
  - `slime-app` giving the moves of a frame as one, and showing the outputs after each frame.
  - A move walking the tree once, for the hover and the rest.
- **Done when.** The engine's input reaches uwui through the events; uwui's, the editor's and the
  dev overlay's tests of input pass; CI is green.
- **Measured.** A pointer's move over the editor's hierarchy, timed and counted.
- **Result.** Done on 2026-11-13, CI green
  ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md), its four questions decided by the owner):
  - `uwui::host`: one entry, `Ui::event`, each event with its target, its time and its source,
    answered at once, `Taken` or `NotTaken`; an event for a target that no root draws on not
    taken; the seven methods of input and `Ui::set_event_time` gone.
  - `Ui::outputs`, only what changed: the cursor; the input method `On` as each field's input
    starts, a field focused again included, `Off` once; the caret's box. `Ui::cursor` and
    `Ui::text_input` gone; a presentation gives the same interface at every call once given,
    until M6d.5e ([`debt.md`](debt.md)).
  - `host::Person` behind uwui's feature `test-input`, which tests and benchmarks turn on.
  - The engine holds the pointer's last move until the interface's next event or the frame; a
    move walks the tree once, 1.6 µs against 3.2 µs over the hierarchy, without allocating
    ([`measurements.md`](measurements.md#m6d5c1-input-as-the-hosts-events)).
  - The moves between two frames, the wheel's phase, a field's purpose, the pointer's entering
    and whether the cursor shows wait for their readers, the owner's choice.
  - The window's input checked end to end in a headless sway on lavapipe; input methods wait for
    a [check by hand](PLAN.md#checks-by-hand-waiting-for-the-owner).

### M6d.5c2 — The clipboard and the host's questions

The second third of M6d.5c
([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Copy, cut and paste reach uwui as events; a host asks what an input method asks.
- **Crates.** `uwui`, `slime-app` (`interface.rs`), `slime-editor`.
- **Delivers.** Copy, cut and paste as events, the answer's third state and the text written;
  numbered reads of the clipboard, their answers as events; the `Clipboard` trait gone, the
  editor's paste an action; the deletion around the caret; the questions: the text around the
  caret in the host's unit, a range's rectangle, the character at a point, whether a point is
  uwui's.
- **Done when.** uwui's tests pass an input method's question right after its commit, a paste as
  the web gives it, a paste pending as the focus moves, a second paste, no answer, a huge text;
  the editor's tests of the clipboard pass; CI is green.
- **Measured.** A question on a field of 4,000 bytes, against M6d.5a's prototype.
- **Result.** Done on 2026-11-13, CI green
  ([ADR-0255](adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md), its three questions decided by the owner):
  - The clipboard is the host's: a field's copy and cut write `Outputs::clipboard_write`, its
    paste asks a numbered read, answered by `Input::ClipboardText`; reads bounded at 16, dropped
    when their field loses the focus; the program's `Ui::write_clipboard` and `Ui::read_clipboard`,
    its answer an action. The `Clipboard` trait gone.
  - The platform's `Copy`, `Cut` and `Paste`, `DeleteAround`, and `Answer::TakenLeftToPlatform`
    for a platform that fires its own clipboard events; a paste or a press during a composition
    ends it, kept as typed.
  - The questions: `Ui::text_around`, `Ui::range_box`, `Ui::character_at`, `Ui::covers`, in
    `TextUnit`; a character's box a sixth of the prototype's cost
    ([`measurements.md`](measurements.md#m6d5c2-the-clipboard-and-the-hosts-questions)).
  - `slime-app` shows the outputs after each frame, an image drawn or not, and after each event
    that the interface took; the editor's paste a read and its answer, a frame later.
  - A huge text pasted whole, its costs later; the surrounding text as an output and the kinds of
    a point wait for their readers, the owner's choices. The clipboard waits for a
    [check by hand](PLAN.md#checks-by-hand-waiting-for-the-owner).

### M6d.5c3 — The targets

The last third of M6d.5c
([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)).

- **Goal.** A host draws uwui's roots on several targets, each with its own input and outputs.
- **Delivers.** Each root on its target; each target's hit test, pointer, hover, capture, focus,
  modal root, layers, display list, frame and frame's time; a layer that follows the root it opens
  over to its target; each target's outputs.
- **Measured.** Input to present, the editor and the game, with the owner's go on the GPU.
- **Cut in two** at its start, on 2026-11-14 ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)): input
  and outputs per target, with an active target; then frames and times per target. A modal root
  blocks its own target, the program's clipboard goes to the active target, and the engine holds
  one move of the pointer, the owner's choices.

### M6d.5c3a — Input and outputs per target

The first half of M6d.5c3 ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A host draws uwui's roots on several targets, each with its own input and outputs.
- **Crates.** `uwui`, `slime-app`, `slime-editor`, `slime-devui`; two lines of `channel.rs`, by
  the owner's leave.
- **Delivers.** `RootSettings::target`, a layer on the target of the root it opens over, a root
  moved letting go of what it held; each target's pointer, hover, capture, focus, modal roots,
  modifiers, rest, layers and outputs, kept explicitly; the active target; `element_at`,
  `meaning_at` and `covers` by target; a field's clipboard on its target, the program's on the
  active one; `Ui::display_list(target)`.
- **Done when.** Two targets with a button at the same place, a hit test and a display list for
  each, a layer over another target's root, a modal root on one target alone, pass in uwui's
  tests; the editor's and the game's input unchanged, checked end to end in a headless sway; CI is
  green.
- **Measured.** A pointer's move over the editor's hierarchy.
- **Result.** Done on 2026-11-14, CI green ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md), its five questions decided by the
  owner; [ADR-0257](adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md), the rules that building it corrected):
  - Each root names its target, a layer standing on its root's; each target keeps its own input,
    held explicitly, and its own outputs, hit test and display list; a modal root blocks its own
    target alone, the owner's choice.
  - The active target, that of the last key or button, serves what names no element
    (`Ui::active_target`); a field's clipboard stays on its target, the program's goes to the
    active one, the owner's choice.
  - A target is known from its first root, `TargetId::MAIN` from the start; a root or a layer moved
    to another target lets go of what the old one held, and stands below the new one's modal root.
  - A pointer's move costs the same, 1.6 µs over the hierarchy, without allocating; a frame
    standing still allocates as before
    ([`measurements.md`](measurements.md#m6d5c3a-input-and-outputs-per-target)).
  - The engine keeps one window and one held move, the owner's choice; its input checked end to
    end in a headless sway on lavapipe. One frame draws every target until M6d.5c3b
    ([`debt.md`](debt.md)).

### M6d.5c3b — Frames and times per target

The second half of M6d.5c3 ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Each target draws its own frames, at its own time.
- **Crates.** `uwui`, `slime-app`, `slime-editor`, `slime-devui`; track A's interface tests'
  frames, after a `git fetch`, by the owner's leave (ADR-0259).
- **Delivers.** `Ui::frame` for one target, which lays out, draws and settles that target's roots
  alone; each target's frame's time, which its motions and its spinners read
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)), the host's latest time kept for deadlines;
  each target's next frame due and whether it needs a frame; the lists, scrolls, builders asked
  and motions that wait narrowed to their target; `Ui::display_list` gone.
- **Done when.** A frame of one target leaves another's changes, motions and spinners for its own
  frame; two targets at two frame times step their motions each by its own; the editor's and the
  game's rest and input unchanged; CI is green.
- **Measured.** Input to present, the editor and the game, with the owner's go on the GPU; the
  frame of a change of look, against M6d.5c3a's.
- **Result.** Done on 2026-11-14, CI green
  ([ADR-0258](adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md);
  input to present on the GPU, the owner's choice). M6d.5c is done whole:
  - `Ui::frame(target)` styles, steps, lays out, draws and gathers that target's roots alone;
    another target's changes, transitions and waiting bars wait for its own frame.
  - Each target has its frame's time (`Ui::set_frame_shown(target, …)`), kept from the first given,
    root or not, which its transitions, waiting bars and clockless roots read; deadlines read the
    latest time given.
  - Each target notes a change to draw, so that `Ui::needs_frame(target)` asks for its frame after
    a build, a scroll, a notification, a root moved or another target's frame; each element stores
    its target. A root or layer moved to another target ends its transitions.
  - The engine counts the interface's need of a frame only after a frame that drew an image, so
    that a covered window does not ask at every frame; its rest and input are unchanged, input to
    present on the GPU as before. The frame of a change of look costs about the same, under its
    noise ([`measurements.md`](measurements.md#m6d5c3b-frames-and-times-per-target)).
  - The closing review found three changes that asked for no frame, a notification, less motion and
    the covered window, each fixed under a test that failed first.

### M6d.5d — AccessKit's translation in uwui

The fourth part of M6d.5 ([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)).

- **Goal.** Any host of uwui gives screen readers its tree through one crate of uwui's.
- **Cut in two** at its start, on 2026-11-14 ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)): each reader of meaning its
  changes and each target its tree, in uwui's core; then the translation moved into
  `uwui-accesskit`, its name final, MIT OR Apache-2.0, `accesskit` re-exported there. No number on
  a screen reader's action, which no host can know; the agents' event of changes joins M6d.9a2.
  The owner's choices.

### M6d.5d1 — Each reader its changes, each target its tree

The first half of M6d.5d ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Each reader of meaning its own changes, each target its tree.
- **Crates.** `uwui`, `slime-app`.
- **Delivers.** Readers of meaning in `Ui`, each with its marks and target; each target's tree;
  the engine's reader while a screen reader reads; a request checked against its tree and target.
- **Done when.** Two readers, and two targets, follow their changes apart; random changes keep
  AccessKit's tree whole; `scripts/screen-reader-check.sh` passes; a still frame allocates as
  before; CI is green.
- **Measured.** Changes taken after a change of look, against today's.
- **Result.** Done on 2026-11-14, CI green ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)):
  - `Ui::add_meaning_reader(target)` gives a reader with its own marks, a bit on each element, and
    its own bound; `Ui::take_meaning_changes(reader, whole)` gives its target's elements, top and
    focus. A reader let go, or another interface's, reads nothing.
  - A modal root makes its own target's changes whole; a root moved to another target leaves one
    tree and joins the other. Random changes on two targets, read at two rates, keep each tree
    whole under the rules on which AccessKit panics.
  - The engine takes a reader while a screen reader reads its window, lets it go when none does,
    and acts on a request only on the window's tree and target; `scripts/screen-reader-check.sh`
    passes.
  - A change of look and its changes cost as before, under the noise of a machine not at rest
    ([`measurements.md`](measurements.md#m6d5d1-each-reader-its-changes-each-target-its-tree)).
  - The closing review found two documents wrong and a reader's handle lost when the interface was
    away, each fixed, the last under a test that failed first.

### M6d.5d2 — The translation in uwui-accesskit

The second half of M6d.5d ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Any host of uwui gives screen readers its tree through `uwui-accesskit`.
- **Crates.** `uwui-accesskit`, new; `slime-app`.
- **Delivers.** `slime-app`'s translation and its tests moved into the crate, over uwui's public
  meaning, its readers and its targets; `accesskit` re-exported there and dropped from
  `slime-app`, `accesskit_consumer` its tests'; the window's node and the adapter left to the host.
- **Done when.** The translation's tests pass in the crate; `scripts/screen-reader-check.sh`
  passes; `slime-app` holds no translation; the shipping game holds no `uwui-accesskit`; the
  crate depends on no engine crate; CI is green.
- **Measured.** The crate's compiling time; CI's jobs that gain its tests.
- **Result.** Done on 2026-11-14, CI green ([ADR-0262](adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md)):
  - `ScreenReaderTree::new(target)` gives one window's tree; its methods follow an AccessKit
    adapter's three events, and `update` calls the host's closure for the window's node only when
    the update holds it. The crate re-exports `accesskit`; screen readers read the toolkit as
    `uwui`.
  - `slime-app` keeps the window's side alone, its node, title and size, and depends on the crate
    in place of `accesskit`; `scripts/screen-reader-check.sh` passes.
  - The crate names no engine crate, its tests none but `slime-color`, the owner's choice, which
    amends ADR-0261; neither the game by default nor for shipping holds it. `scripts/check.sh`
    checks both, and that every crate under MIT OR Apache-2.0 holds its licences' texts.
  - The crate compiles in about 0.3 s, its tests in about 1 s; `windows (tests)` and `check
    (headless)` run them, within their limits
    ([`measurements.md`](measurements.md#m6d5d2-the-translation-in-uwui-accesskit)).
  - The closing review found the crate's licence files missing, a log filter and the ADR's context
    wrong, and the window's size lost when no update gave it, the last fixed under a test that
    failed first, with the window's node made at every update without an interface.

### M6d.5e — slime-app a host through the API alone

The last part of M6d.5 ([ADR-0248](adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)).

- **Goal.** `slime-app` reaches uwui through the host's API alone, the engine's sessions unchanged.
- **Cut in two** at its start, on 2026-11-14 ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)): the lifecycle first, then each target's size
  and scale, whose change of `RootSettings` edits track A's files and runs when track A is between
  milestones. A lost surface made again within a budget of time; a covered window at rest, uwui
  told nothing; `Ui::set_preferences` the host's door for the preferences. Suspend, resume and low
  memory, which winit gives nowhere the engine runs, and a target removed wait for their readers.
  The owner's choices.

### M6d.5e1 — The lifecycle

The first half of M6d.5e ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The window's lifecycle reaches uwui, or rests the engine, where winit gives it.
- **Crates.** `uwui`, `slime-platform`, `slime-gfx`, `slime-app`; *Hunna Wood*.
- **Delivers.** `Input::Focus`, the focus's loss reported before the platform's releases; a lost
  surface made again rather than ending the run, within a budget of time; a covered window at
  rest; `Ui::set_preferences` documented as the host's door; ADR-0249's column of the engine
  corrected.
- **Done when.** Alt let go after the focus left opens no bar of menus; a surface lost on purpose is
  made again and the run goes on; the editor's and the game's sessions, rest and input to present
  are unchanged; CI is green.
- **Measured.** Rest; input to present.
- **Result.** Done on 2026-11-14, CI green ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)):
  - `uwui::host::Input::Focus` makes its target active when given; taken, it ends Alt pressed
    alone and a drag in progress. `slime-platform` reports the loss before the keys and buttons
    that it releases; winit reports the modifiers released before it on every platform. Leaving
    the editor with Alt and Tab no longer gives its bar of menus the focus.
  - A surface that `slime-gfx` gives up no longer ends the run: the window holds its frames, and
    the run makes it again after a second, or at once at an event that may change it, until an
    attempt fails; the fourth given up within five minutes stops it, by the device's budget.
    `Surface::lose`, `Context::lose_surface` and a button of *Hunna Wood*'s overlay give it up on
    purpose; three scenarios of the lifecycle test check the path.
  - A window covered whole holds its frames on X11 without a compositing manager and on macOS;
    uwui is told nothing. Suspend, resume and low memory, which winit gives nowhere the engine
    runs, wait for their readers.
  - Input to present unchanged on the RX 6900 XT
    ([`measurements.md`](measurements.md#m6d5e1-the-lifecycle)); rest checked by CI's tests.
  - The closing review found the frame that ends a hold taking the whole hold, eight fixed steps
    at once, fixed under a test that failed first; events that could spend the surface's budget
    in a burst; and documents that described the old holds.

### M6d.5e2 — Each target's size and scale from its host

The second half of M6d.5e ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Each root takes its size and scale from its target, which its host gives; the
  presentations no longer read the window for their interface.
- **Crates.** `uwui`, `slime-app`; `slime-editor`, `slime-devui`, *Hunna Wood*, the examples and
  the benchmarks; track A's `uwui/src/agents.rs` and `slime-app/src/channel.rs`, with the owner's go.
- **Delivers.** A target's size and scale given by its host; `RootSettings` without a size nor a
  scale; a layer's place kept apart; the rule for roots stacked on one target; a size of zero and
  one larger than the image defined; the editor, the dev overlay, *Hunna Wood*, the examples and
  the benchmarks sized by their target; designed at its start, its shape put to the owner. Its ADR
  corrects two cells of the engine's column that ADR-0264 left: the scale, which the run reads,
  and a covered window on X11 under a compositing manager, which holds nothing.
- **Done when.** No presentation reads the window's size or scale for its interface; the editor's
  and the game's sessions are unchanged; a still frame allocates as before; CI is green; M6d.5 is
  whole.
- **How to test.** `cargo test --workspace`; `scripts/check.sh`.
- **Measured.** The editor's start; a still frame's counters.
- **Result.** Done on 2026-11-14, CI green ([ADR-0268](adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md)):
  - `uwui::host::TargetSize`, a target's image's pixels and its scale, which refuses a side of
    zero and a scale that is not a number above zero, given by `Ui::set_target_size`; every root
    on the target fills it, a layer lies within it, keeping its place on its own record. The size
    given is laid out at the target's next frame; until then what reads the boxes reads the scale
    they were laid out at (`Ui::laid_out_size`). `RootSettings` holds a root's direction, whether
    it is modal and its target alone (`RootSettings::on`).
  - A root over another takes the pointer where it acts, a press, the wheel or a drop, and lets it
    through to the roots below elsewhere, the owner's choices. A size of zero gives nothing, its
    target keeping its layout; the engine gives its images' size, smaller than the window past the
    device's largest side (`Surface::size`).
  - `slime-app` gives the window's at each frame; the editor, the dev overlay, *Hunna Wood*, the
    examples and the benchmarks read their target's or give it as hosts; `Overlay::set_window` is
    gone. Track A's two files changed only as the API asked, with the owner's go.
  - The starts as before, a still frame allocating less
    ([`measurements.md`](measurements.md#m6d5e2-each-targets-size-and-scale-from-its-host)).
  - The design's challenge found a button that draws nothing losing its press under the first rule,
    and the scale read as given; the closing review found a layer moved to another scale left at
    the old one, the editor and a palette reading the wrong one of the two sizes, and the wheel and
    drops left to the root below; each fixed under a test that failed first. A layer scrolled from
    right to left shifted out of itself, fixed first.

### M6d.6 — A series of headless compositors

- **Goal.** The editor and the game are checked on headless Weston, sway, KWin, Mutter and X11
  through Xvfb, and what differs is written down.
- **Crates.** `slime-mcp`; `scripts/`, `flake.nix`, `.github/workflows/`.
- **Delivers.** As [ADR-0195](adr/0195-a-series-of-headless-compositors.md) decides: a development
  shell and a job of CI of their own, run when the platform layer or the desktop host changes,
  every week and on demand; input for each family, the dependency of libei's client put to the
  owner; rest, an agent's session, decorations, the scale, frames and presentation times, how
  much frames' starts vary at 240 Hz ([ADR-0227](adr/0227-the-time-that-motion-reads.md)), the
  clipboard and the cursor's shapes checked on each; each compositor's protocols listed by
  `wayland-info`; a table of what differs.
- **Done when.** Each compositor runs the checks, or its report says why not; the job is within 20
  minutes; CI is green.
- **How to test.** The new job, run on demand.
- **Measured.** The job's time; what each compositor adds to the store.
- **Result.** Done on 2026-11-11, CI green
  ([ADR-0240](adr/0240-the-series-input-its-table-and-its-jobs.md)):
  - `nix develop .#compositors` adds KWin, Mutter, Xvfb, `xdotool`, `wayland-info` and libei to
    the default shell; `scripts/compositors.sh` runs the series in one compositor, and the
    `compositors` workflow runs it in each, in jobs side by side, on its paths, every Wednesday and
    on demand.
  - Input for each family through one program held for the whole run,
    `scripts/compositor-input.py`: wlroots' protocols spoken on sway's socket, libei's C library
    for KWin and Mutter, the owner's choice, `xdotool` for X11.
  - Each compositor's protocols listed; the `window` example's frames timed at 240 a second; the
    editor's decorations, cursor, scale and clipboard read from its log, a key and a round trip
    through the clipboard typed through the compositor; the agents' sessions of the editor and of
    the game, their rest, and the game minimized.
  - What differs is the table of [`compositors.md`](compositors.md), which the script compares
    each run with: Weston and Mutter draw no decorations and give no clipboard; Weston gives
    integer scales alone; KWin's virtual output refreshes at 60 Hz; sway and Xvfb minimize
    nothing; Mutter configures a minimized window again later. No program of the engine asks
    for presentation times yet.
  - Each job within 20 minutes, the longest 15 min 8 s; the shell adds 712 MB to the store
    ([`measurements.md`](measurements.md#m6d6-the-series-of-headless-compositors)).

### M6d.7 — The desktop host: its window and its frames

- **Goal.** An application runs on uwui alone: its window, frames at the display's rate, none at
  rest, on every compositor of the series.
- **Crates.** uwui's desktop host, a new crate; `uwui`; an example.
- **Delivers.** The window's identity, its minimum size, fullscreen, brought to the front, its
  closing intercepted; decorations of the system where the compositor draws them, drawn by uwui
  elsewhere. The ADR of the frames' rate, which amends [ADR-0021](adr/0021-frame-pacing.md) and
  which M6c.Q2f waits for: on the compositor's signal on Wayland, by the refresh rate of the
  display that holds the window on Windows and X11, a display that reports none included; the
  time that the engine's windowed loop gives its interface. The platforms' times of frames read
  with code of the host's own, since winit gives none; input's events stamped at reception,
  measured, and a pull request proposed to winit for their times, after a search for an existing
  one; the notice that the system resumed, on each platform; whether the host reaches the
  presentation's times under wgpu: on Wayland, its own presentation feedback and commit timer on a
  surface whose commits Vulkan's driver makes, on Windows DXGI's statistics, the presentation
  manager and DWM's timing with several displays
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)). A waker from any thread; an example; a check that a program on uwui and its host compiles neither the
  renderer, the world nor the editor, and its other side, that the engine's programs compile none
  of uwui's hosts
  ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)); a job of CI that builds and tests uwui and its host on macOS
  ([ADR-0173](adr/0173-the-platforms-of-applications.md)). A *blank window*, a program on winit and
  wgpu that only clears its window and presents it, among the programs measured
  ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)). The host's crash reports,
  written on the machine and never sent
  ([ADR-0215](adr/0215-the-engine-measured-against-the-market.md)).
- **Done when.** The example rests on every compositor of the series; its input to present is
  within 4.17 ms in a headless sway at 240 Hz; the check fails on a program made to pull
  `slime-render`, and its other side on an engine's program made to pull uwui's host; a program
  on the host made to crash leaves its report on the machine; CI is green, macOS included.
- **How to test.** `cargo test -p uwui`; the series' job; `scripts/input-to-present.sh`.
- **Measured.** The host's own cost, what the example adds above the blank window, in the same run:
  start, memory, the binary's size, rest, input to present. The applications' budgets get first
  figures, not judged on the example.
- **By hand.** The owner's desktop; the Windows virtual machine; macOS 26
  ([ADR-0196](adr/0196-checks-by-hand-on-macos.md)).

- **Cut in six** by a design session, on 2026-11-15 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)): uwui's desktop host on a windowing
  layer of its own, Wayland, X11, Win32 and AppKit spoken directly, the owner's choice; the
  application's side, `run(look, window, app)`; code of the engine's taken under uwui's licence,
  each copy named; crash reports as a text and a session's marker. The frames' rate
  ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)): on each platform's signal, drawn just in time, none at rest; the engine at M6c.Q2f.
  Each part runs the example on one platform more; the "Done when" above is met at M6d.7d.

### M6d.7a1 — The host's core and its Wayland window

The first part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md), [ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui alone opens its window on Wayland and rests there.
- **Crates.** `uwui-desktop`, new; `uwui`; `scripts/`.
- **Delivers.** The host's core: pacing, rest, its clock given, wakes, termination,
  `run(look, window, app)`, `App`. Wayland on `wayland-client`, its loop on `rustix`: the window's
  requests, the compositor's decorations, frames on its callback, the pointer and its times. Its
  own device. An example. ADR-0226's check both ways; `uwui` pulling no windowing library nor wgpu.
- **Done when.** The example rests in Weston, sway, KWin and Mutter in the series' job; each check
  fails on a program made to pull what it forbids; the engine unchanged; CI is green.
- **Measured.** CI's jobs that build the host, each within 20 minutes.
- **Result.** Done on 2026-11-15, CI green:
  - `uwui-desktop`, MIT OR Apache-2.0: `run(look, window, app)`, `App` (`start` that may fail,
    `step`, `close_requested`, `stop`, run after a failure of the host too, the owner's choice),
    `Look`, `WindowSettings`, `Window`, the exit statuses. Its core, tested without a window, on
    Windows too: the pacing of ADR-0271 on the frame callback with ADR-0187's holds, the time on
    the grid, the events' times anchored, coalesced wakes, SIGTERM, SIGINT and SIGHUP asked of the
    application. uwui gained `FrameSource::OnGrid` and `EventSource::Anchored`.
  - Wayland's layer on `wayland-client` and `rustix`'s poll, eventfd and timerfd: an xdg-shell
    window, its title, app id, minimum size and fullscreen, its closing asked, the compositor's bar
    through xdg-decoration, frames on the callback asked just before the driver's commit, the
    pointer with its times; its own device, `MemoryHints::MemoryUsage`. The clock and the holds
    adapted from the engine's, under uwui's licence. On Windows, `run` says that it has no layer.
  - The example, `application`, rests in Weston, sway, KWin and Mutter, the pointer's hover on its
    button drawing frames where the series gives input; the bar is the compositor's in sway and
    KWin, none in Weston and Mutter ([`compositors.md`](compositors.md)). The three checks of
    `scripts/check.sh lint` fail each on a copy made to pull what it forbids. The engine's
    sessions, rest and counters unchanged.
  - Every job of CI within its 20 minutes
    ([`measurements.md`](measurements.md#m6d7a1-the-hosts-core-and-its-wayland-window)).
  - The closing review found a suboptimal image freezing the window, a configure acknowledged
    while a frame waited never drawn, the rest test's pointer step unable to fail, `App::stop`
    skipped on a failure, and sixteen smaller defects; each fixed, under a test that failed first
    where lavapipe can show it. Debt left: a lost device or surface ends the run, and the
    display's period measured rather than read ([`debt.md`](debt.md)).

### M6d.7a2 — Wayland whole, and the host measured

The second part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host on Wayland as the bar asks, and its own cost measured.
- **Crates.** `uwui-desktop`; `scripts/`.
- **Delivers.** The keyboard through libxkbcommon, the cursor's shapes, the fractional scale,
  activation; the presentations' times read, given as predicted; frames drawn just in time; a
  blank window on winit and wgpu; a tool that runs both in turn in one compositor and measures the
  start, memory, the binary, rest and input to present; the crash report and the session's marker;
  a lost device and a lost surface made again within
  [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)'s
  budget, the owner's choice of 2026-11-15.
- **Done when.** Input to present within 4.17 ms at the 99th percentile in a headless sway at
  240 Hz, inputs in motion and at rest, on the GPU with the owner's go; a program made to crash
  leaves its report; a device and a surface lost on purpose drawn again; CI is green.
- **Measured.** The host's own cost above the blank window, in one run; the applications' budgets'
  first figures, in uwui's repository.

- **Cut in three** on 2026-11-15, the owner's choice ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)): Wayland's input and window; the
  host made robust; frames and the host measured, last, on the host as the first two leave it. The
  "Done when" above is met at M6d.7a2c.
- **Done** on 2026-11-18 with M6d.7a2c2, CI green. In motion, its "Done when" reads as the budget that
  [ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md) set on 2026-11-18, the owner's choice: the input reaches the next image, within a
  refresh plus the frame's work; no pacing in step with the display meets 4.17 ms there.

### M6d.7a2a — Wayland's input and window

The first part of M6d.7a2 ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host takes the keyboard, and shows its cursor and
  scale, on Wayland.
- **Crates.** `uwui-desktop`; `scripts/compositor-input.py`.
- **Delivers.** The keyboard through libxkbcommon, its compose and its repeat; the cursor's shapes;
  the fractional scale; activation, the start's token and the window's requests; a click in the
  series' input; a text typed into the example's field.
- **Done when.** In sway, KWin and Mutter, the `rest` test clicks the example's field, types into
  it and finds the text in the row that *Add* makes; the window drawn at the output's scale; CI is
  green.
- **Measured.** CI's jobs that build the host, each within 20 minutes.
- **Result.** Done on 2026-11-17, CI green:
  - The keyboard through libxkbcommon (`xkbcommon-dl`): the compositor's keymap, the compose
    tables of the person's locale, each key as `slime-input`'s `KeyEvent` says, compared with the
    engine's winit layer; the repeat, which Wayland leaves to the host, from a deadline of its
    loop; the focus and the modifiers. The cursor's shapes through `wp_cursor_shape_v1`. The scale:
    fractional through a viewport, else the surface's integer one, else its outputs', as Weston 16
    gives it. Activation: the start's token, `Window::bring_to_front` and `request_attention`.
  - The series' input clicks; the example's field takes `sa` in sway, KWin and Mutter, its cursor
    the I-beam; it draws at 1.5, at 2 in Weston; the series runs when the host changes.
  - Every job of CI within its 20 minutes
    ([`measurements.md`](measurements.md#m6d7a2a-waylands-input-and-window-in-uwuis-desktop-host)).
  - The closing review found a scale test and a cursor observation that could not fail, a composed
    text cut past 63 bytes, a repeat rate that spun the loop, and smaller defects; each fixed,
    under a test that failed first.
  - The rest test that failed now and then in CI, found on `main` meanwhile: its failure, which
    now tells its threads and the compositor's messages, showed frame callbacks answered late by
    Weston; the test now watches once every callback is answered. The host was at rest.

### M6d.7a2b — The host made robust

The second part of M6d.7a2 ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host survives what it ended on, and tells what it could not survive.
- **Crates.** `uwui-desktop`; `uwui` (the pointer's identity).
- **Delivers.** A lost device and a lost surface made again within
  [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)'s
  budget, each lost on purpose by a door of the tests; the crash report and the session's marker
  ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md));
  a panic in the program's code ending the run without `stop`
  ([ADR-0298](adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md)). Placed
  here since its card was written: the seam inside the host, a platform layer that knows neither
  uwui's interface nor the GPU's device, kept so by a check of `cargo tree`
  ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md));
  each pointer's identity and device in the host's events, filled by Wayland's layer and the
  engine's bridge ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)).
  Its start weighs whether this part is cut again.
- **Done when.** A device and a surface lost on purpose drawn again in the series; a program made
  to crash, run headless with its own `XDG_STATE_HOME`, leaves its report, and the next start finds
  its marker; a program made to panic ends in error, `stop` not called; the layer's check fails on
  a copy made to pull `uwui` or wgpu; CI is green.

- **Cut in three** on 2026-11-17, the owner's choice ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)): the seam and the pointers
  first, so that the code that makes the host robust is written once in its place; then a lost
  device and surface; then crashes and panics. The platform layer runs the loop and calls the host;
  Wayland's layer translates the mouse and touch. The "Done when" above is met at M6d.7a2b3.

### M6d.7a2b1 — The seam and the pointers

The first part of M6d.7a2b ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host stands on a platform layer that X11, Win32 and AppKit can follow, and names
  each pointer.
- **Crates.** `uwui-desktop`; a crate of the platform layer; a crate of `uwui::time`; `uwui`;
  `slime-app`'s bridge.
- **Delivers.** The platform layer in a crate of its own, which runs the loop and calls the host,
  gives events and takes requests, and knows neither uwui's interface nor wgpu
  ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md));
  `uwui::time` in a crate below both, given again by `uwui` at the same path; a check of
  `cargo tree` that keeps `uwui`, `uwui-render` and wgpu out of the layer. Each pointer event of
  the host's API with its pointer and device, the mouse pointer 0; the tree following the primary
  pointer; Wayland's layer filling the mouse and `wl_touch`'s fingers, the engine's bridge the
  mouse ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)).
- **Done when.** The layer's check fails on a copy made to pull `uwui` or wgpu; the example rests,
  takes its click and its text in the series as before; a second finger is not followed, in a test;
  the engine's sessions unchanged; CI is green.
- **Result.** Done on 2026-11-18, CI green:
  - `uwui-windowing`, MIT OR Apache-2.0, the host's platform layer: it runs the platform's loop and
    calls the host back, `opened` with the window's raw handles, `turn` with what `Happened`,
    `closing` before the window goes; it holds the handler before its window, so that the device's
    surface goes first. Wayland's layer moved into it whole; `uwui-desktop` keeps the pacing, the
    application's run and the device, and compiles on every platform. `uwui-time` holds
    `uwui::time`, given again by `uwui` at the same path.
  - `scripts/check.sh lint` keeps `uwui`, `uwui-render`, wgpu and its GPU's libraries and the
    engine's crates but `slime-input` out of the layer, every crate out of `uwui-time`, the
    platforms' libraries out of the host's own dependencies, and every crate but the host off the
    layer; each rule fails on a copy made to break it.
  - `slime_input::Pointer` in each pointer event of uwui's host API, the mouse pointer 0; the tree
    follows one pointer at a time, the first finger or stylus down, else the mouse, and a contact
    that leaves pressed lets go of its press without an action. Wayland's layer gives the mouse and
    each finger of `wl_touch`; the engine's bridge, the mouse.
  - The example rests, takes its click and its text, and draws at its scale in the series as
    before; touch is checked by unit tests alone.
  - The closing review found the mouse and a finger sharing one pointer's state, a cancelled touch
    keeping its press, one held move for every pointer, and the series not running when the layer
    changes, with seven smaller defects; each fixed, under a test that failed first or a mutation.
    Debt left: the drop order behind the host's `unsafe` checked by review alone
    ([`debt.md`](debt.md)).

### M6d.7a2b2 — A lost device and a lost surface

The second part of M6d.7a2b ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host draws again after its device or its surface is lost.
- **Crates.** `uwui-desktop`.
- **Delivers.** A lost device and a lost surface made again within
  [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)'s
  budget, each lost on purpose by a door of the tests; an image drawn in part not presented, its
  frame asked again after a delay; who makes a program's images again after a lost device, said
  ([`debt.md`](debt.md)).
- **Done when.** A device and a surface lost on purpose drawn again in the series; CI is green.
- **Result.** Done on 2026-11-18, CI green
  ([ADR-0305](adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md)):
  - The host's core gained `recovery`, the engine's budgets adapted under uwui's licence: a lost
    device replaced at once, between frames, through the same wgpu instance, every object of the
    old one gone first, never by an adapter on the processor after one that was not; a surface
    lost, or its configuration refused inside error scopes, made again at once, given up at its
    fourth loss in a row, then made again a second later
    or at once when the window changes, after a wait that doubles once an attempt failed; the
    fourth of either within five minutes ends the run with `EXIT_HOST_FAILED`, the application
    stopped. The window holds its frames while its surface is given up. The last image taken is
    released before the surface is configured again, made again or dropped, as in the engine.
  - The doors of the tests, `Window::lose_device`, in the next frame's draw while it holds its
    image, and `Window::lose_surface`; the example takes them on its standard input with
    `--commands`. The `rest` test's second test loses the device, then the surface, finds a new
    swap chain's image after each and the example at rest, then ends it at its fourth device lost;
    it fails with the replacement, the remaking or the release of the last image taken out. That
    the surface is a new `wgpu::Surface`, not the old one configured again, is checked by review
    alone: the protocol's log shows a new swap chain either way.
    The series runs it: the row *uwui's host's losses* ([`compositors.md`](compositors.md)).
  - An image drawn in part is not presented: the window keeps the image before, the surface is
    configured again, and the frame is drawn again after a wait that doubles from 100 ms to 1.6 s.
    Checked by the pacing's unit test, and once by hand, six draws made to fail drawn again after
    the six waits; no test makes `uwui-render`'s draw fail. A configuration refused, made by hand,
    ends the run at the fourth surface given up, without a panic.
  - Who makes a program's images again: the host, from their source, the owner's choice; built
    when the host takes images ([`debt.md`](debt.md)).
  - The closing review found a device lost while a frame held its image panicking in its
    replacement, a configuration refused panicking at the next image, the window frozen after
    four images not presented, and seven smaller defects; each fixed, the first under the test,
    which now fails without it.
  - In a headless Weston on lavapipe, a lost device drawn again within 51 ms of the command, a
    surface within 1.014 s; every job of CI within its 20 minutes
    ([`measurements.md`](measurements.md#m6d7a2b2-a-lost-device-and-a-lost-surface-in-uwuis-desktop-host)).

### M6d.7a2b3 — Crashes and panics

The third part of M6d.7a2b ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host tells what it could not survive, and never hands back a state that panicked.
- **Crates.** `uwui-desktop`.
- **Delivers.** The crash report and the session's marker
  ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md));
  ADR-0298's rule of panics; a termination asked twice ending the host ([`debt.md`](debt.md)).
- **Done when.** A program made to crash, run headless with its own `XDG_STATE_HOME`, leaves its
  report, and the next start finds its marker; a program made to panic ends in error, `stop` not
  called; CI is green.
- **Result.** Done on 2026-11-18, CI green
  ([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)),
  which closes M6d.7a2b's "Done when":
  - The host's core gained `crash`, each application's crash directory under the user's state
    directory: a session's marker that each run holds by a file's lock and removes at its end,
    which the next start finds, tells and counts when no live run holds it; a crash report
    written once the host caught a panic that ends the run, from what its panic hook kept, the
    hook writing nothing; the hours of use, the runs and the crashes counted in `hours`, the
    owner's choice; no lines of the log, which the host does not keep, the owner's choice
    ([`debt.md`](debt.md)). What fails there is told, and the run goes on.
  - ADR-0298's rule: a panic in any call of the layer to the host, and in `App::stop`, ends the run
    with `EXIT_PANICKED`, 101, the application called no more and never dropped, held in a guard
    that a panic's unwinding forgets; the device and the window still let go of.
  - A second termination signal, half a second or more after the first, ends the process with
    `EXIT_TERMINATED`, 130, as the engine does.
  - The example takes `panic` and `keep` on its input and `--panic-in start|stop`; three `rest`
    tests check a panic's report and marker, the next start finding it, a killed run's marker
    found, the tally, panics in the start and the stop, and a second termination, each run with its
    own `XDG_STATE_HOME`. A panic in `closing`, or as the interface is made, has no door: checked
    by review alone.
  - The closing review found the panic hook able to panic and abort, a panic in `closing`
    followed by `stop`, a report written for a panic that the application caught, the marker not
    writable on Windows through a second handle, thirteen smaller defects and ten details; each
    fixed but one detail, the frames of the hook at the backtrace's head; the report's writing
    moved out of the hook, the start's and stop's panics put under a test. A second termination
    signal after an application kept its window still ends it at once, rather than asking it
    again: the owner kept ADR-0306's rule on 2026-11-18, so that insisting always ends a run.
  - A start costs 0.07 ms, a clean end 0.56 ms; the seven `rest` tests take 32 s in Weston; every
    job of CI within its 20 minutes, a panic's report and marker checked on Windows by the unit
    tests
    ([`measurements.md`](measurements.md#m6d7a2b3-crashes-and-panics-in-uwuis-desktop-host)).

### M6d.7a2c — Frames and the host measured

The third part of M6d.7a2 ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Input in motion reaches the next image, and the host's own cost is known.
- **Crates.** `uwui-desktop`; `scripts/`.
- **Delivers.** The presentations' times read through `wp_presentation` and given as predicted,
  the display's period read; frames drawn just in time
  ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)); a
  blank window on the host's platform layer alone, and one on winit
  ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md));
  a tool that runs them and the example in turn in one compositor and measures the start, memory,
  the binary, rest and input to present.
- **Done when.** M6d.7a2's "Done when" above.
- **Measured.** The host's own cost above the blank window, in one run; the applications' budgets'
  first figures, in uwui's repository.

- **Cut in two** on 2026-11-18, the owner's choice ([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)): the host measured first,
  then its frames put in step with the display and measured again. The blank window on winit in a
  package of its own, `uwui-blank-winit`, until wgpu left uwui
  ([ADR-0406](adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)). M6d.7a2's "Done when" is met at M6d.7a2c2.

### M6d.7a2c1 — The host measured

The first part of M6d.7a2c ([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host's own cost known before its frames change.
- **Crates.** `uwui-desktop`; `uwui-blank-winit`, new; `scripts/`.
- **Delivers.** The host's trace where `UWUI_TRACE` names a file: each frame, and each input to the
  present of the image after it. A blank window on the platform layer alone, `uwui-desktop`'s
  example `blank`; one on winit, `uwui-blank-winit`; each presents again at each input and writes
  the same trace. `scripts/host-cost.py`, which runs the three programs in turn in one headless
  sway at 240 Hz and measures the start, memory, the binary, rest and input to present, inputs
  apart and in a row.
- **Done when.** The tool prints the three programs' figures and the host's own cost; the rest
  tests read the example's trace and run the blank window; the first figures are recorded on
  lavapipe, and on the GPU with the owner's go; CI is green.
- **Measured.** The three programs' figures, the starting point of M6d.7a2c2.
- **Result.** Done on 2026-11-18, CI green
  ([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)):
  - The host's trace, `UWUI_TRACE`: each frame with the notches of the wheel it took, and each
    input to present from the input's own time; an input answered with no image, one before the
    first image and one across a device or a surface made again not counted. The blank window on
    the layer writes it with the host's own file; the one on winit with a writer of its own.
  - `scripts/host-cost.py` measures input to present from outside, from each notch of the wheel
    that it sends through wlroots' virtual pointer to the image that took it, the same way for the
    three programs; and it marks a program that other work disturbed.
  - Two `rest` tests read the trace: the example's frames and, where the series gives input, its
    hover's input to present; the blank window's first image and its end on SIGTERM. The eight
    take 33 s in Weston.
  - The host on the GPU adds 3.3 ms to a start, 7.4 MB of proportional memory, 2.6 MB of video
    memory, 9.3 MB of stripped binary and no wake-up at rest; its example's input to present stays
    under 1 ms at the 99th percentile, apart and in a row, 0.40 ms and 0.18 ms above the blank
    window. The two blank windows match each other within the noise
    ([`measurements.md`](measurements.md#m6d7a2c1-uwuis-desktop-host-measured)).
  - The closing review found the host's input dated when its turn took it, which hid an input's
    wait behind a long frame, about 10 ms on lavapipe; a pointer's held move dropped from the
    trace; a percentile one rank low; a load said to be checked and not checked; and smaller
    defects; each fixed before any figure was recorded.

### M6d.7a2c2 — Frames in step with the display

The second part of M6d.7a2c ([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Input in motion reaches the next image.
- **Crates.** `uwui-desktop`, `uwui-windowing`; `scripts/`.
- **Delivers.** The presentations' times read through `wp_presentation` and given as predicted,
  the display's period read; frames drawn just in time
  ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)); the
  host measured again with M6d.7a2c1's tool.
- **Done when.** M6d.7a2's "Done when" above.
- **Measured.** The host's own cost before and after, in one run each; the applications' budgets'
  first figures, in uwui's repository.
- **Result.** Done on 2026-11-18, CI green ([ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)):
  - Wayland's layer asks `wp_presentation`'s feedback with each image and tells the host when it
    showed, on the host's clock, with the display's period where the compositor tells it, which a
    headless sway does not: there the host still measures it. It gives the interface the time
    predicted from the presentations
    (`FrameSource::Predicted`), and traces when each image showed and the frames that missed the
    refresh predicted for them.
  - Frames are drawn just in time where the compositor tells presentations: a frame starts at the
    signal plus the period, less the longest of the latest frames' work and a margin that a late
    image widens, or at once when that time has passed, as after a rest longer than a period. The
    time predicted reads the frames' usual work, and the usual lag of frames in step and of frames
    after a rest apart, as a compositor that composes at once when idle shows them sooner.
  - `scripts/host-cost.py` measures input to shown beside input to present, and inputs in motion,
    400 notches a second: at 180 a second, the host on the GPU rested between inputs, and its
    figures in a row were inputs at rest.
  - On the GPU, in motion, the example shows each input about 2.9 ms sooner than before, and its
    input to present stays within its budgets at rest and in motion
    ([`measurements.md`](measurements.md#m6d7a2c2-frames-drawn-just-in-time), its figures).
  - The closing review, in five rounds, found the margin widened by images that no margin could
    help, a hidden window's, a frame after a rest, a compositor that shows its images later, a
    frame whose work outlasts a period; the lag poisoned by one image composed from idle; one long
    frame moving the times given; and two tests that passed with their feature removed. Each fixed
    with a test that fails without it, before the figures were taken.
  - Before building, three facts put to the owner: the gain shows only at the screen; no pacing in
    step with the display meets 4.17 ms at the 99th percentile in motion; and the tool measured no
    input in motion. ADR-0309 records the owner's answers.

### M6d.7b — X11

The third part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host on X11, at rest under Xvfb.
- **Delivers.** `x11rb`'s window, XKB, XInput2, Present's notices, RandR's rate; Linux's notice of a
  resume, the kernel's own, the owner's choice
  ([ADR-0315](adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md));
  their dependencies put to the owner.
- **Done when.** The example rests under Xvfb in the series' job; a resume reaches uwui on Linux;
  CI is green.

- **Cut in three** on 2026-11-19, the owner's choice ([ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)): X11's window, frames and
  pointer, on `x11rb`; X11's keyboard, cursor, scale and touch; a resume's notice on Linux. The
  "Done when" above is met at M6d.7b3.

### M6d.7b1 — X11's window, frames and pointer

The first part of M6d.7b ([ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host opens its window on X11 and rests there.
- **Crates.** `uwui-windowing`; `uwui-desktop`'s tests; `scripts/compositors.sh`.
- **Delivers.** The layer on `x11rb`, chosen where no Wayland compositor answers and `DISPLAY`
  names a server. The window and its requests: its title, its class, its minimum size, fullscreen,
  activation and the start's `DESKTOP_STARTUP_ID`, its closing asked through `WM_DELETE_WINDOW`.
  Frames on Present's notices of the window's CRTC; the images' times where the driver presents
  through Present; the display's period from RandR; a timer at RandR's rate, 60 a second where it
  reports none, where Present is missing. The pointer through XInput2, its moves, buttons and
  wheel, with their times. The run's order of release checked on a fake platform
  ([`debt.md`](debt.md)).
- **Done when.** The example rests under Xvfb in the series' job, woken by the pointer, ended by a
  signal, its device and surface lost and drawn again; the series' column of X11 tells uwui's
  host; CI is green.
- **Measured.** CI's jobs that build the host, each within 20 minutes.
- **Result.** Done on 2026-11-19, CI green, every job within its 20 minutes
  ([`measurements.md`](measurements.md#m6d7b1-x11s-window-frames-and-pointer)):
  - `uwui-windowing` chooses its layer as it starts: Wayland's where `WAYLAND_DISPLAY` or
    `WAYLAND_SOCKET` names a compositor that opens the window, else X11's where `DISPLAY` names a
    server. Both run
    through one run of the core, `running`, whose tests on a fake platform find the handler closed
    and dropped before the window, a panic included; the loop's wait is shared.
  - X11's layer on `x11rb` 0.13.2, already in the lockfile: two connections of libxcb, the
    layer's own, which it alone reads, and Vulkan's driver's, which the raw handle names, so that
    no other thread drains the socket that the loop waits on. The window: its title, class,
    process, minimum size, fullscreen and activation through ICCCM's and the extended window
    manager hints' properties and messages, the start's `DESKTOP_STARTUP_ID` ended, its closing
    asked, the window manager's pings answered. Frames on Present's `NotifyMSC`, at the refresh's
    time; images shown from Present's notices of the driver's pixmaps, in order, across a resize
    too; RandR's period
    of the CRTC that shows most of the window; a timer at that rate, 60 a second without one,
    where the server gives no Present. The signal held while the window is unmapped or covered
    whole; an exposed window drawn again, which `Happened::exposed` tells the host; the window's
    state of filling the screen read only where a window manager runs. The pointer
    through XInput 2.1, its buttons, wheel and scroll valuators, the server's copies skipped, its
    times anchored.
  - Under Xvfb, Present notifies each refresh and lavapipe presents without it: the example
    rests, its hover draws frames and rests again, it ends on SIGTERM, its device and surface lost
    are drawn again, in the series' column of X11, which tells uwui's host
    ([`compositors.md`](compositors.md)); its crash and termination tests pass there too. The
    layer's own test there, `uwui-windowing`'s `x11`, watches the window as another client: its
    fullscreen hint without a window manager and with one, its pings, its start's end, its signal
    held while hidden, a present told across a resize, and a Wayland compositor that does not
    answer leaving it to X11.
  - The closing review, in three rounds, found the layer's own fullscreen hint told back as the
    window manager's, the layer's choice drifting from this ADR, a cursor's cell printed rather
    than observed, the startup's id set after the map, a timer's grid that saturates, tests that
    could not fail, and smaller defects; each fixed under a test that failed first where one can
    show it. It found too that a present lost shifts every later image's time: forgetting the
    images asked at a resize told a present still in flight for the next image, and was dropped;
    the lost present is left as debt ([`debt.md`](debt.md)).
  - Debt left: on X11, no key, cursor, scale nor touch before M6d.7b2; the layer runs under Xvfb
    alone, its window manager's requests, RandR's period and the matching of Present's notices
    checked by hand ([`debt.md`](debt.md)).

### M6d.7b2 — X11's keyboard, cursor, scale and touch

The second part of M6d.7b ([ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host takes the keyboard, and shows its cursor and
  scale, on X11.
- **Crates.** `uwui-windowing`; `uwui-desktop`'s tests; `scripts/compositors.sh`.
- **Delivers.** The keyboard through XKB and libxkbcommon, its code shared with Wayland's layer,
  the server's repeat, the focus and the modifiers; the keyboard's tests on compose tables of
  their own ([`debt.md`](debt.md)); the cursor's shapes from the person's theme; the scale from
  the X resources' `Xft.dpi`; touch through XInput2. Its dependencies put to the owner.
- **Done when.** Under Xvfb, the `rest` test clicks the example's field, types into it and finds
  the text in the row that *Add* makes; CI is green.
- **Measured.** CI's jobs that build the host, each within 20 minutes.
- **Result.** Done on 2026-11-22, CI green, every job within its 20 minutes
  ([`measurements.md`](measurements.md#m6d7b2-x11s-keyboard-cursor-scale-and-touch),
  [ADR-0313](adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md)).
  Its dependencies are the owner's choice: `xkbcommon-dl`'s `x11` and `x11rb`'s `xkb`, then
  `x11rb`'s `cursor`, which brings `xcursor` 0.3.11, already in the lockfile.
  - The keys through XInput2, with the server's times and its own repeat, each translated in its
    own event's state; the keymap of the server's core keyboard through libxkbcommon-x11, read
    again at XKB's notices; the modifiers told from XKB's state while the window holds the focus,
    and released as it leaves, on Wayland too; the keyboard's code shared with Wayland's layer.
  - The focus read from the server at each of the core protocol's focus events: the window's own,
    or the server's above it, following the pointer or on an ancestor, while the pointer lies over
    the window; lost while another client grabs the keyboard; given by a key that reaches the
    window.
  - The cursor's shapes from the person's theme, else the core cursor font; the arrow set as the
    window opens. The scale from the X resources' `Xft.dpi` over 96, read again as the window takes
    the focus, the owner's choice: the window opens at its logical size times it.
  - Touch through XInput 2.2, each finger a pointer of its own through the core's `fingers`, which
    Wayland's layer uses too. The loop turns only for events that tell the host something, and
    sleeps through a click, the wheel or a modifier over another window.
  - The keyboard's tests compose from a file of their own, `tests/compose/Compose`.
  - Under Xvfb, the `rest` test clicks the example's field, types `sa` and finds the row that *Add*
    makes, and the example rests while another window is clicked, scrolled and typed Shift into.
    The layer's own test, 40 cases, types, repeats, changes the keymap, composes, locks Caps Lock,
    moves the focus through `PointerRoot`, ancestors and grabs, sees each cursor's shape through
    XFixes, and reads `Xft.dpi`. The series' column of X11 tells the keys typed, the cursor by
    shape and the scale 1.5 ([`compositors.md`](compositors.md)).
  - The closing review, in five rounds, found the window woken by input elsewhere and by the root
    window's properties, a ping left unanswered at rest, the focus told wrong as the server's focus
    moved through `PointerRoot`, to an ancestor or under another client's grab, keys translated in
    a state not their own, modifiers told held after the focus left or ahead of a click, a test
    deleting the X resources it found, tests that could not fail, and smaller defects; several
    were regressions of an earlier round's fix. Each was fixed under a test that failed first, and
    the fixes proved by mutations.
  - Debt left: touch, a layout switched and XKB's `NewKeyboardNotify` reach no test against a
    server; one scale for the whole screen; another client's pointer grab through XInput2 that ends
    elsewhere leaves the window told focused, the owner's choice ([`debt.md`](debt.md)).

### M6d.7b3 — A resume's notice on Linux

The third part of M6d.7b ([ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui learns that the system resumed, on Wayland and on X11.
- **Crates.** `uwui-windowing`; `uwui-desktop`; `uwui`.
- **Delivers.** The system's notice that it resumed, with the time suspended, its source weighed
  at its start (logind's `PrepareForSleep`, or the kernel's own); carried to uwui's lifecycle
  ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).
  Its dependencies put to the owner.
- **Done when.** A resume reaches uwui on Linux; CI is green.
- **Result.** Done on 2026-11-23, CI green, every job within its 20 minutes
  ([`measurements.md`](measurements.md#m6d7b3-a-resumes-notice-on-linux),
  [ADR-0315](adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md)).
  M6d.7b's "Done when" is met. Its source and its door are the owner's choice, and no dependency
  is added: `rustix`'s `time` feature was already on.
  - The kernel's own notice: a timerfd on `CLOCK_REALTIME` that never ends, armed with
    `TFD_TIMER_CANCEL_ON_SET`, which the kernel cancels at each resume and each clock set. The
    loop's shared wait polls it, so a window at rest turns at once, on Wayland and on X11; the
    layer's measure of the time suspended tells a resume from a clock set, and
    gives it once in `Happened::resumed`. The notice never ends a run: a clock set during its
    re-arm, or a kernel that refuses the flag, leaves the resume told at a later turn.
  - uwui hears it as an action: `Ui::resumed`, the host's door, puts `ActionKind::Resumed`, with
    the time suspended and no element, in the program's queue, which only a host fills. uwui's
    desktop host gives it before the turn's inputs, logs it, and counts it as asked from outside;
    the example writes `resumed after <seconds> s`.
  - Tests: the time suspended that tells a resume; the notice armed, read from
    `/proc/self/fdinfo`; a readable notice that ends the wait and is armed again; the action from
    the door to the application's step; what asks from outside, field by field. CI's headless job
    sets its runner's clock through `sudo`, the owner's choice: three real cancels by the kernel,
    each ending its wait at once, and the script fails if that step does not run.
  - The closing review, in five rounds, found the run ended by a clock set during the notice's
    re-arm, the notice's path in the wait untested, ADR-0249 changed without being superseded, a
    false reason why CI could not test the notice, a CI step that passed with no test and a guard
    that a reshaped workflow would skip, the limit of a suspend to idle unstated, and smaller
    defects. Each was fixed, and the new tests proved by mutations.
  - Not verified: a real resume. The kernel's call at a resume, deep and to idle, on Wayland and
    under Xwayland, is the owner's check by hand
    ([`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner)).
  - Debt left: a suspend to idle whose timekeeping keeps running is not told; the host's call of
    the door is checked by review alone ([`debt.md`](debt.md)).

### M6d.7c — Windows

The fourth part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host on Windows, in step with DWM.
- **Delivers.** A Win32 window, its messages and keyboard; DWM's signal on a thread of its own;
  DXGI's statistics; the resume's notice; a covered window.
- **Done when.** The example's tests pass in CI on Windows; CI is green.
- **By hand.** The Windows virtual machine: the window at rest, covered, dragged, after a sleep.

- **Cut in three** on 2026-11-25, the owner's choice ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)): Windows' window, frames and
  pointer, on `windows-sys`, its frames on the display's vertical blank; its keyboard, focus and
  touch; the images' times, a covered window and the resume. The "Done when" above is met
  once M6d.7c3b and M6d.7c4 are done, the third part cut in three in turn ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)).

### M6d.7c1 — Windows' window, frames and pointer

The first part of M6d.7c ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host opens its window on Windows and rests there.
- **Crates.** `uwui-windowing`; `uwui-desktop`; CI's Windows job.
- **Delivers.** The layer on Win32: the window and its requests, its scale per display, the loop
  and its wait, Win32's modal loop of a move or a resize turning the host, the host's clock, frames
  on the display's vertical blank on a thread of its own, the mouse and its wheel with their times,
  the cursor's shapes, its closing and the termination signals; Direct3D 12 by default.
- **Done when.** In CI on Windows, the example rests, is hovered by the mouse and rests again, ends
  when asked to close and on Ctrl+Break, and draws again after its device and surface are lost;
  the blank window presents; CI is green.
- **Measured.** CI's jobs that build the host, each within 20 minutes.
- **By hand.** The Windows virtual machine: the window at rest, dragged and resized while it draws,
  moved between displays of two scales and two rates; its title, then its close button, held while
  it draws ([`debt.md`](debt.md)).
- **Result.** Done on 2026-12-12, CI green on `4036bdfa` for the milestone's code, its review's fixes
  checked by the next push's CI ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)):
  - `uwui-windowing`'s layer on Win32, through `windows-sys`: the window and its requests, its
    scale per display, the loop's wait and Win32's modal loops of a move or a resize turning the
    host from within, the host's clock on the performance counter, frames on the vertical blank of
    the display that holds the window on a thread of the layer's own, a timer at the display's
    period where the wait fails or comes too soon, the mouse and its wheel at their messages'
    times, the cursor's shapes, its closing, the console's Ctrl+C and Ctrl+Break.
    `uwui-desktop` opens Direct3D 12 by default, its shaders compiled with the DXC beside the
    program.
  - Tested in CI on the Windows runner's desktop (`uwui-desktop`'s `windows` test, its new job
    `windows (host)`): the example at rest, hovered and at rest again, its title, its cursors,
    resized down to its smallest size while it draws, closed by `WM_CLOSE` and by Ctrl+Break, the
    latter in a resize too, drawn again after its device and its surface are lost; the blank window
    presenting and opening full-screen; the layer's unit tests. 7 mutations, each failing a test.
  - Two closing reviews. The first found a timer early on its deadline, the display's period
    not read again, a wait at once taken for a refresh, the window's state shared unsoundly, the
    waker posting to a window gone, a panic unseen before the wait; all fixed. The second, each
    finding verified by a fresh agent: the signal kept on the timer's grid after a takeover, a held
    panic resumable within the modal loop, the console's close described wrongly, documents and
    tests' helpers behind; all fixed, with tests where code changed.
  - Measured ([`measurements.md`](measurements.md#m6d7c1-windows-window-frames-and-pointer)): every
    CI job within 20 minutes, `windows (host)` 6 min 17 s.
  - Left for later ([`debt.md`](debt.md)): keys, focus and touch at M6d.7c2; the images' times, a
    covered window and the resume at M6d.7c3; the console's close and the session's end; a press
    on the title or a button of the title holding the frames; what CI's runner cannot show, by
    hand.

### M6d.7c2 — Windows' keyboard, focus and touch

The second part of M6d.7c ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host takes the keyboard and touch on Windows.
- **Crates.** `uwui-windowing`; `uwui-desktop`'s tests and its `application` example; `uwui`'s
  comments on AltGr.
- **Delivers.** The keys, the person's layout, dead keys, AltGr and the modifiers, both Shift keys;
  the focus; touch and the pen through Windows' pointer messages, with their times; the window back
  at its logical size as it leaves the display; the example's keys that fill the display and leave
  it, and that ask for the front a few seconds later, so that another program can be brought
  forward first.
- **Decided** at its start ([ADR-0318](adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md)), by an agent in the owner's absence, approved by the owner the same day: the keys
  from their messages and `TranslateMessage`'s text, the modifiers from Windows' own state, AltGr
  neither Control nor Alt, Alt and F10 kept from the system's menu, touch through `Fingers` and the
  pen as the mouse, both read from pointer messages; the translation tested on every platform.
- **Done when.** In CI on Windows, the test clicks the example's field, types into it and finds the
  row that *Add* makes; CI is green.
- **By hand.** The Windows virtual machine, on the `application` example: its field typed into
  with the person's layouts, dead keys, AltGr and both Shift keys; Alt alone and F10 opening no
  menu, Alt+Space its system's menu, Alt+F4 closing it, Win+V pasting, the media keys; the focus
  left and given back by Alt+Tab, Alt held; a touch screen and a pen where a device gives them, a
  press of *Add*, a drag, the pen's hover and lift. `F11` filling the display and leaving it
  across a change of the display's scale, of its size, and a display of another, the window back
  at its logical size after each, the example writing `window <w>x<h> …`
  ([`debt.md`](debt.md)); `F8`, then another program brought forward within 5 s: `asking for the
  front` written, the task bar's entry flashing, the focus left where it is; `F8` alone: the
  window in front, no flash; `F9`: `asking for attention`, flashing.
- **Result.** Done on 2026-12-12, CI green on `6417ecb2`
  ([ADR-0318](adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md)):
  - `uwui-windowing`'s Win32 layer takes the keys from their messages and their text from
    `TranslateMessage`, each layout's table built with `ToUnicodeEx` without touching the system's
    dead keys; AltGr neither Control nor Alt, both Shift keys apart, the modifiers from Windows'
    own state; Alt alone and F10 kept from the system's menu; the focus; touch through `Fingers`
    and the pen as the mouse, from pointer messages at their own times; the window back at its
    logical size as it leaves the display. The translation is a pure function, unit-tested on
    every platform. The example gained F11, F8 and F9.
  - Tested in CI on the Windows runner's desktop: `s` and `a` typed by scan codes into the field,
    *Add* tapped through touch injection, which the runner must allow, F11 there and back, the
    window at its place and size; the layouts' tables of French and German built on Windows.
  - One closing review, after a first cut off before its report: nothing unsound; a key whose press
    went elsewhere told as a fresh press, the space bar's other characters lost, Alt's release
    after a declined Alt+F4 opening the bar of menus, the second Control or Alt untold, F11's way
    back and touch untried in CI, the ADR behind the code; all fixed, with tests.
  - Measured ([`measurements.md`](measurements.md#m6d7c2-windows-keyboard-focus-and-touch)): every
    CI job within 20 minutes, `windows (host)` 5 min 12 s.
  - Left for later ([`debt.md`](debt.md)): the pen's
    pressure and tilt at uwui's first stage; the first of two Shift keys let go told late; a
    pointer whose capture Windows changes to the window itself; what CI's runner cannot show, the
    person's layouts, AltGr, dead keys, a touch screen, a pen, the media keys, by hand.

### M6d.7c3a — A window's life on Windows

The third part of M6d.7c, cut from M6d.7c3 with M6d.7c3b and M6d.7c4 on 2026-12-12, the owner's
choice ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's desktop host on Windows rests while its window is hidden, learns at once that
  the system resumed, and ends its application cleanly as the session ends.
- **Crates.** `uwui-windowing`; `uwui-desktop`, its `application` example and its `windows` test.
- **Delivers.** The signal held while the window is minimized, cloaked, its session locked or its
  display off, each a reason of its own; Windows' notice of a resume turning the loop, the time
  suspended from the clocks, else from Windows' notice of the suspend; the session's end never held
  back, the application's `stop` given within `WM_ENDSESSION` through the seam's new
  `Handler::session_ends`, then the process ended, but for an installer's Restart Manager.
- **Done when.** In CI on Windows: the example's endless progress bar draws, stops drawing while
  its session is told locked and while its window is cloaked, and draws again after each; a suspend
  and a resume posted a second and a half apart write `resumed after 1 s`; `WM_ENDSESSION` writes `stopped`
  and ends the process with status 0, and with `ENDSESSION_CLOSEAPP` ends the run as a close does;
  CI is green.
- **By hand.** The Windows virtual machine: another virtual desktop, the session locked, the
  display off, a sleep and a hibernation, on Modern Standby where a machine gives it; a restart and
  a log-off with the example open.
- **Result.** Done on 2026-12-12, CI green on `c3a4d02e`
  ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)):
  - Designed first: the field surveyed from Microsoft's documentation and the sources of Chromium,
    Firefox, GPUI, Electron, Qt, SDL, GLFW and winit; the recommendations challenged, which
    changed two; four decisions put to the owner, who cut M6d.7c3 in three.
  - `uwui-windowing`'s Win32 layer holds the signal while the window is minimized, cloaked, its
    session locked or its display off, each a reason of its own (`life`); registers the window for
    Windows' notices of a suspend and a resume, which turns the loop at once, the time suspended
    from the clocks, else since the suspend's notice (`clock.rs`); answers the session's end yes,
    and at `WM_ENDSESSION` gives the host the seam's new `Handler::session_ends`, a reason shown on
    Windows' screen meanwhile, then ends the process through `TerminateProcess`; an installer's
    Restart Manager ends the run instead. `uwui-desktop`'s host stops the application and ends its
    crash record there, once; the example gained `spin`, `cloak` and `uncloak`.
  - Tested in CI on the Windows runner's desktop: frames stopped while the session is told locked
    and while the window cloaks itself, and drawn again after each; a suspend and a resume posted
    1.5 s apart, `resumed after 1 s`; the session's end, `stopped` alone, status 0, the crash record
    clean; a `stop` that panics there, status 101, its report and marker; an installer's end,
    `stopped` then `dropped`. Unit tests of the reasons, the display's state, the clocks' fallback,
    the end handed to the host once, and the host's end of its application.
  - One closing review, then a check of its fixes, each verified: the example cloaking the input
    method's window, a test's wait too short under WARP, the crash record ended before an
    installer's end, a panic of the layer hidden by a clean end, the cloak's hook waking at every
    cloak of the system, documents behind the code; all fixed.
  - Measured ([`measurements.md`](measurements.md#m6d7c3a-a-windows-life-on-windows)): every CI job
    within 20 minutes, `windows (host)` 5 min 54 s.
  - Left for later ([`debt.md`](debt.md)): a window covered by others at M6d.7c4; the images'
    times at M6d.7c3b; a session already locked at the window's opening; whether a cloak by the
    shell reaches the hook, the clocks on Modern Standby, a real lock, display off, sleep, restart
    and log-off, by hand; the application's restart after an update; `uwui-windowing`'s X11 test
    linted by no one.

### M6d.7c3b — The images' times on Windows

The fourth part of M6d.7c ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine). Windows is checked on GitHub's
hosted machines, the owner's choice of 2026-12-24, not in a virtual machine of the owner's.

- **Goal.** uwui's desktop host on Windows tells when its images showed, and draws its frames just
  in time there.
- **Crates.** `uwui-desktop`.
- **Delivers.** DXGI's statistics of the swap chain, read by the host, which holds wgpu; a present
  tied to them by `GetLastPresentCount`, the ids started again with each swap chain; statistics
  that stop or go stale forgotten; a miss judged from their count of refreshes, which changes
  [ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)'s
  rule on Windows; whether wgpu-hal's `windows` types may be used, put to the owner at its start.
- **Done when.** CI on Windows tells whether WARP gives the statistics, and tests their reading
  where it does; CI is green.
- **Measured.** On a GPU: input to shown and frames missed, drawn on the signal and just in time.
- **Decided** at its start ([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)), the owner's choices of 2026-12-24: the
  swap chain borrowed from wgpu, no dependency added; the measure on a GPU made later, in a virtual
  machine that the owner gives the graphics card and starts alone, and until then frames on the
  signal, just in time only where `UWUI_JUST_IN_TIME` asks it.
- **Result.** Done on 2026-12-24 ([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)):
  - Tried first on hosted machines: `windows-2025`, CI's, tells which present showed and no time;
    `windows-2022` tells all. CI reads the times there, in a job of its own, `windows (times)`.
  - `uwui-desktop`: DXGI's statistics tied to each image and turned into the time it showed
    (`statistics`), read at each signal and as a frame starts, for the trace, and for the pacing
    where it is asked; a miss judged by the refresh that showed the image, against what the images
    ready early take (`pacing`); on every platform, presentations that stop forgotten after eight
    images.
  - Tested: the arithmetic and the pacing on a model of Windows' display, on every platform, each of
    32 rules taken out in turn failing a test; on `windows-2022`, the times of a real window,
    across a surface made again, on the signal and with frames just in time asked.
  - One closing review, five important findings, each proved: just in time, a graphics card that
    takes more than half a refresh settled a refresh late for good, and a period read from the
    signals could keep the frames at half the display's rate; the measure's program did not start
    on a Windows just installed, and its table told no miss on the signal; eleven rules had no test.
    All mended, with eight minor ones, then checked by a second reading. Trying the measure again on
    the hosted machines found one more: Windows merges the notches of the wheel that wait, which the
    measure now pairs with their images by time.
  - Measured: nothing on a GPU. `scripts/windows-host-times.ps1` makes the measure, by hand
    ([`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner)); CI's times are in
    [`measurements.md`](measurements.md#m6d7c3b-the-images-times-on-windows).
  - Left for later ([`debt.md`](debt.md)): the gain on a graphics card and the default that it
    decides; a frame just in time, which no Windows machine has shown yet.

### M6d.7c4 — A window covered by others on Windows

The fifth part of M6d.7c ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's desktop host on Windows holds its frames while other windows cover its window.
- **Crates.** `uwui-windowing`; `uwui-desktop`'s `windows` test.
- **Delivers.** The window's geometry against the windows above it, computed on a thread of its
  own from Windows' events, as Chromium does; which windows cover, designed at its start.
- **Done when.** In CI on Windows, a window of the test's own covering the example stops its
  frames, and moving it away draws them again; CI is green. It may come before M6d.7c3b.
- **By hand.** The Windows virtual machine: the window covered, partly and whole, by ordinary,
  transparent and topmost windows; by a borderless game or video filling the display, Windows
  Terminal at an opacity, Game Bar, the views of the tasks and Alt+Tab, whose previews live; on two
  displays and at a scale above 100 %; a census of those windows' classes and styles (Spy++),
  which ADR-0322's rule names from Chromium's source and from memory.
- **Decided** at its start ([ADR-0322](adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)), the owner's choices of 2026-12-13 after a challenge:
  Chromium's rule of which windows cover, and a borderless window that fills its display; walks
  again while a window is held, against a missed event; `UWUI_COVERED_DRAWS` as a way out.
- **Result.** Done on 2026-12-13, CI green on `4127b19b` but for the link that its measurements
  add
  ([ADR-0322](adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)):
  - Designed first: Chromium's and Firefox's current sources and their history read, Microsoft's
    documentation; the design challenged, which found the layer's own fullscreen window a popup
    whose events the rule would drop, and no net for a missed event; three decisions put to the
    owner.
  - `uwui-windowing`'s Win32 layer holds the signal while other windows cover all of the window,
    a fifth reason (`Covered`): a thread of its own (`cover`), whose hooks of other programs'
    window events live only while the host draws, walks the windows above the window, holds once
    two walks a quarter second apart agree, releases at once on what can only uncover, walks again
    while held, and answers seen where it cannot tell; the window tells it its own changes. The
    rules, the walk's geometry, the events' meaning and the watch's states know Win32 by its
    numbers alone (`win32_cover`), tested on every platform.
  - Tested in CI on the Windows runner's desktop: the example at rest while a window of the test's
    own blinks beside it; the spinning example under an opaque topmost window of the test's own,
    held; with a strip seen, drawn again in 41 ms; covered again, held; the cover made
    translucent, which Windows tells by no event, drawn again by the net in 1.3 s; hidden, then
    closed, drawn again in 31 and 50 ms. Windows of the test's own read as the rule reads them.
  - One closing review, each finding proved by a test: the watch ended between frames drawn on a
    timer, a covering popup's events dropped once it shrank, a move begun at rest lost, a CI test
    that could pass on a broken release; all fixed, with seven smaller points.
  - Measured ([`measurements.md`](measurements.md#m6d7c4-a-window-covered-by-others-on-windows)):
    every CI job within 20 minutes.
  - Left for later ([`debt.md`](debt.md)): a window seen through a translucent window that Windows
    calls opaque, or captured by another program, held; the shell's classes and a borderless
    game, by hand; the walk's cost among many windows; one thread per window until M6d.7e1b.

### M6d.7d — macOS

The fifth part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The host on macOS, and macOS in CI.
- **Delivers.** An AppKit window, the view's display link, `mach_continuous_time`, the wake's
  notice; a CI job on macOS for uwui's crates and the host, its runner and scope designed at its
  start; `uwui-channel` on macOS, its sockets in a folder of the user's own, its peer by `getpeereid`.
- **Done when.** The card's whole "Done when"; CI is green, macOS included.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](debt.md)).

- **Cut in four** at its start, on 2026-12-24, the owner's choice ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)): uwui tested on macOS and
  its channel there, first, since no machine of the project's runs macOS; then its window, frames and
  pointer; its keyboard and a window's life; its bar. The "Done when" above is met at M6d.7d4.
- **After M6d.7d2, macOS waits** for uwui's 1.0, the owner's choice of 2026-12-24
  ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)): M6d.7d3, M6d.7d4 and macOS's part of M6d.8. CI
  keeps building and testing uwui there; Stage 6d closes without them.

### M6d.7d1 — uwui tested on macOS, its channel there

The first part of M6d.7d ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A change that breaks uwui on macOS shows at once, and its channel for agents runs there.
- **Crates.** `uwui-channel`; the tests of `uwui` and `uwui-render`; `scripts/`; CI.
- **Delivers.** A CI job that tests uwui's crates on a hosted Mac; clippy for macOS on Linux; wgpu
  built with Metal; the channel's sockets in a folder of the user's own, its peer from the system.
- **Done when.** The channel's tests pass on macOS; CI is green, macOS included.
- **Measured.** The macOS job within 20 minutes.
- **Result.** Done on 2026-12-24 ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)):
  - Designed first: the hosted Macs tried on a throwaway branch, macOS's window layer surveyed for
    M6d.7d2; two decisions put to the owner, the cut and `libc`.
  - CI: the job `macos`, the tests of uwui's crates on a hosted Mac; clippy for macOS on Linux, in
    `scripts/check.sh lint`; `cargo deny` over macOS's crates.
  - `uwui-channel`: Linux's code shared with macOS, `sys/unix`, each system's own part in its file;
    macOS's sockets in the user's folder of caches rather than `$TMPDIR`, which the system may clean; the
    peer and the executable tested from a process apart, on both systems.
  - wgpu built with Metal, on which `uwui-render`'s tests run on macOS; two of `uwui`'s tests that
    read the machine's keys given Linux's ([issue 39](https://github.com/Slime-Corp/SlimeEngine/issues/39)).
  - Seen on a hosted macOS 26: the engine's `widgets` example, on winit, draws through Metal, which
    `WGPU_BACKEND` chose, and takes a click.
  - Measured ([`measurements.md`](measurements.md#m6d7d1-uwui-tested-on-macos)): every CI job within
    its 20 minutes.
  - One closing review, no fault in the code; fixed: ADR-0016's features superseded, the reason
    against `$TMPDIR`, what M6d.7d had left to no card, the checks by hand written as debt.
  - Left for later ([`debt.md`](debt.md)): an application in Apple's sandbox, which a tool does not
    find; a job that finds no Mac. The attaching itself, by a person's answer, is M6d.7d2's.

### M6d.7d2 — macOS's window, frames and pointer

The second part of M6d.7d ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)),
cut in two at its design, on 2026-12-24, the owner's choice ([ADR-0342](adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md)):
one whole window, then what the window and the application do beyond it.

### M6d.7d2a — One whole window on macOS

The first part of [M6d.7d2](#m6d7d2--macoss-window-frames-and-pointer).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** An application on uwui's desktop host opens its window on macOS and rests there.
- **Crates.** `uwui-windowing`; `uwui-desktop`; CI's macOS job.
- **Delivers.** The layer on AppKit: a window and its scale, AppKit's run turning the host, during a
  resize too, the host's clock, frames on the view's display link, the mouse and the wheel with
  their times, a close asked, the termination signals, the application's quit and the session's end;
  a panic in one of AppKit's calls ending the run.
- **Done when.** In CI on macOS, the example, opened as an application, rests, is hovered by the
  mouse and rests again, draws while it is resized, ends when asked to close, on SIGTERM and at the
  Dock's Quit, and draws again after its device and surface are lost; a tool in a process of its
  own finds the example, and attaches once its prompt is clicked; CI is green.
- **Measured.** The macOS job within 20 minutes; the time without an image while the window is
  resized; the hover's.
- **Result.** Done on 2026-12-24 ([ADR-0342](adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md)):
  - Designed first: how other layers use AppKit surveyed, AppKit tried on hosted Macs, the design
    challenged; four decisions put to the owner: Apple's bindings, the oldest macOS, an application
    without a window, the cut.
  - `uwui-windowing`: the layer on AppKit, `macos`, whose wait is AppKit's own run.
  - `uwui-desktop`: images within Core Animation's transactions through a change of size, three
    images to draw into, the session's end.
  - The test `macos` of `uwui-desktop`, twelve checks of the example opened as an application, on
    the hosted Mac's display; what the display shows read by a capture.
  - Found on the hosted Macs: a window closed while the person drags it left the application without
    the mouse; its close now waits for the release. The mouse's entry, told late, could cancel a
    click; it no longer says that a button was let go of.
  - Measured ([`measurements.md`](measurements.md#m6d7d2a-one-whole-window-on-macos)).
  - One closing review, then a check of its fixes: every finding fixed, or written as debt.
  - Left for later ([`debt.md`](debt.md)): images that stay queued after a stall, what macOS runs by
    itself in the first 30 s, rare clicks left unanswered on one hosted Mac, a real Mac.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](debt.md)):
  the window at rest, dragged and resized while it draws, moved between displays of two scales and
  two rates; the list scrolled steadily on a display of 120 Hz, which macOS may slow; the Mac
  restarted with the example open.

### M6d.7d2b — macOS's sizes, several windows, and an application without one

The second part of [M6d.7d2](#m6d7d2--macoss-window-frames-and-pointer).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A window does on macOS all that it does elsewhere, and an application lives there as
  macOS's own do.
- **Crates.** `uwui-windowing`; `uwui-desktop`; CI's macOS job.
- **Delivers.** Full screen, the zoom and the minimized window, asked by the person or the
  application, each change of size drawn within itself and checked on the screen; several windows,
  each later one placed below and right of the one in use; the trackpad's gestures and their
  momentum; the cursor's shapes; the menu bar with Quit, Hide and Close; an application that stays
  open without a window, its own choice (the owner, 2026-12-24), opened again from the Dock; the
  cause of the clicks left unanswered on one hosted Mac, looked for ([`debt.md`](debt.md)); the
  whole tried on macOS 27, whose hosted machine is the label `xcode-27`.
- **Done when.** In CI on macOS, the example fills the display and comes back, is zoomed and
  minimized, its image whole on the screen meanwhile; an example of two windows closes one and draws
  on in the other; one that stays open without a window opens another from the Dock; CI is green.
- **Result.** Done on 2026-12-25 ([ADR-0361](adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)):
  - Three decisions put to the owner: staying open without a window on macOS alone, a Mac's usual
    menus, pinch and rotation left for uwui's first stage.
  - `uwui-windowing`: the layer on AppKit does what the card asks; the host lent to the system's calls
    by one type, for Windows and macOS (`lent`), which keeps the first of two panics, where Windows'
    layer kept the last; X11's window manager asked to maximize and to
    minimize a window.
  - `uwui-desktop`: `App::stays_open`, `App::reopened`, `Window::set_maximized`, `Window::minimize`; a
    device made again for a window opened after none; an agent attached acts on nothing while no
    window shows its mark. `uwui`: what is told while no window is open
    waits for the next one.
  - Tried on macOS 15, 26 and 27; the test `macos` holds nineteen checks, seven of them new, one of which
    reads the display while the system changes the window's size.
  - Found on the hosted Macs: AppKit gives two sizes in one call on the way to full screen, and its
    animation could show the first one's image, small over white. The last size alone draws now.
  - The clicks left unanswered were the test's: before the prompt's first frame, the example said that
    its button lay at the window's corner, and the test clicked there.
  - Not checked: that the GPU's device is freed while no window is open, which no test reads.
  - Measured ([`measurements.md`](measurements.md#m6d7d2b-macoss-sizes-and-several-windows)).
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](debt.md)):
  the trackpad, full screen's animation, ⌘Q, ⌘H and ⌘W.

### M6d.7d3 — macOS's keyboard, and a window's life

The third part of M6d.7d ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **When.** After uwui's 1.0 ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- **Goal.** A person types in an application on macOS, and one that nobody sees draws nothing.
- **Delivers.** The keys, layouts, dead keys, modifiers and focus; a window minimized, hidden or
  covered whole holding its frames; the wake's notice; when each image showed; VoiceOver, through
  AccessKit's adapter in the layer ([ADR-0397](adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)).
- **Done when.** In CI on macOS, a name typed in the example's field is found, and a window covered
  whole draws nothing, then draws again; CI is green.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](debt.md)):
  the person's layout, dead keys; a sleep, then the wake.

### M6d.7d4 — macOS's bar in uwui's layout

The fourth part of M6d.7d ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **When.** After uwui's 1.0 ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- **Goal.** uwui's bar holds macOS's own buttons.
- **Delivers.** The title bar given a place in uwui's layout, its three buttons, its moves and its
  double click the system's.
- **Done when.** M6d.7's whole "Done when"; in CI on macOS, the window is moved and closed by its
  bar; CI is green.
- **By hand.** On a Mac with Apple's chips, once one is at hand ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md), [`debt.md`](debt.md)):
  the bar, full screen, the green button's menu.

### M6d.7e — Decorations drawn by uwui, and several windows

The sixth part of M6d.7 ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A window has its bar wherever the compositor draws none, and a program opens several.
- **Delivers.** A bar, its title, buttons and edges drawn by uwui under Weston and Mutter, through
  [ADR-0255](adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)'s kinds of a
  point; Windows' and macOS's bars given a place in uwui's layout; several windows, a target
  removed, a layer's own target; the outputs and seats that come during the run followed
  ([`debt.md`](debt.md)).
- **Done when.** A window under Weston and Mutter moves, resizes, minimizes, maximizes and closes
  by its bar; CI is green.
- **Cut in three** at its start, on 2026-12-13 ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)), the owner's choices after a challenge
  of the design: several windows on Linux, then on Windows, then uwui's bar, itself cut in three
  ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)). macOS's bar comes with
  its layer at M6d.7d4; a layer's own target, a menu or a tooltip in a window of its own, waits for
  its reader. The run ends with its last window, a termination signal is asked once of the
  application for every window, and new notifications show on the active window.

### M6d.7e1a — Several windows on Linux

The first part of M6d.7e ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A program on uwui's desktop host opens several windows on Wayland and X11.
- **Crates.** `uwui`; `uwui-windowing`; `uwui-desktop`, its examples and its tests.
- **Delivers.** A target removed from uwui and refused from then on, the active target and the
  notifications moved to one left; the layer's API for several windows, each opened without
  waiting for another's round trip, each closed after the host's call that closes it, in Win32's
  and AppKit's own loops as in the layer's; the host's windows, each a target, a surface on one
  device that holds no window, its pacing and its budget, the application told each window that
  closes, the run ended by the last, a termination asked once; Wayland's and X11's layers with
  several windows; Wayland's outputs and seats followed, the display's period from the output that
  an image was in step with; the trace by window. Windows keeps one window.
- **Done when.** Under Weston, sway, KWin, Mutter and Xvfb, the example opens a second window,
  both at rest; the first closed, the second goes on; a termination is asked once; the last window
  closed ends the run; on Windows, a second window closes at once, the first going on; CI is
  green.
- **By hand.** On the owner's desktop: two windows of the example, the pointer, the keys and the
  focus moving between them, one moved to a display of another scale, a display plugged during the
  run; under Xwayland the same.
- **Result.** Done on 2026-12-13
  ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)):
  - Designed first: the field surveyed (GPUI, Chromium, winit, Slint, GTK 4, SDL 3, the Wayland
    protocol); the design challenged, which found the device kept on the first window's handles,
    Windows' run held by its first window, `stop` after the targets went, removed targets made
    again, and the notifications shown nowhere; four decisions put to the owner, the cut in two
    then in three among them.
  - uwui removes a target, refuses it from then on, and moves the active target and its
    notifications to one left; each target has its own stack of notifications.
  - `uwui-windowing` names its windows, each told opened before a turn and closing after the call
    that closes it, from within Win32's loop too; Wayland's layer routes each event by surface and
    follows its outputs and a seat; X11's follows the keyboard's focus window by window; Windows'
    keeps one window, a second refused.
  - `uwui-desktop`: one device without a window's handles, a surface, pacing, budget and trace's
    tracks for each window, `Windows` and `App::window_closed`, the run ended by the last window,
    a termination asked once.
  - Tested: the core's order on a fake platform, uwui's removal, the protocol's and X11's
    keyboard with two windows; two windows at rest, closed one by one, under Weston, sway, KWin,
    Mutter and Xvfb in CI, and on the Deck in Weston and Xvfb; a second window refused on CI's
    Windows runner.
  - One closing review, three important findings, each proved by a test where it could be: the
    modifiers and a dead key carried to the next window, the trace's tracks shared, the tests of
    several windows missing; all fixed, with six smaller points.
  - Measured ([`measurements.md`](measurements.md#m6d7e1a-several-windows-on-linux)): every CI job
    within its time; the `rest` tests in Weston 70 s on the Deck, under their bound of 120 s.
  - Left for later ([`debt.md`](debt.md)): one Wayland seat; several windows on one thread, their
    memory and wakes not measured; Windows' several windows (M6d.7e1b); the Wayland objects that no
    unit test makes.

### M6d.7e1b — Several windows on Windows

The second part of M6d.7e ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A program on uwui's desktop host opens several windows on Windows.
- **Delivers.** Windows' layer's state of the run apart from each window's; the waker's and the
  deadline's messages on a window of messages alone that lives for the run; one thread of the
  vertical blank for each display in use; one cover's thread for the process, which follows every
  window of the host, the program's own windows among those that cover; the cloak's hook for every
  window.
- **Done when.** In CI on Windows, two windows draw while one is dragged; a wake and Ctrl+Break
  still reach the program once its first window closed; each is held while covered, one cover's
  thread for both; CI is green.
- **By hand.** The Windows virtual machine: two windows on two displays of different rates and
  scales; a new window opened beside the window in use on the second display, focused, and not
  focused during a drag; a dead key typed in one window, then Space in the other, and after
  another program spent it: Space's text what Windows types.
- **Decided** at its start ([ADR-0325](adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md)),
  the owner's choices of 2026-12-13 after a challenge: a new window takes the focus but during a
  move, a resize or a menu of the program's; it opens beside the window in use, on its display.
- **Result.** Done on 2026-12-13
  ([ADR-0325](adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md)):
  - Designed first, then challenged, which found a hidden window that a shared refresh would wake,
    a modal loop counted for good after its window closed, a drag test that could pass on its
    fault, a window's state freed twice, and five smaller faults; two choices put to the owner.
  - `uwui-windowing`'s Win32 layer: the run's state apart from each window's, each window's held
    by its procedure for each call; the modal loops a stack; a window of messages alone that every
    thread posts to; one thread of the vertical blank for each display in use, a window given a
    refresh that came after its ask alone; one cover's thread for the process, the program's own
    windows among those that cover; one cloak's hook; the keyboard the thread's, Space's text after
    a dead key read from what Windows types.
  - Tested in CI on the Windows runner: two windows at rest; the first closed, the second at rest,
    a command still reaching the program, Ctrl+Break asked once; the second dragged by its title,
    the button held still, both drawing, then closed within its drag, the first drawing on; both
    held under a window of the test's own, one cover's and one signal's thread in the process; the
    first held under the second, drawn again 291 ms after it moved away; the second minimized,
    holding its frames beside the first. Unit tests: the refresh's dispatch, a refresh held as its
    window hides, the modal stack, a later window's place, Space after a dead key.
  - One closing review, three important findings: Space's text after a dead key right under one
    reading of Windows alone, now read from Windows' own characters; four ADRs changed without
    being superseded in part; two documents left as before. All fixed, with a pre-existing fault,
    a refresh asked before its window hid still given, and seven smaller points, the tests made
    able to fail where the drag had ended or a wake came first.
  - Measured ([`measurements.md`](measurements.md#m6d7e1b-several-windows-on-windows)): every CI
    job within its 20 minutes; `windows (host)` 8 min 53 s, its three tests of several windows
    60 s.
  - Left for later ([`debt.md`](debt.md)): one deadline for every window, which keeps a resting
    window watched; Windows' loops of a title's button, which now hold every window; several
    displays, by hand.

### M6d.7e2 — uwui's bar

The third part of M6d.7e ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)):
a bar, its title, buttons and edges drawn by uwui under Weston and Mutter, through the kinds of a
point; Windows' bar given a place in uwui's layout. **Cut in three** at its start, on 2026-12-13
([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)), the owner's choices after a challenge of the
design: uwui draws the bar in a frame of its own; its edges lie outside the window, with a shadow,
at M6d.7e2b; its buttons are fixed, minimize, maximize and close.

### M6d.7e2a — uwui's bar under Weston and Mutter

The first part of M6d.7e2 ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A window has its bar wherever the compositor draws none.
- **Crates.** `uwui`; `slime-input`; `uwui-windowing`; `uwui-desktop`, its tests; the series.
- **Delivers.** uwui's frame, its bar, title, buttons and edges, the edges over the window's own
  pixels; the kinds of a point, public, in place of `Ui::covers`; the frame's requests in the
  outputs; the layer's requests of a move, a resize, the window's menu, a maximize and a minimize;
  Wayland's states and capabilities; sizes the content's on every platform.
- **Done when.** M6d.7e's "Done when"; CI is green.
- **By hand.** On the owner's desktop, which gives xdg-decoration: the compositor's bar, or uwui's
  where it leaves the window its own; a finger on the Deck's screen moving the window; uwui's bar
  at a scale of 1.25 and 1.5, sharp.
- **Result.** Done on 2026-12-13 ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)):
  - Designed first: the field surveyed (xdg-shell, Weston, Mutter, GTK 4, libadwaita, libdecor,
    winit's frame, Zed, Chromium, WinUI 3, Electron); the design challenged, which found the bar
    stopped by a modal root and taken for the window's root, menus placed past the content, the
    release that never comes after a move, Weston's error on a maximized window's geometry, a
    finger that could not move a window, and sizes that meant two things; four decisions put to the
    owner.
  - `uwui`: the frame, a root of its own below the program's, which no modal root stops; the
    program's roots below its bar; `Kind::WindowButton`; `Ui::point_kind`; a drag past the
    threshold, a double click, a secondary click, an edge and each button asking the platform
    through `Outputs::window`, the press given up.
  - `uwui-windowing`: Wayland's requests on the serial of the pointer's press, a finger leaving
    as the compositor takes it; the configure's states and `wm_capabilities`; the bar's height
    added where uwui draws it; a size left to the window given back as it was last floating.
  - `uwui-desktop`: each window's frame told to uwui, its requests served, a close by the bar
    asked of the application, the window's size the content's.
  - Tested: uwui's frame (19 tests), the layer's states, capabilities and serials, the host's
    content and frame; in the series, the window moved, resized, maximized, restored, minimized
    and closed by its bar under Mutter, and under Weston on Xvfb, headless Weston taking no input.
  - One closing review, two important findings: the X11 layer's test left unbuilt by the workspace's
    commands, and Tab reaching the bar's buttons; all fixed, with a modal layer over the bar, a
    secondary press on a button, the notifications, the palette and a dragged panel over the bar,
    a test that could not fail, a double click across a press elsewhere, a frame that the program
    removed, the window's place in Weston, and stale documents.
  - Measured ([`measurements.md`](measurements.md#m6d7e2a-uwuis-bar-under-weston-and-mutter)): every
    CI job within its 20 minutes; the bar's test in the series 10.9 s in Weston on Xvfb and in
    Mutter.
  - Left for later ([`debt.md`](debt.md)): the shadow (M6d.7e2b), Windows (M6d.7e2c), the
    desktop's layout of buttons, Weston's window menu and cursor over the edges.

### M6d.7e2b — The frame's shadow

The second part of M6d.7e2 ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)):
margins outside the window's geometry, holding its edges and uwui's shadow. **Cut in two** at its
start, on 2026-12-14 ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)), the owner's choices after a challenge of the design: uwui's frame
decides the window's shape, which the host gives the platform; four rounded corners; a solid frame
under less transparency, on an adapter that renders on the processor, and where the surface has no
alpha; less transparency in `Preferences` now.

### M6d.7e2b1 — uwui's frame with margins, drawn cheaply

The first part of M6d.7e2b ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's frame looks as the best desktops' windows do, and costs little, before any
  platform shows it.
- **Crates.** `uwui`, `uwui-render`, their tests; `slime-benches`.
- **Delivers.** The frame's shape decided by uwui: margins from its shadow and the edges' reach,
  none on a maximized, fullscreen or tiled side; the window's rect and content area, every root,
  layer and the modal dimming within and clipped to them; edges in the margins, `Through` beyond;
  four rounded corners, the content clipped to them; the shadow drawn in the ring alone; the image
  cleared with the window's colour where it is opaque; a solid frame under
  `Preferences::reduced_transparency`.
- **Done when.** Offscreen, a framed window drawn with its shadow outside it and nothing else
  there, its corners rounded, none maximized; the cost at 4K and on the Deck measured; CI is green.
- **Result.** Done on 2026-12-14 ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)):
  - Designed first: the field surveyed (xdg-shell, Weston, Mutter, fractional-scale-v1, Mesa's
    Vulkan driver, wgpu, GTK 4, libadwaita, libdecor, winit's frame, Zed, Chromium); the design
    challenged, which found menus' shadows and the modal dimming painted on the desktop, the
    margin and its shadow decided in two places, a window that jumps on Weston, the shape sent
    before its image, a surface's alpha lost to a lost device, tests that the margins break, a
    window's fill under the program's own, and a shadow that Mutter's headless output cannot
    show; four decisions put to the owner.
  - `uwui`: `Ui::window_shape`, margins from the frame's tokens (`host::WINDOW_TOKENS`) and the
    window's states, four rounded corners; the window's rect and content area in place of the
    bar's top, every root, layer, notification, palette and the modal dimming within them; edges
    in the margins, points beyond their reach `Through`, under a modal root too; the window drawn
    first in the display list (`DisplayList::window`); `Preferences::reduced_transparency` and
    `WindowFrame::solid`, a solid frame.
  - `uwui-render`: `Canvas::draw_window`, the target cleared with the window's color, its first
    shadow written into the margins by a second pipeline, every later item kept within its rounded
    corners by the shader; a shadow under an opaque box drawn around it in up to eight items.
  - `uwui-desktop`: the frame's tokens declared, the frame solid until M6d.7e2b2.
  - Tested: the frame's shape, rect, edges and display list (4 tests beside the 19 kept, made
    solid); the ring the same image as the shadow drawn whole, pixel for pixel; a window drawn
    first; a framed window offscreen, its shadow outside it, its corners rounded, none maximized.
  - Measured ([`measurements.md`](measurements.md#m6d7e2b1-uwuis-frame-drawn-cheaply)): on the
    Deck's GPU, the shadow in its ring adds 7 µs at 1280 × 800 and 40 µs at 3840 × 2160, drawn
    whole 2.96 ms.
  - One closing review, three important findings: the widgets' test left unbuilt, see-through
    lines inside the window's corners at fractional scales, and two ADRs of the canvas changed
    without a record; all fixed, with a shadow drawn around a box that its offset takes out of it,
    a box's translucent border, a window's clear alone, a first shadow that draws nothing, the
    host's own clear dropped under a window, two tests that could not fail, and stale documents.
  - Left for later ([`debt.md`](debt.md)): the margins on Wayland (M6d.7e2b2), a tiled side
    without an edge, a floating panel's place moving by the margins.

### M6d.7e2b2 — Wayland gives the frame its margins

The second part of M6d.7e2b ([ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's frame shows its shadow under Weston and Mutter.
- **Crates.** `uwui-windowing`, `uwui-desktop`, their tests; the series.
- **Delivers.** The frame's shape given to the layer, which sets the geometry, the viewport and the
  input and opaque regions with the present that carries the image drawn for them; the image's size
  rounded once at fractional scales; the surface premultiplied while the window has margins or
  rounded corners, carried through a lost device; the solid frame on an adapter that renders on the
  processor, unless the host's switch forces the shadow, and where the surface has no alpha.
- **Done when.** Under Weston and Mutter, the geometry and regions in the protocol, the window
  resized from its margins, a click beyond them passing through, none while maximized; the shadow's
  pixels seen under Weston; CI is green.
- **By hand.** On GNOME, the shadow and rounded corners beside the system's windows, at scales of
  1, 1.25 and 1.5; the window resized from its margin, a click beyond the edges' reach passing
  through; what the compositor spends to blend the margins, and the power.
- **Result.** Done on 2026-12-14 ([ADR-0332](adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md)):
  - Two choices put to the owner: the host's switch a variable of the environment,
    `UWUI_FRAME_SHADOW=1`; Weston's screen read by a test of `uwui-desktop`, `png` its
    dev-dependency.
  - `uwui`: the shape tells the edges' reach into each margin, `WindowShape::reach`.
  - `uwui-windowing`: `Layer::set_shape`, which answers the image's size, the margins included,
    rounded once at the scale; on Wayland, the geometry, one input rectangle, the window and the
    reach, the opaque region, the window less its corners' squares, the buffer's scale and the
    viewport sent just before the present, each where it changed.
  - `uwui-desktop`: the shape given before each image; the surface premultiplied while the window
    is translucent, kept through a lost device; the frame solid on a processor's adapter without
    the switch, and where the surface offers no premultiplied alpha.
  - Tested: the regions and the rounding (2 tests of the layer), the shape given to the layer (1),
    the reach (in uwui's shape test); in the series, the geometry, regions and alpha read in the
    protocol, the window resized from its margin, a click beyond the reach passing through, nothing
    outside a maximized window, the shadow's pixels on Weston's screen. uwui draws no frame in Yuna:
    `scripts/check.sh` runs these tests, which say so and do not run.
  - Left for later ([`debt.md`](debt.md)): the compositor's cost of the margins and the power,
    unmeasured without a real display.

### W1 — The host's Windows job made reliable

Not a milestone of uwui's: track B's, before M6d.7e2b2, the owner's choice of 2026-12-14, as CI's
`windows (host)` failed on `main` at most of its runs, a different test each time
([`measurements.md`](measurements.md#w1-the-hosts-windows-job-made-reliable)).

- **Goal.** `windows (host)` passes run after run, its tests as strict as before.
- **Crates.** `uwui-desktop`'s Windows tests, `uwui-windowing`'s Windows layer, CI's workflow.
- **Delivers.** Each cause found and fixed where it lies: what wakes the example at rest, what
  keeps a drag of a title from moving its window, what shows a cursor not the window's; failures
  that tell what lay around them.
- **Done when.** No test skipped, no budget raised, no assertion loosened without the owner's go;
  `windows (host)` green on `main` at several runs in a row; CI is green.
- **Result.** Done on 2026-12-14 ([ADR-0329](adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md)):
  - The runner's image unchanged between runs that passed and failed: the causes lay in the
    tests and the layer, each tied to the runner's speed, which varies from one machine to the
    next ([`measurements.md`](measurements.md#w1-the-hosts-windows-job-made-reliable)).
  - Failures tell what lay around them: each thread that ran or ended with the module where it
    started, the modules loaded and the foreground; the cursor shown; the window under a dragged
    title and its thread's state. Probes of the job alone, six and ten runs at once, read them.
  - Windows' touch keyboard, started a second after the first touch, asks the foreground window
    through UI Automation: the touch test runs last, alone, in CI and in `CONTRIBUTING.md`.
  - A worker of Windows' thread pool, ended by the pool after its idle time, woke a rest: a watch
    where only such workers ended is made again, three times at most, the owner's choice.
  - A fault of the layer: within a modal loop of a move, turns longer than a refresh kept Windows
    from reading the mouse, the refresh's posted message always read first; a turn asked by the
    layer's own message now waits on a timer while input waits. The drag test makes each step last
    50 ms: it failed at three runs of six before, none of twelve after.
  - Done once `windows (host)` passed on `main` at the runs after the merge that
    [`measurements.md`](measurements.md#w1-the-hosts-windows-job-made-reliable) names.
  - Left for later ([`debt.md`](debt.md)): the cursor over a button found twice not the arrow, one
    of them perhaps the drag's cause, in a resize. `slime-channel`'s test that failed once more
    on `windows (tests)` confirmed its item's hypothesis, which track A follows.

### M6d.7e2c — Windows' bar in uwui's layout

The third part of M6d.7e2 ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)). It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

A Windows window's bar is uwui's, as Chromium's and Zed's are. **Cut in two** at its start, on
2026-12-14 ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)), the owner's
choices after a challenge of the design: DWM's frame kept around uwui's bar, its shadow, borders
and Windows 11's corners; the caption Windows', which moves, snaps and maximizes the window; the
host asked what a point of the bar is, synchronously.

### M6d.7e2c1 — Windows' frame around uwui's bar

The first part of M6d.7e2c ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)).
It follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A Windows window shows uwui's bar within Windows' own frame, and moves, resizes,
  maximizes, restores, minimizes and closes by it.
- **Crates.** `uwui`, `uwui-windowing`, `uwui-desktop`, their tests.
- **Delivers.** The caption taken out of Windows' frame, its borders and DWM's shadow kept;
  `WM_NCHITTEST` answered on the bar from the kinds of a point, through `Handler::point`; the
  caption and the top edge Windows', a press there told to uwui first; uwui's buttons in the client
  area, the layer maximizing, restoring and minimizing; a maximized window's inset, an auto-hidden
  taskbar left reachable, a scale changed while maximized; the bar's height in the window's sizes;
  its activation; no title bar of Windows' for a screen reader; the blank window, without a bar of
  uwui's, keeping Windows' caption.
- **Done when.** In CI on Windows, the window moves, maximizes, restores, minimizes and closes by
  uwui's bar, its hit test read; CI is green.
- **By hand.** In the Windows virtual machine, on Windows 11: the bar beside Windows' own windows,
  at scales of 1, 1.25 and 1.5, and moved between displays of two scales, restored and maximized;
  the bar and DWM's border as the window gains and loses the focus; a finger and the pen on the
  caption and the buttons; an auto-hidden taskbar under a maximized window; Narrator reading one
  bar. Windows 10 stays debt.
- **Result.** Done on 2026-12-14 ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)):
  - Designed first: the field surveyed (Microsoft's documents, Windows Terminal, Chromium, Zed's
    gpui, tao, winit); the design challenged, which found the blank window losing its caption,
    Win32's modal loops run within the host's turn, a press on the caption that never reached
    uwui's rules, touch on non-client buttons, the top's inset differing between Windows 10 and 11,
    a screen reader's second bar, and a scale changed while maximized; four decisions put to the
    owner.
  - `uwui`: `WindowFrame::platform_frame`, a frame without margins that resizes by its top edge
    alone and asks nothing of a press on its caption or edges.
  - `uwui-windowing`: `Handler::point`, `Region`, `Configured::platform_frame`; Windows' caption
    out of the frame, its borders and DWM's shadow kept; the hit test on the bar asked of the host;
    a press on the caption told to uwui first; the system menu shown by the layer; a maximize, a
    restore and a minimize posted as the system menu's commands; a maximized window's inset, an
    auto-hidden taskbar, a scale changed while maximized; no title bar of Windows' for a screen
    reader.
  - `uwui-desktop`: each point of the bar answered from `Ui::point_kind`.
  - Tested: uwui's frame within a platform's (1 test), the host's regions (1), the layer's codes
    (1) and the host asked from within the wait alone (1); on CI's Windows runner, the client's top,
    the hit test at the border, the top edge, its corner, the caption and the content, a double
    click maximizing over the work area and restoring, the system menu, the buttons, a drag and the
    close, and the blank window keeping Windows' caption.
  - One closing review, two important findings: the system menu that Windows' own handling never
    shows, and the test reading the buttons of a layout not drawn yet; both fixed, with the drag
    of full windows asked, the shell asked of an auto-hidden taskbar only where one hides, the
    host asked of windows told opened alone, and stale documents.
  - Measured ([`measurements.md`](measurements.md#m6d7e2c1-windows-frame-around-uwuis-bar)):
    every CI job within its 20 minutes; the bar's test in `windows (host)`, 6.1 s.
  - Left for later ([`debt.md`](debt.md)): Windows' button codes and Snap Layouts (M6d.7e2c2),
    Windows 10's top, a maximized window's buttons short of the display's corner, and the checks
    by hand.

### M6d.7e2c2 — Windows' buttons and Snap Layouts

The second part of M6d.7e2c ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)),
checked on GitHub's hosted machines, the owner's choice of 2026-12-24. It follows the rules of
[every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Windows 11 shows Snap Layouts on uwui's button of maximizing.
- **Crates.** `uwui-windowing`, `uwui-desktop`, their tests.
- **Delivers.** The bar's buttons answered `HTMINBUTTON`, `HTMAXBUTTON` and `HTCLOSE`; their
  non-client mouse messages, their leaving and double clicks, and touch's and the pen's non-client
  pointer messages, translated into uwui's input and answered, the capture held from a press.
- **Done when.** In CI on Windows, the buttons hover, press and act as before, and Snap Layouts,
  an injected finger and an injected pen on them; CI is green.
- **By hand.** On devices of the owner's, where there are some: Snap Layouts on Windows 11 itself; a
  real touch screen and a real pen on the buttons.
- **Result.** Done on 2026-12-24 ([ADR-0339](adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md)):
  - Tried first on hosted machines: `windows-2025` shows Snap Layouts, on a pointer moved through
    `SendInput` alone, so that CI checks what the card left to the owner; the field surveyed again
    (Microsoft's documents, Windows Terminal, Chromium, gpui, Firefox).
  - `uwui-windowing`: `Region::Button`; the buttons' codes; the mouse's non-client messages told
    as the client area's, a press holding the capture, the leaving told once whichever way the
    pointer goes; a finger's and the pen's contact that starts there followed until it lifts.
  - Mended with it: a capture that another window took clicked the button held; the pointer now
    leaves first.
  - Tested: the codes, the messages, the leaving's order, the capture lost and the contacts (4 unit
    tests); on CI's runner, the buttons lit and put out, a press dragged off and a secondary click
    without effect, Snap Layouts shown, gone, shown again and clicked through, a finger and the pen
    maximizing and restoring once each, the pen closing, a finger's drag from the caption across
    the buttons, one lifted as the window fills its display. In a trial, the first of the layouts
    clicked put the window on the left half of the display.
  - One closing review, three important findings, all in what interrupts a pointer: a capture lost
    during a drag left the hover lit; a finger held on a button as the bar went never lifted; a
    contact of the caption's was read over a button. All mended, with nine minor ones. Without its
    mending, the held finger fails the test on CI's runner; the contact's shows in the unit tests
    alone, Windows keeping to itself there a finger that it moves the window with.
  - Measured ([`measurements.md`](measurements.md#m6d7e2c2-windows-buttons-and-snap-layouts)): every
    CI job within its 20 minutes.
  - Left for later ([`debt.md`](debt.md)): a finger held on the button of maximizing, and the checks
    by hand.

### F1 — Images that never queue up

Not a milestone of uwui's: a fault of the engine that H1 found
([issue 38](https://github.com/Slime-Corp/SlimeEngine/issues/38)), the owner's choice of 2026-12-24
to mend it in a milestone of its own, once M6d.9a3a2d is done, which works in the same crates, and
before what is left of H1.

- **Goal.** On a GPU slower than the frames asked of it, the screen follows the person: fewer frames
  a second, never images that wait behind others.
- **Crates.** `slime-gfx`, `slime-app`; `uwui-desktop`, whose surface asks for the same bound, to
  check.
- **Delivers.** The cause, found first: how many submissions wait at each present, on Direct3D 12
  and on Vulkan, with Mailbox and with Fifo; then a bound on them that holds, the wait placed where
  it delays neither the system's events nor a stop.
- **Done when.** A test that fails before the fix, on CI's runner: under a load heavier than the GPU
  bears, an input shows within a bounded number of images, a minimized window rests within as many,
  and a game that Play stops ends by itself; a fast GPU loses no frame; CI is green.
- **Result.** Done on 2026-12-24 ([ADR-0344](adr/0344-images-that-never-queue-up.md)).
  - The cause: past one second, wgpu gives an image on Direct3D 12 that is not free, and one more
    waits each time, with Mailbox as with Fifo. Vulkan gives none.
  - The bound, the owner's choice: two images that the GPU has not finished, the wait in the loop,
    before the frame. What a tool or a thread asks meanwhile is answered in frames without an image,
    and a run ends without waiting for the GPU.
  - Checked by `slime-app`'s test `gpu_behind`, on CI's Windows runner, which fails without them;
    a fast GPU loses no frame ([`measurements.md`](measurements.md#f1-images-that-never-queue-up)).
  - Left for later ([`debt.md`](debt.md)): the same bound in uwui's desktop host, the
    three rare waits left, and a modest graphics card on Windows.

### H1 — Windows' checks by hand, made on hosted machines

Not a milestone of uwui's: the owner's choice of 2026-12-24, so that what a hosted machine can
check no longer waits for the owner nor for a virtual machine.

- **Goal.** Each check that named the Windows virtual machine is made on `windows-2025`, or named as
  the owner's.
- **Result, first part.** On 2026-12-24, at `6e95f9d5`, on a throwaway branch: the programs driven by
  `SendInput` and UI Automation, Direct3D 12 on WARP, each result read in a capture, the window's
  title or the log.
  - The editor on the zone: the system's dialog, selecting in the hierarchy and by a click in the
    view, framing, flying, hiding, locking, moving in the hierarchy by a drag, duplicating, nudging,
    copying and pasting, undoing, renaming, the menus, the palette, saving, Ctrl+Q, the level opened
    again as it was saved; maximized and followed from 100 % to 125 % and back.
  - Play: the game built, in its window, no console opened; Pause, Resume; Stop,
    which ended it by force, and no longer does since [F1](#f1--images-that-never-queue-up); an edit made and the game's program built while it
    ran.
  - *Hunna Wood*: its device lost, then the zone drawn again; minimized, no time on the processor
    once its frames submitted were drawn; the profile for shipping built and run.
  - The `interface` example, through UI Automation, which Narrator reads: a button pressed, a field
    set, a password told as one and never given; sharp at 100, 125 and 150 %.
  - The `application` example: French's dead key, AltGr and both Shift keys, the international
    layout's dead key; Alt alone and F10 opening nothing; Alt+Space the system's menu; Alt+F4.
  - G20 corrected in [`debt.md`](debt.md), and a fault found: images that queue up on a slow GPU.
- **Result, second part.** On 2026-12-25, machines driven step by step, at
  `2559dc50`, then with the corrections below.
  - The engine's editor, in the yard and the zone: two viewports and Blender's way; an
    arrow, a square, a ring and the cubes each dragged in one step, undone by one undo, given up by
    Escape, an arrow's drag kept whole when Alt+Tab took the focus; grouping, placing a prefab, the
    history panel; a drop landing on locked ground and passing through hidden ground, as [ADR-0169](adr/0169-the-eye-and-the-lock.md) decides; tabs moved, a panel floated,
    moved, sized, closed and opened again where it was, across starts; the window minimized and
    restored, maximized or not, at its place and size, no processor used meanwhile; a layout of the editor before
    0.7 shown as it was, each editor keeping its own file afterwards; its text
    through the clipboard to Notepad and back, its entities copied and pasted within it;
    Microsoft's Japanese input method, the
    candidates beside the caret, a composition ended as the focus moves.
  - Play: the toolbar following the dev overlay's pause; five steps asked, five fixed steps run;
    Stop in 2.75 s, the run saved, the game's end seen at once; a paused game taking no processor;
    the surface lost by the overlay's button, made again in about a second.
  - Agents: attaching to `interface`, the prompt read, *Allow this time*, *Detach*;
    `wait_for_elements` answering once a dialog and a panel closed.
  - The lists of M6d.7c1 to M6d.7c4, M6d.7e1b and M6d.7e2c1, on the `application` example: the media
    keys; a dead key kept from one window to the other; `F8` and `F9`; `F11` across changes of scale
    and of resolution; another virtual desktop, the display off, the session locked and
    disconnected; a real log-off, `stop` run; covered by ordinary, topmost and translucent windows,
    at 150 % too, and by a browser in full screen; a new window focused, but during a drag; the bar
    sharp at three
    scales, the taskbar hidden under a maximized window.
- **Two faults corrected.** A window covered whole stayed still in the previews of Alt+Tab, the
  tasks' view and the taskbar, whose windows the rule of
  [ADR-0322](adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md) took for the shell's own; and
  a window's size drifted at each change of its display's scale. Tests in CI's `windows (host)` keep
  both: Alt+Tab held over a covered window, open before it draws or after, and the scale changed
  by one step and two, there and back, the window free, then snapped. Which previews show is asked of Windows at each walk of the
  windows, as its events alone would miss a view open already, or its end.
- **Three faults left**, in [`debt.md`](debt.md): a window seen through a translucent Windows Terminal is
  held; the engine's own host draws while covered, a paused game the images alone that its window's
  events ask; a window may keep a wrong size after two changes of scale close to each other, as
  Windows then sizes it once more by itself.
- **The owner's.** What [`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner) lists for a Windows PC:
  no hosted machine has a graphics card, a second display, a touch screen, a pen, Windows 11's Win+V
  and Game Bar, a sleep, or a restart that the job survives.

### M6d.8 — The desktop host: clipboard, input methods, accessibility

- **Goal.** Copying and pasting, typing through an input method, and screen readers work on every
  compositor of the series, and on Windows.
- **Crates.** uwui's desktop host; `uwui`.
- **Done when.** Its five parts are done; CI is green.
- **Cut by subject in five** at its start, on 2026-12-25, the owner's choice
  ([ADR-0380](adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md)),
  each part in a session of its own.
- **Left out.** Input methods on X11 ([`debt.md`](debt.md)); the middle button's paste and the
  desktop's order of a bar's buttons, at uwui's first stage with the desktop's settings; images,
  files, rich text, drag and drop. macOS's part, VoiceOver among it, comes with M6d.7d3, after uwui's 1.0
  ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).

### M6d.8a1 — Copy and paste on Wayland and Windows

- **Goal.** A text copied in an application on uwui's desktop host is pasted in any other program, and
  back, on every Wayland compositor of the series and on Windows.
- **Crates.** `uwui-windowing`, `uwui-desktop`.
- **Delivers.** The layer's contract, `write_clipboard` and `read_clipboard`, their answers told with a
  turn; Wayland's data device; Windows' clipboard; the run's end, which lets a desktop keep the last
  copy ([ADR-0379](adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md)).
- **Done when.** A text goes between two programs in Yuna, sway, KWin and Mutter, and with another
  program on CI's Windows; a program that never answers holds nothing; CI is green.
- **How to test.** `cargo test -p uwui-windowing`; `uwui-desktop`'s tests `rest`, in the series, and
  `windows`, in CI.
- **By hand.** Between uwui's example and the owner's own programs; Windows 11's Win+V.
- **Result.** Done on 2026-12-25.
  - Every read goes through the system, so that a copy refused is never pasted as if it had been made.
    The first design kept the program's copy in its memory; the attack on it found that.
  - Found in Mutter: a second copy after one press is refused without a word while the first lives. The
    host lets go of the first before.
  - Checked between two programs in Yuna, sway, KWin and Mutter, and with a program of the test's own on
    Windows, its clipboard held open and a promised text late among the cases. By hand, in sway and
    KWin without a screen, with `wl-clipboard`: long texts both ways, a reader that leaves or stalls, a
    program stopped while it is read, which pastes nothing after 5 seconds, the example going on.
  - Windows' cursor of a program that starts, seen once by a test: on a hosted machine, the example
    never showed it in six starts, and calling `GetMessage` changed nothing. The code stays as it was
    ([`debt.md`](debt.md)).
  - Left for later ([`debt.md`](debt.md)): a text past 16 MiB, a copy lost with its program where the
    desktop keeps none, the middle button.

### M6d.8a2 — Copy and paste on X11

- **Goal.** The same between an application on uwui's desktop host and any program on X11.
- **Crates.** `uwui-windowing`, `uwui-desktop`'s tests.
- **Delivers.** X11's `CLIPBOARD`, owned by a window that is never shown; the targets that programs
  ask (`TARGETS`, `TIMESTAMP`, `MULTIPLE`, `SAVE_TARGETS`, and the text's names); a long text in pieces
  (`INCR`), both ways; the times of the events, never the server's current one; the copy handed over to
  the desktop's manager as the run ends, 1 second at most.
- **Done when.** The series' test of the clipboard passes under Xvfb, in place of *not run*; a text
  longer than X11's largest request goes both ways; CI is green.
- **To know.** The wait of `x11/mod.rs` set its deadline once, before its loop: a transfer's own
  deadline needs it set at each step, as Wayland's.
- **Result.** Done on 2026-12-25
  ([ADR-0384](adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)).
  - A copy names the time of the person's last input, as the card said; a read names the server's own,
    asked for each read: a program may read without an input, and an owner refuses a time older than its
    copy.
  - `uwui-windowing`'s test `x11_clipboard` plays the other program, well and badly behaved, and a
    clipboard manager; the series' test copies between two programs under Xvfb
    ([figures](measurements.md#m6d8a2-x11s-clipboard)).
  - The closing review found that no program on GTK 4 pasted a text of more than 256 KiB copied here, by a
    fault of GTK's own, which even pieces go around.
  - The program's end first waited its whole second though the manager had taken the text: nothing told
    the wait. The test found it.
  - The series' test now stops a program while seventeen reads wait on it, in every compositor. It found
    that Wayland's pipes count readers gone until the next wait: left as debt
    ([`debt.md`](debt.md)).

### M6d.8b — Input methods on Wayland

- **Goal.** A text composed through an input method shows in the field as it is composed, and enters it
  as the person accepts it.
- **Crates.** `uwui-windowing`, `uwui-desktop`; `uwui` for its contract.
- **Begins with** a throwaway trial on Wayland and on Windows' TSF, which fixes one contract for both.
- **Delivers.** `text-input-v3`: the composition, its caret, the text around it told after each change,
  the deletion around the caret, the place of the input method's window; what each compositor gives.
- **Done when.** A text is composed and accepted, then dropped, in each compositor of the series that
  gives an input method to a test; CI is green.
- **To know.**
  - TSF asks for the text in the middle of the layer's own calls, where `lent` forbids to reach the
    host: the text it needs must be the layer's.
  - Mutter 50 and KWin 6.7 give version 2 of the protocol, the others version 1.
  - Yuna's seat of agents gives text input, and an input method that a test drives through `yuna mcp`
    alone.
- **By hand.** With the owner's own input method, in the `application` example
  ([`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner)).
- **Result.** Done on 2026-12-26
  ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)).
  - One contract for both platforms: a field told by the host, edits given whole by the layer.
    Microsoft's Japanese, Chinese and Korean methods wrote right through it in the trial.
  - A composition that the focus leaves is kept as typed, the owner's choice, in the engine's host too.
  - The attack on the contract found seven faults, all mended: a `done` that niri and COSMIC number 0;
    a box that KWin takes with the next image alone; an edit that crosses a paste; a password shown,
    told as a text; a method's line breaks in a field of one line; an on-screen keyboard that no one
    asked; a NUL in a text, or in a window's title, that ended the program.
  - The closing review found two faults more, mended: a password shown, emptied, then taken back by an
    undo was told as a text; and a number dragged by its prefix as a method began to compose ended the
    program. KWin took the clause's mark away at each commit of the program's.
  - A test plays the input method in Yuna, sway and KWin. Mutter takes none but GNOME's, tried by hand.
  - Of 58 faults put in on purpose, eleven first went unseen by the quick tests; a test sees each now.

### M6d.8c — Input methods on Windows

- **Goal.** The same on Windows, with Microsoft's methods, the emoji panel and dictation.
- **Crates.** `uwui-windowing`, `uwui-desktop`.
- **Begins with** a question to the owner: the `windows` crate, which wraps TSF, a direct dependency; it
  is in the lockfile through `wgpu-hal`. IMM32, older and simpler, is the way back if TSF fails.
- **Done when.** Microsoft's Japanese and Chinese methods, and the emoji panel, type in the example on a
  hosted machine; what must hold becomes a test of CI's Windows; CI is green.
- **To know**, from M6d.8b's trial of `ITextStoreACP` on Windows Server 2025, thrown away:
  - The contract stands ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)), but
    `TextField` does not say where its text starts in the whole field, which a long text needs: an
    addition.
  - The layer keeps a copy of the field, answers TSF from it, and gives one `TextEdit` at the turn's end.
  - Each start makes a new document. A text that the program inserts without one, beside a
    composition, is taken into it, and may be lost.
  - The input scope `IS_PASSWORD` stops the three methods in a secret; a disabled keyboard compartment
    does not stop Pinyin.
  - `TS_E_NOLAYOUT`, given until the host tells the new box, suits Japanese and Pinyin; Firefox warns
    against it with older Japanese methods.
  - An edit that writes nothing leaves the selection: the contract cannot say yet that a method
    deleted the selection alone.
  - Not tried: the emoji panel, dictation, the touch keyboard and its corrections far from the caret.
- **By hand.** On a Windows 11 PC ([`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner)).
- **Result.** Done on 2026-12-26
  ([ADR-0389](adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md)):
  the `windows` crate, the owner's choice, for TSF alone.
  - Microsoft's Japanese, Pinyin and Korean methods, the emoji panel, the touch keyboard, dead keys and
    AltGr write in the example on a hosted Windows Server 2025, by captures and by what its fields held.
  - The contract gained where a field's text starts, an edit that deletes the selection alone, and a text
    written after the caret, which Korean's list of Chinese characters needs.
  - The attack on the design, then the real methods, changed it: the host's word waits while a method
    composes; a turn follows each key; the host turns within the loop that Korean's list runs.
  - A test failed once in twenty, and was right: TSF, which hears late that the keyboard is the
    program's, took its focus back from the field. The layer now watches it.
  - `tests/tsf.rs` plays a method through the real TSF; another test types with Microsoft's Japanese
    method. Both run on CI's Windows. Of 28 faults put in on purpose, a test sees each,
    one of them some twice in a hundred of its runs: a composition left to end with its document.
  - The closing review found what neither had: half a character beside what is composed panicked; an
    installer that ends the run, or a host that panics, within a loop that a method runs, never came out
    of it; a method that insists on its caret held the run. Each has its test.
  - Not tried: dictation, without a microphone there; Bopomofo, which composes nothing in that machine's
    Notepad either; a second screen and other scales.

### M6d.8d — Screen readers on Linux and Windows

- **Goal.** A screen reader reads an application on uwui's desktop host and acts in it, as in the engine's.
- **Crates.** `uwui-desktop`, `uwui-windowing`.
- **Begins with** a question to the owner: AccessKit's adapters `accesskit_unix` and `accesskit_windows`,
  new direct dependencies. The first adds some 67 crates and a thread: the start is measured before
  the choice of a default.
- **Done when.** The example's tree is read, and its button pressed, over AT-SPI on a private bus and
  through UI Automation on CI's Windows; CI is green; the cells of uwui's
  [page of platforms](https://github.com/Slime-Corp/uwui/blob/main/docs/platforms.md) name the tests.
- **By hand.** Orca on the owner's desktop, Narrator on a Windows PC.
- **To know.**
  - Windows asks for the tree (`WM_GETOBJECT`) at any time: the layer answers without the host, and
    tells a window before it shows.
  - `accesskit_unix` calls its activation under a lock; `blocking` stays under 1.7.
  - `scripts/check.sh` refuses `uwui-desktop` a platform's crate: its rule changes, or the adapters
    live in the layer.
- **Result.** Done on 2026-12-27
  ([ADR-0397](adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)):
  every application on uwui's desktop host is read and used by screen readers, on Wayland, X11 and Windows,
  without a feature, the owner's choice.
  - The adapters live in the layer, which answers alone until the host gives the tree; the host names none.
  - A hidden window that is read draws up to three frames for each ask, then rests; the question about an
    agent is said at once, without the name that the agent gives itself: both the owner's choices.
  - Told now, in the engine too: which dialog is modal; no control's own change as an announcement.
  - The tests: `scripts/screen-reader-check.sh application`, through AT-SPI on a private bus, in Yuna in
    CI and in the whole series; `screen_readers::` in `uwui-desktop`'s `windows`, through UI Automation, in
    CI's `windows (host)`.
  - Found by them: a wake taken after what it brings, on the three platforms, which could lose what a
    reader asked; a reader's press that carried no time, refused for ever by a guarded button at rest, in
    the engine too. By the closing review: a notification that a program gives after a rest, gone before it
    showed; a zero character in a text, which took the whole program off AT-SPI's bus. AccessKit's own:
    AT-SPI turned off then on at once is missed ([`debt.md`](debt.md)).
  - Orca and Narrator themselves wait for the owner ([`PLAN.md`](PLAN.md#checks-by-hand-waiting-for-the-owner)).

### M6d.9 — Agents reach an application

One core for agents, in uwui, under MIT OR Apache-2.0, which the engine builds its own families on
([ADR-0218](adr/0218-one-core-for-agents-in-uwui.md)). Cut in two by that ADR.

### M6d.9a — One core for agents, and its MCP server

- **Goal.** An agent, named and consented to, reads and drives an application on uwui, and the
  engine reaches its editor and games through the same core.
- **Crates.** uwui's core for agents and its MCP server, new crates; `slime-channel`, `slime-mcp`.
- **Delivers.** A protocol that no transport binds, so that Android and the web can carry it later;
  a first message that names the agent, with the person's consent agent by agent; numbered
  requests, and events that the program sends; attaching to a program already running; rights for
  each agent, a preview before applying, and tools found by families
  ([ADR-0209](adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)); uwui's MCP server built on
  it. The engine's channel speaking the core's protocol, and `slime-mcp` on uwui's MCP library with
  the engine's families: the world, play and editing. The place of the code that wrote an element's
  own style given to agents, its first reader
  ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).
- **Done when.** A named agent attaches to the example already running in a headless Yuna and
  drives it; a request outside its rights is refused, and one asked with a preview changes nothing
  until applied; the engine's MCP session tests pass through the core; CI is green.
- **How to test.** The servers' session tests, uwui's and the engine's.
- **Measured.** An answer of the channel, and an event from the program to the agent; the engine's
  answer against its figure before.
- **Cut in five** at its start, on 2026-11-12
  ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)): the
  core a session without input or output, in JSON-RPC, a version for each family; each part its
  questions put to the owner at its start, those that the attack on the design raised listed in the
  ADR's consequences. Until M6d.7's desktop host, its parts are checked on the engine's examples,
  programs on uwui through the engine's host.

### M6d.9a1a — The new wire, under today's meaning

The first fifth of M6d.9a, its questions decided at its start, on 2026-11-12
([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)). It
follows the rules of [every milestone of the stage](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The engine's channel speaks the core's session, each request doing what it does now.
- **Crates.** `uwui-agent`, new; `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`, with
  the owner's go for `slime-app` and `slime-editor`.
- **Delivers.**
  - `uwui-agent`: the session without input or output, both ends, JSON-RPC a message a line,
    bytes announced in an envelope; a first message naming the agent, its client, the carrier's
    secret and the families with their versions, served or refused one by one.
  - `slime-channel`: its requests in versioned families, through `serde`; its listener and client
    the desktop's carrier, with the token; neither `slime-reflect` nor `slime-serialize`.
  - `slime-mcp` naming its agent as its MCP client names itself; Play naming the editor.
  - Tests of the session over bytes and over the loopback, which Windows runs.
- **Done when.** Every MCP session test passes unchanged; a tool of another family's version is
  served the rest; a program logs the agent that connected; CI is green.
- **Measured.** At rest, with the owner's go: an answer of the channel, the median of 21 on the
  loopback, against 0.14 ms before.
- **Result.** Done on 2026-11-12, CI green on `b923757`
  ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)):
  - `uwui-agent`, under MIT OR Apache-2.0, depends on `serde`, `serde_json` and `thiserror` alone,
    which `scripts/check.sh` checks; its session reads lines within limits and refuses what is not
    JSON-RPC 2.0; a family's types cross through `call`, `read_call`, `write` and `read`.
  - The channel's families are `play`, `world`, `editing` and `interface`; a family of another
    version is refused alone and the rest served, and a request of a family not served is refused
    by both ends. The game logs the agent and its client as fields; `slime-mcp` names its agent as
    its MCP client names itself, cut to 200 characters, and Play names the editor.
  - A request's line is bounded on the game's side, far below an answer's: a line costs many
    times its size in memory while it is read, as M6d.9a1b1 measured
    ([`measurements.md`](measurements.md#m6d9a1b1-requests-in-flight)). `slime-serialize`'s `read_binary`, which only the
    channel read, is gone.
  - Every MCP session test passes, `edit` checking in addition that the editor logs the agent; the
    session's and the loopback's tests run on Windows in `cargo test --workspace`; each new test
    fails without the code it tests, checked by mutation.
  - The answer of the channel, at rest and in a release build, 42.8 µs against 48.2 µs before; CI's
    jobs within 20 minutes, `compositors (sway)` 23 s from its limit on a slower runner
    ([`measurements.md`](measurements.md#m6d9a1a-the-development-channel-on-uwuis-core-for-agents)).
  - Left for later parts: the queue and the connections welcomed, unbounded; non-finite floats
    written as `null`, refused where they are read; no test of the name's cut
    ([`debt.md`](debt.md)).

### M6d.9a1b — Requests in flight and events

- **Goal.** Several requests at once, and events that the program sends.
- **Crates.** `uwui-agent`, `uwui`, `slime-channel`, `slime-app`, `slime-editor`.
- **Delivers.** Requests in flight, bounded, answered in an order the protocol states, and
  cancellable; a cursor to the rest of a list that may be long
  ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)); events to a connection that asked for them, the editor's Play their first reader in
  place of its question every 200 ms; the interface's family moved into `uwui` behind its feature
  `agents`, with the place of the code that wrote an element's own style
  ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)); the build for shipping checked
  free of the feature.
- **Done when.** Play reads the played game's time by events; the interface's session tests pass
  through uwui's family; CI is green.
- **Measured.** An event from the program to the tool.
- **Cut in three** at its start, on 2026-11-13
  ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)):
  requests in flight, then events, then long lists and the interface's family; the rules of all
  three decided at once, as each meets the others.

### M6d.9a1b1 — Requests in flight

The first third of M6d.9a1b, started on 2026-11-13
([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Several requests of a connection at once, bounded and cancellable.
- **Crates.** `uwui-agent`, `slime-channel`, `slime-mcp`; `slime-app` and `slime-editor`, with
  the owner's go.
- **Delivers.**
  - `uwui-agent`: requests in flight, each answered once, in any order; `cancel`; the bounds,
    stated at the hello and the welcome; `BUSY`; core 2.
  - `slime-channel`: a reader and a writer for each connection, 8 welcomed, the outbox bounded
    in bytes; a client whose own thread reads, a timeout for each request.
  - `slime-app`: one request of each connection in turn, within a budget of time; a cancelled
    edit or capture answered, never applied; a closed connection's requests cancelled; the
    captures of a frame sharing its image.
  - `slime-mcp`: an agent's calls side by side.
  - A request's memory as it is parsed, measured.
- **Done when.** A connection's requests answered out of their order; a read answered while an
  edit waits for a drag; a cancelled edit never applied; a tool that never reads keeps the game
  within the bounds; every MCP session test passes; CI is green.
- **Measured.** At rest, with the owner's go: an answer of the channel, against 42.8 µs; a
  headless run's frames with agents at the bounds, with the budget and without
  ([ADR-0252](adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)).
- **Result.** Done on 2026-11-13, CI green on `8581945`
  ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0252](adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)):
  - `uwui-agent`, core 2: a connection's requests in flight, answered once each in any order,
    `BUSY` past the bounds that the welcome states, a number in flight refused, `cancel`, and
    `TOO_LARGE` for an answer past what the tool reads; the tool's end holds back what would pass
    the bounds.
  - `slime-channel`: a reader and a writer for each connection, the game's thread never on a
    socket; a bounded number of connections; none of a connection's requests taken while its
    writer is behind, the answers' JSON counted; a place freed as its answer leaves for the
    writer, which the owner's decision records; a client shared by threads, each request with
    its own timeout.
  - `slime-app`: one request of each connection in turn within a budget of time; what waits and
    was cancelled answered `CANCELLED`, never done; a frame's captures share its image.
    `slime-mcp`: an agent's calls side by side, a connection replaced only once lost.
  - Two closing reviews, after which two hangs and seven defects were fixed; each new test fails
    without its code, checked by mutation.
  - Measured at rest, in release builds: an answer of the channel, 45.3 µs against 41.1 µs
    before, the writer's hop; a request's line, up to 25 times its size while read, not the 17
    that the documents gave; with seven agents at the bounds, frames of 4.1 ms with the budget,
    and none at all without it
    ([`measurements.md`](measurements.md#m6d9a1b1-requests-in-flight)).
  - Left for later ([`debt.md`](debt.md)): the bounds of memory in the carrier until a second;
    answers already taken counted only once made; the budget not measured from input to present;
    `slime-mcp`'s `stop_game` and `drive_played_game` under the server's lock; three helpers
    writing an error's causes.

### M6d.9a1b2 — Events

The second third of M6d.9a1b, started on 2026-11-13
([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
[ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** A program sends a connection the changes it subscribed to.
- **Crates.** `uwui-agent`, `slime-channel`; `slime-app` and `slime-editor`, with the owner's go.
- **Delivers.** `subscribe` and `unsubscribe`, the events listed in the welcome; a cell for each
  subscription; `play/time`, published at the frame's end; Play on one queue, without polling.
- **Done when.** Play reads the played game's time by events; a tool that stops reading keeps the
  game's memory flat; CI is green.
- **Measured.** At rest, with the owner's go: an event to the tool, median and slowest of 21, alone
  and behind a capture; the channel's answer again; no wake at rest with a subscription.
- **Result.** Done on 2026-11-13, CI green on `15a6c2b`
  ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md),
  its seven questions decided by the owner):
  - `uwui-agent`: a family's events declared by the program and listed in the welcome, read as
    none from a welcome of before; `subscribe` and `unsubscribe` checked whole, in flight as any
    request; an event larger than the tool reads not written. Core 2 and `play` 1 kept.
  - `slime-channel`: a cell for each subscription, started and ended as the writer takes the
    answers, compared as written, written once between two answers; none started once the reader
    finished or the game stopped; `Client::connect_with` hands the events and the connection's
    end to a function, outside the client's lock.
  - `slime-app`: `play/time`, pause, speed and `held`, published at the end of each frame while
    subscribed; a game at rest wakes none of the channel's threads.
  - `slime-editor`: Play on one queue, without `POLL` and `MEASURE`; a build's end posted as
    cargo's outputs close; the game's end seen as its connection closes, checked each second; a
    refused control told the last time received; a start's and a build's inputs told apart.
  - Two closing reviews, after which three defects were fixed, a subscription armed after the
    reader finished or the game stopped and a stop missed after a refused control; every new test
    fails without its code, 32 mutations checked.
  - Measured at rest, in release builds: an event in 22.4 µs alone and 13.2 ms behind a 4K
    capture; the channel's answer, 45.7 µs against 46.3 µs before; Play's time to control on
    100 000 entities as before ([`measurements.md`](measurements.md#m6d9a1b2-events)).
  - Left for later ([`debt.md`](debt.md)): three paths of Play without a test; `play.zone` and
    Windows by hand.

### M6d.9a1b3 — Long lists and the interface's family

The last third of M6d.9a1b
([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)),
started once M6d.5c3a changed `Ui`'s methods of input, which an agent's action calls
([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)).
Cut in two at its start, on 2026-11-14
([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md)):
the family moved first, then long lists, so that the elements' cursor is written once, in `uwui`.

### M6d.9a1b3a — The interface's family in uwui

The first half of M6d.9a1b3, started on 2026-11-14
([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md)),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui serves the interface's family.
- **Crates.** `uwui-agent`, `uwui`, `slime-channel`, `slime-app`, `slime-mcp`; the shipping step
  of `scripts/check.sh`, by the owner's leave.
- **Delivers.** The family's messages in `uwui-agent`, version 2, each element with its target;
  `uwui::agents` answering them; `interface/style`; the shipping check refusing `agents`, shown to
  fail at every run.
- **Done when.** The interface's MCP session tests pass through uwui's family; CI is green.
- **Measured.** Nothing timed.
- **Result.** Done on 2026-11-14, CI green on `52e5fe1`
  ([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md),
  its five questions decided by the owner):
  - `uwui-agent`'s module `interface`, version 2: the family's messages, plain types. Each element
    names its target; a pixel is read on the target named, or on the active target;
    `interface/style` gives the places of the calls that wrote an element's own style.
  - `uwui`'s module `agents`, behind its feature `agents`, answers them: the first reader of
    `OwnStyle::places`, each declaration with its field as a style sheet writes it,
    `layout.padding.start`, its state and the theme's token that it names.
  - `slime-channel` carries the family as it carries `editing`, reads an answer of the interface
    as the family's own, and counts it against the bounds as the family writes it.
    `slime-app` cuts a capture from the window's image, and refuses an element of another target.
    `slime-mcp` gains `element_style`, and reads `element_at` on the window's target.
  - The shipping step of `scripts/check.sh` refuses `uwui-agent` and `agents`. It reads uwui's
    features in its inverted tree, where `agents` shows: the tree that it read before never
    showed it. It fails when cargo fails or the binary is missing. Each detector first finds what
    it looks for in the game's default build. A manifest that gives the shipping build
    `uwui/agents` makes it fail, as four other mutations of the check do
    ([`measurements.md`](measurements.md#m6d9a1b3a-the-interfaces-family-in-uwui)).
  - One closing review, after which one defect was fixed: the interface's answers counted no byte
    against the channel's bounds. Of 14 mutations of the new tests, 13 fail them; the last,
    the game's image answered for the interface's, writes the same JSON.
  - Left for later ([`debt.md`](debt.md)): a family's codes of faults dropped by the channel,
    followed at M6d.9a1b3b; the target that the MCP server shows untested, the engine drawing one
    target.

### M6d.9a1b3b — Long lists

The second half of M6d.9a1b3
([ADR-0259](adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md)),
cut in two at its start, on 2026-11-14
([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)):
the lists first, then the editor's journal, whose first entry holds the level on one line.

### M6d.9a1b3b1 — Lists

The first half of M6d.9a1b3b, started on 2026-11-14, designed in
[ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** Entities, elements and the log read by pages.
- **Crates.** `uwui-agent`, `uwui`, `slime-world`, `slime-channel`, `slime-app`, `slime-mcp`.
- **Delivers.** ADR-0260's cursor, bounds and cut texts; faults' codes both ways and `STALE`;
  `world` 2, `interface` 3; the MCP server's lists paged.
- **Done when.** A list passes an element larger than the tool's line; a world replaced makes its
  cursor stale; seven agents listing keep the frame's start in budget; CI is green.
- **Measured.** At rest, with the owner's go: a page of a thousand elements; seven agents' frames.
- **Result.** Done on 2026-11-14, CI green on `9ca2f80`
  ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md),
  [ADR-0263](adr/0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md)):
  - `uwui-agent`'s module `page`: what bounds a page, by count, bytes of JSON within the tool's
    line and a share of time past a floor of visits; the cursor, bound to the process and to its
    maker; texts cut to fit; the fault `STALE`. The welcome gives the carrier the tool's limits.
  - `uwui` lists elements by pages: its cursor holds each element from the root down with its next
    sibling, and a page resumes after each where it stands now. `slime-world` gives
    `entities_after` and each world's number. `slime-channel` carries every fault's code both
    ways and gives each request its page. `slime-app` pages the entities and the log, each page
    within its share of the frame's start. The MCP server gathers the game's pages for an agent,
    `next` first.
  - Measured ([`measurements.md`](measurements.md#m6d9a1b3b1-lists)): a page of a thousand
    elements falls from some 1.7 ms to some 0.39 ms; with seven agents listing, a frame from
    some 4.1 ms to 1.7 ms, the frame's start within its budget.
  - Two closing reviews. The first found the walk of elements resumed by indices, which listed
    elements twice when rows were added above and never ended in a list that grows at its top;
    fixed, with five lesser points. The second found rows removed above the cursor skipping as
    many after it, which the next sibling's anchor fixed (ADR-0263). 39 mutations of the new
    code each fail a test, one by never ending.
  - Left for later ([`debt.md`](debt.md)): answers that may grow and are not paged, a page's
    cost counted twice, the process's number on the web, the depth past which a cursor of elements
    passes a short line, siblings reordered that a list may skip or double.

### M6d.9a1b3b2 — The editor's journal

The second half of M6d.9a1b3b ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)), started on 2026-11-14, designed in
[ADR-0265](adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** The editor's journal read by pages, whatever its size.
- **Crates.** `uwui-agent`, `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`.
- **Delivers.** ADR-0265's pages of the journal; `editing` 2; `editor_journal` paged.
- **Done when.** A journal past the tool's line, its level's entry past a page, read whole by
  pages, byte for byte; a level opened between pages makes its cursor stale; CI is green.
- **Measured.** A page of the journal read on the editor's thread.
- **Result.** Done on 2026-11-14, CI green on `2dd530f`
  ([ADR-0265](adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md),
  [ADR-0267](adr/0267-a-page-of-the-journal-apart-from-the-one-handler-a-cut-journals-start-refused-a-floor-of-4-kib.md),
  their questions decided by the owner):
  - The journal draws its own number from a counter of the process, and counts the bytes that it
    wrote in whole entries. A page reads its file by seek within them, in pieces from 4 KiB, its
    JSON counted by blocks of 64 bytes; it ends after its last line's end, else at a character's
    boundary, and replaces each run of bytes that is not UTF-8, marked `lossy`. A level opened
    makes its cursors stale; a cut file refuses the journal's start; a journal whose write failed
    adds nothing more and refuses its pages.
  - `editing` 2. `Simulation::edit` takes the request's page and its clock; a page is answered
    apart from the editor's one handler, and publishes nothing. `uwui-agent` gives
    `json_char_size` and `Pager::time_passed`; `Reply` is made from a `Fault`. The MCP server's
    `editor_journal` pages for the agent, within the bytes that it asks, `next` first.
  - Measured ([`measurements.md`](measurements.md#m6d9a1b3b2-the-editors-journal)): a page of
    32 KiB takes some 21 µs of the editor's thread, a page of 1 MiB its share of 0.5 ms, where
    reading a journal of 8 MiB whole took 0.35 ms, and 5.2 ms from the disk. A first version of
    the page cost ten times as much a byte, and was rewritten before the closing review.
  - Two closing reviews. The first found a cut journal's start answered `STALE`, on which a tool
    lists again and so looped, a torn write that a page could show, a floor that read 64 KiB
    whatever its time, and drift from ADR-0156; the second, the refusal's advice that could not
    be followed, a floor of two reads, a journal created without appending, and drift from
    ADR-0265, which ADR-0267 records. Of 82 mutations of the new code, across its versions, each
    fails a test but one, equivalent; three that first survived showed tests too weak, made
    stronger.
  - Left for later ([`debt.md`](debt.md)): a page read on the editor's thread, which a slow disk
    may let take a frame (M6c.Q2f); the journal read whole as a level opens, and its growth across
    recoveries (M6c.Q4); an agent following the editor's steps by reading the journal again
    (M6d.9a2); an answer counted twice (uwui's first stage).

### M6d.9a2 — uwui's MCP library and families

- **Goal.** uwui's MCP library, and the engine's MCP server on it.
- **Cut in three** at its start, on 2026-11-15 ([ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)): the library reaches a program through its
  host's carrier; a program's faults reach an agent as a tool's errors; an agent follows what
  changes through requests that wait, not events. uwui's MCP server as a program of its own waits
  for a carrier of uwui's.

### M6d.9a2a — The library

The first part of M6d.9a2, started on 2026-11-15, designed in [ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
under [the stage's rules](#stage-6d--uwui-leaves-the-engine).

- **Goal.** uwui's MCP library, and `slime-mcp`'s tools of the interface through it.
- **Crates.** `uwui-mcp`, new; `slime-mcp`; `slime-channel`.
- **Delivers.** The carrier's interface, the engine's and one in memory; the interface's tools;
  one loop of pages; faults as tools' errors; MCP's cancel as the core's; the agent's name cut.
- **Done when.** The library's session tests drive a `Ui` in memory, on Windows too, through
  MCP's handshake and `2026-07-28`'s requests; the engine's interface tests pass through it; CI
  is green.
- **Measured.** Before, at its base commit: the engine's answer through MCP.
- **Result.** Done on 2026-11-15, CI green on `35c6ac6` ([ADR-0269](adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md), [ADR-0272](adr/0272-the-carriers-families-and-its-connections-state-join-it-at-their-first-reader.md)):
  - `uwui-mcp`, under MIT OR Apache-2.0: `Carrier`, which an MCP server's own type is, sends a
    request of the core and cancels it; `ask` runs it on threads that may block, and a call that
    its agent cancels cancels its request, sent or not yet; `interface_tools` gives the interface's
    five tools to any such server; `gather` reads a long list's pages, `next` first; a program's
    faults are tools' errors; `agent_of` cuts the agent's name in bytes of JSON.
  - `slime-mcp`'s server is the engine's carrier, over the development channel, the game that an
    editor plays reached as before; `slime-channel`'s `Client::send_call` and `Canceller` serve
    it. `element_at` takes a target.
  - The library's session tests speak MCP to its server through a pipe in memory, on an interface
    of two targets that `uwui` answers through both ends of the core's session; the engine's
    `interface` and `widgets` session tests pass through the library.
  - Measured ([`measurements.md`](measurements.md#m6d9a2a-uwuis-mcp-library)): the engine's
    answer through MCP unchanged, some 16.7 ms, one frame of the editor's at 60 Hz, which hides
    what the library adds.
  - The closing review found the crate's licence files missing and unnamed in `LICENSE.md`, a
    test that would fail on Windows, a cancel that could block the server's one thread, and drift
    from ADR-0269, which ADR-0272 records; all fixed. 26 mutations of the new code each fail a
    test; the guard that sends nothing once a call is cancelled covers a race too short to test.
  - Left for later ([`debt.md`](debt.md)): `slime-mcp`'s own loop of pages beside the library's,
    a tool's name taken twice caught by a test only (M6d.9a2b).

### M6d.9a2b — The engine on the library

- **Goal.** `slime-mcp`'s every tool through `uwui-mcp`.
- **Cut in two** at its start, on 2026-11-15 ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)): the engine's
  families take the core's typed way; a family not served is refused as it is sent; the server's
  game comes off its lock in a part of its own, as concurrent work.

### M6d.9a2b1 — The engine's families on the library

The first part of M6d.9a2b, started on 2026-11-15, designed in [ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md).

- **Goal.** `slime-mcp`'s tools of `play`, `world` and `editing` through `uwui-mcp`.
- **Crates.** `slime-mcp`, `uwui-mcp`, `slime-channel`; `uwui-agent`'s refusal of a family
  ([ADR-0275](adr/0275-a-familys-refusal-gives-the-version-that-the-program-serves.md)).
- **Delivers.** A typed `ask`, which the interface's tools and the engine's take; the families
  `play`, `world` and `editing` as the library's, their lists through `gather`, `slime-mcp`'s own
  loop of pages gone; one rule of routing; the server's instructions written by each family; a
  tool's name taken twice an error as the server is built; a family not served refused as it is
  sent, in the carrier's words; `read_logs` by a cursor bound to its program; the tool's side of
  `slime-channel` without its second way to the interface; `slime_channel::why` public.
- **Debt settled.** `slime-mcp`'s own loop of pages; a tool's name taken twice caught by a test
  only; the error's chain, three helpers made two ([`debt.md`](debt.md)).
- **Done when.** The engine's MCP session tests pass through the library; a call that its agent
  cancels while an edit waits becomes the core's cancel of that request, on a program of the
  test's own, on Windows too; the game that an editor plays is reached by the interface's tools,
  tested in the editor's window; CI is green.
- **Measured.** The engine's answer through MCP against its figure before M6d.9a2a, and what the
  MCP layer adds where frames do not hide it.
- **Result.** Done on 2026-11-15, CI green on `2a9eaf2` ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md),
  [ADR-0275](adr/0275-a-familys-refusal-gives-the-version-that-the-program-serves.md)):
  - `uwui-mcp`: a request of a family's own type, `request`, which the interface's tools and the
    engine's take; `List` typed by its family; a server's tools gathered by families, `Family` and
    `Tools`, each with its paragraph of the server's instructions, a tool's name taken twice an
    error, `Taken`, as the server is built.
  - `slime-mcp`: its 27 tools of `play`, `world` and `editing` through the library, in a module
    each, its own loop of pages and error helper gone; one rule of routing; a call that its agent
    cancels cancelled in the program; `read_logs` by a cursor bound to its program, its pages held
    to that program, `next` while lines follow and `end` at the log's end.
  - A family that the program serves at another version is refused in words that name the side to
    build again: the core's refusal gives the version served (`uwui-agent`, ADR-0275).
  - `slime-channel`: `why` public, `Client::refused`, the families' names; its tool's side refuses
    the interface's requests, which `send_call` sends.
  - Tested: a call cancelled while the program holds its edit, through the server, on a program of
    the test's own, on Windows too; the server answering while a game starts; the played game's
    interface reached in the editor's window; cursors of the editor's log and of its game's refused
    each by the other.
  - Measured ([`measurements.md`](measurements.md#m6d9a2b1-the-engines-families-on-uwuis-mcp-library)):
    the calls answered at once take some 0.08 ms less than before M6d.9a2a, 0.124 ms for a short
    reply; on the editor's window, one frame at 60 Hz still, some 16.7 ms.
  - The closing review found `read_logs` holding the server's one thread while a game started,
    its cursor's binding untested and racing, and the side to build again undecided, which the
    owner settled by ADR-0275; all fixed, and a second review found the corrections whole. 27
    mutations of the new code, 26 fail a test; the one left touched a check that the corrections
    removed. The series of compositors builds the `world` example, which `edit_window` plays.
  - Left for later ([`debt.md`](debt.md)): the server's game on its lock and a capture's PNG on
    its one thread (M6d.9a2b2); two helpers of an error's chain (M6d.12).

### M6d.9a2b2 — The server's game off its lock

- **Goal.** No tool of `slime-mcp` waits on its lock for a game that starts, stops or is driven.
- **Crates.** `slime-mcp`, `uwui-mcp` (a capture's PNG).
- **Delivers.** One state of the server's game, `Starting`, `Running` or `Stopping`, numbered by
  each start; `start_game` off the lock, given up when its call is cancelled or the game stopped;
  `stop_game` by closing the game's standard input, killed after 120 s; `drive_played_game` off
  the lock, the last call winning; the server's end the same way; a game stopped told so, not
  connected to again; a capture written as PNG off the server's one thread.
- **Debt settled.** `start_game`, `stop_game` and `drive_played_game` holding the server's lock; a
  capture written on its one thread ([`debt.md`](debt.md)).
- **Done when.** `stop_game` ends a game whose sixteen places in flight are held by long steps,
  well within 120 s, the game ending on its own; a start cancelled leaves no game; a start after a
  stop runs; CI is green.
- **Measured.** CI's jobs that run the server's tests, each within 20 minutes.
- **Result.** Done on 2026-11-17, on `feeb792`, CI green on `e3ba654` but for uwui's host's test of
  rest, which fails now and then ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)):
  - `slime-mcp`'s game in one state, starting, running or stopping, numbered by each start, behind
    a lock that no tool holds across a wait or a connection; the other tools answer at once that
    the game starts or stops.
  - `start_game` given up by its call's cancel, even as it answers, or by `stop_game`, killing the
    program that it started; `stop_game` by closing the game's standard input, killed after 120 s;
    the last call of `drive_played_game` winning; the server's end the same way; a request that a
    stopped game breaks told so, never connected again; one request at a time connecting again to
    a game whose connection broke.
  - `uwui_mcp::image` async, a capture encoded as PNG on a thread that may block.
  - Tested by `slime-mcp`'s `tests/game.rs`, on the tests' own programs, on Windows too: the other
    calls answered while a start waits, a second start refused; a start cancelled, then one given
    up by `stop_game`, each leaving no program; `stop_game` ending a game whose sixteen places a
    request to run steps holds, a seventeenth waiting, in well under a second, the game ending on its
    own; a start after it; two calls of `drive_played_game` against a later one. Each of these tests
    hangs past 300 s against the server before.
  - The closing review found the test of a program left behind unable to fail, a cancel crossing
    the start's answer leaving the game running, a burst of connections once one broke, and texts
    that said a program stopped before it was; all fixed. 11 mutations of the new code, 9 fail a
    test; of the two left, one changes a message alone, and one needs a race that no test can
    time, a request of a stopped game failing once a new one started. A start given up after its
    program said where it listens is untested ([`debt.md`](debt.md)).
  - Measured ([`measurements.md`](measurements.md#m6d9a2b2-the-servers-game-off-its-lock)): CI's
    jobs each within 20 minutes.
  - `rmcp`'s chrono, declared unmaintained on the same day, ignored by `deny.toml` with its
    reason, the owner's choice.
  - Left for later ([`debt.md`](debt.md)): connections that cannot be cancelled while they wait for
    a welcome, a capture's answer written on the server's thread (M6d.12); a test of
    `slime-channel`'s subscriptions that failed twice on Windows, its failure now telling why.

### M6d.9a2c — Waiting

- **Goal.** An agent waits for a change of the interface, or for the editor's next steps.
- **Cut in four** at its start, on 2026-11-18 ([ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)): each family
  described first; the journal's wait, then uwui's waits, then the interface's wait on the wire.
  A program at rest with a wait in flight runs no frame and wakes no thread; a connection holds
  fewer waits than its places in flight; tests never wait the tools' bound.
- **Debt settled.** An agent that follows the editor's steps by reading its journal again
  ([`debt.md`](debt.md)), at M6d.9a2c2.

### M6d.9a2c1 — Each family described

The first part of M6d.9a2c, started on 2026-11-18, designed in [ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md).

- **Goal.** Each family's messages, and the core's own, described in a file kept with its code,
  and held to its version by a test
  ([ADR-0295](adr/0295-each-familys-messages-described-and-held-to-its-version-from-m6d9a2c.md)).
- **Crates.** `uwui-agent`, `slime-channel`.
- **Delivers.** The lines of `interface`, `play`, `world`, `editing` and the core, read from their
  types through `schemars`; each family's description and a kept copy of its current version; the
  test, and the command that writes the descriptions again; `cancel` and `subscribe` typed, read as
  before; the check that refuses a change to a kept copy. No version raised, no behaviour changed.
- **Debt settled.** No family's messages described, nothing holding a family to its version
  ([`debt.md`](debt.md)).
- **Done when.** Each family's test fails on a copy whose message changes without its description,
  and on one whose request gains a field, or whose field is removed with its description written
  again, without its version raised; a field added to a reply, or a comment reworded, passes; CI
  is green, on Windows too.
- **Result.** Done on 2026-11-18, CI green on `79f9faf6` ([ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)):
  - `uwui_agent::description`: a family's messages read from their types' JSON Schema, through
    `schemars`, into one line for each message, value and field; `check`, which holds a family to
    its description and to the kept copy of its version. The walk fails on what it cannot read.
  - The descriptions and kept copies of `core` 2 and `interface` 3 in `crates/uwui-agent/families/`,
    of `play` 1, `world` 2 and `editing` 2 in `crates/slime-channel/families/`; their tests, written
    again by `UWUI_DESCRIBE=write`. The core's envelope, which two private types write, is lines
    marked `(by hand)`.
  - `cancel` and `subscribe` typed for their description, `cancel` read through its type from an
    object alone, as before.
  - Made precise while it ran, the owner's choice for the first: a new case of a choice named by
    its tag or its constant passes in a request, as a new request does, and fails in a reply or an
    event; and `scripts/check.sh` holds each kept copy to what it held when it was added, reading
    the whole history, which CI's lint job fetches, rather than comparing with a base commit.
  - Checked by hand on copies of the code: a message changed without its description fails; a
    request's field added, its description written again, fails until the version is raised, then
    passes; a reply's field changed fails in the three engine families; a reply's field added and
    comments reworded pass; a field added to the core's `cancel` fails.
  - The closing review found a message's root unchecked, new cases of choices caught in requests and
    not in replies, `cancel` reading an array, a check that passed when git failed or a run was
    cancelled, and untested branches; a second review found a tagged case holding a type losing its
    fields, a check that one slip in the history would fail for good, labels that a path cannot
    hold, and documents behind; all fixed.
  - Measured ([`measurements.md`](measurements.md#m6d9a2c1-each-family-described)): CI's jobs each
    within 20 minutes.
  - Left for later ([`debt.md`](debt.md)): the lines written by hand, and fields read or written by
    functions of their own, which the test does not see.

### M6d.9a2c2 — The journal that waits

- **Goal.** An agent waits for the editor's next steps.
- **Crates.** `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`.
- **Delivers.** `editing/journal`'s `wait`, answered once the journal grows past its cursor, and
  `end`, a cursor at the journal's end; `editing` 3, its kept copy; the wait held in `slime-app`'s
  channel as a request in flight, bounded and cancelled; `slime-mcp`'s journal tool waiting under
  60 s, giving `end`, the journal's `after`
  ([ADR-0310](adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)).
- **Done when.** A tool waits for the next step and sees each step once; a wait is answered stale
  when a level opens, and refused once a write of the journal failed; a program at rest with a
  wait in flight runs no frame for 10 s; a connection's reads pass while it waits; CI is green.
- **Measured.** From a step to the tool's answer.
- **Result.** Done on 2026-11-18, CI green on `40d9ae07` ([ADR-0310](adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)):
  - `editing/journal`'s `wait`, and `end` on the page that reaches the journal's end; `editing` 3,
    its kept copy; `end` described in `play` and `world` too, without a version raised.
  - `Simulation::wait`, a read that answers a request that waits, apart from `edit`; the journal
    finds a wait at its end from its number, its torn mark and the cursor's place, without reading
    its file.
  - `slime-app`'s channel holds the waits apart from what makes frames run, and asks them again in
    each frame once the simulation ran, before the frame is drawn, those that ask the same page
    once; at most 8 of a connection, its cancelled ones left out, then `BUSY`
    (`slime_channel::MAX_WAITS`).
  - `editor_journal` takes `wait`, in seconds, at most 50, its bound cancelling the request through
    `uwui-mcp`'s cancel, and gives `end`, the journal's `after`, the owner's choice; a wait that no
    entry answers gives its cursor back.
  - Tested: in a run on demand, held waits run no frame, a connection's reads pass, a ninth wait of
    it is `BUSY` while another's is held, a cancel is answered, a closed connection's wait is asked
    no more, a step made in the simulation's update answers every wait in its frame; in the editor, a wait at the end reads
    nothing, a step answers it once, a level opened answers it stale, a failed write refuses it;
    through the MCP server, a wait of a second gives its cursor back, one answered by a step gives
    that step and a new end, one of fewer bytes gathers the pages after it, a wait held while
    another level opens is stale, and the editor at rest with a wait of 50 s in flight wakes none
    of its threads in 10 s; on Windows too, a tool's bound and its agent's cancel each cancel the
    request in the program. The tests' session keeps the answers read while another was awaited.
  - A fresh agent attacked the design first: a contract that let a request asked again make a
    step at each frame, a timeout that left the request held, tests that could not fail, a test
    session that dropped answers, and `end` against ADR-0269, which the owner decided. The closing
    review found the count per connection, the agent's cancel and the gathering after a wait
    untested, no changelog, and documents behind; all fixed. Answering at the frame's end, as first
    built, made a wait wait for the frame's drawing: moved before it. A second review found that
    point untested, and documents behind it; fixed.
  - Measured, disturbed ([`measurements.md`](measurements.md#m6d9a2c2-the-journal-that-waits)):
    from a step to the waiting tool's answer, a median of 0.6 ms, against 78 to 305 ms at the
    frame's end.
  - Left for later ([`debt.md`](debt.md)): the bound of a tool that waits in `slime-mcp`, a wait
    cancelled that frees its place in the same frame, untested, and the measure at rest, for
    M6d.9a2c4; `slime-app`'s tests of the channel, which fail now and then under a heavy load,
    before this milestone too.

### M6d.9a2c3 — Waits in uwui

- **Goal.** uwui keeps a wait on its elements across frames, at the cost of what changed.
- **Crates.** `uwui`.
- **Delivers.** A wait on a target's elements, a role, a name and a state, present or absent,
  checked at a frame's end on the elements that changed, through one reader of meaning for each
  target that the waits share; each wait keeping the elements that it matched; counters of the
  elements that the checks visit. No change on the wire.
- **Done when.** A still frame visits no element for the waits; a change visits the elements that
  changed, not the tree; an element removed, a dialog closed, ends a wait for its absence; CI is
  green.
- **Measured.** The counters, in a still frame and after a change.
- **Result.** Done on 2026-11-19, CI green on `8f9a0dec` ([ADR-0312](adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md)):
  - `uwui::agents::Waits`: a condition on a target's elements, a role, a text that the name holds,
    states that hold (`holding`) or not (`lacking`), present or absent; met at once, else checked
    after each of the target's frames (`Waits::check`); `cancel` and `clear`; another interface's
    waits refused while it holds some, `BUSY` past the interface's readers.
  - One reader for waits on each target with waits: it passes over marks of bounds and paths and
    a modal root's whole changes, and takes each element removed or moved away; each wait keeps
    the elements that it matched; a check reads an element's role, name and states without making
    its meaning; `WaitCheck::visited` counts what it read. A summary's states come from
    `agents::State`. A screen reader's changes are unchanged.
  - Tested: a still frame reads nothing, a change what changed, a scroll, a resize, a root removed
    below others and a panel raised nothing; an element removed, a box hidden, a dialog closed, a
    root moved away end a wait for an absence; states, a popup, a final sigma as
    `interface/elements` finds it; bounds passed; order; waits held through random changes answer
    as `interface/elements` does. 30 mutations, each failing a test.
  - A fresh agent attacked the design first: looking up every element kept after each change, and
    marks of bounds and paths, made a hover or a scroll read the tree; a whole meaning cloned a
    field's text at each key. The closing review found documents that said the reader took less
    than it does, a name filter apart from `interface/elements`'s, `holding` untested, an oracle
    that shared the code it checked, and a `Waits` that could not be let go; a second review, a
    debt missing from M6d.9a2c4's card and orders untested. All fixed.
  - Measured ([`measurements.md`](measurements.md#m6d9a2c3-waits-in-uwui)): on the editor's
    hierarchy, 0 elements read in a still frame, 2 after a pointer's move or a rename, 15 after a
    scroll by a row, which `--counters` checks.
  - Left for later ([`debt.md`](debt.md)): the waits on elements, which their host lets go itself,
    for M6d.9a2c4.

### M6d.9a2c4a — The library that waits on the interface

M6d.9a2c4, "The interface that waits", is cut in two
([ADR-0314](adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)).

- **Goal.** An agent waits, through uwui's MCP library, for a change of an interface.
- **Crates.** `uwui-agent`, `uwui`, `uwui-mcp`, `slime-mcp`.
- **Delivers.** `interface/wait`, `interface` 4, its kept copy; uwui's answers to it, `after` as
  the elements seen; `uwui-mcp`'s tool waiting under 60 s, giving `after`; the in-memory program of
  `uwui-mcp`'s tests holding a request in flight, and cancelling it.
- **Debt settled.** The bound of a tool that waits in `slime-mcp`, moved into `uwui-mcp` for both
  tools ([`debt.md`](debt.md)).
- **Done when.** An agent waits through the tool for a list to choose from to close, on an
  interface in memory, seen once; a role or a state unknown is refused; CI is green, Windows
  included.
- **Measured.** The counters of the waits' checks on the editor's hierarchy, as before.
- **Result.** Done on 2026-11-19, CI green on `b60b12c1` ([ADR-0314](adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md)):
  - `interface/wait`, `interface` 4 and its kept copy: a target, a role, a name, states held and
    lacking, `absent`, `after`, a page; `Reply::Waited` gives the elements not seen, `after` and
    `more`. Unknown roles and states, `GenericContainer`, a state held and lacking, a target that
    the interface does not have and more than 1,000 elements to see are refused.
  - uwui: `agents::wait` and `agents::met` answer it from a host's `Waits`; `after` is a handle
    bound to its process, interface and condition, holding the numbers of the elements seen and
    their sum, counted in the page's bytes. A wait or a check while its target holds a change not
    yet framed reads nothing until the check after that frame.
  - `uwui-mcp`: `wait_for_elements`, 1 to 50 s; `waited` and `MOST_WAIT`, the bound of every tool
    that waits, which `editor_journal` takes; its program in memory holds waits in flight, frames
    its targets after each request and takes cancels through the core; its test session keeps
    answers that come out of order.
  - Tested: seen once, for a list to choose from closed, in uwui and through the tool; an element
    seen that matched again, one not given that started matching, a wait walked late, a page past,
    a handle of another condition, sum, interface or size; a bound passed and an agent's cancel
    each let the program's wait go. 36 mutations, each failing a test.
  - A fresh agent attacked the design first: a handle unbound to its condition and unbounded, a
    wait of 0 s that a held request cannot answer, a deferral that left the first answer out, a
    `BUSY` that leaked a wait, a test session that dropped answers, and a milestone larger than a
    session, which the owner cut in two. The closing review found two paths untested, a deferred
    wait from `after` and the handle's binding, each proven by a mutation, and documents behind; a
    second review, the tool's stale branch untested and a target judged by its size alone. All
    fixed.
  - Measured: the counters of `editor.hierarchy.100k`'s waits as before.
  - Left for later ([`debt.md`](debt.md)): the engine's refusal of these waits, with the other
    host debts, for M6d.9a2c4b.

### M6d.9a2c4b — The engine that waits on the interface

- **Goal.** An agent waits for a change of the engine's interface.
- **Crates.** `slime-app`, `slime-channel`, `slime-mcp`; timed against M6d.7.
- **Delivers.** `slime-app` holding the interface's waits beside the journal's, within one count,
  checking them where its presentation frames the interface.
- **Debt settled.** A wait cancelled that frees its place untested; the journal's wait measured
  under a heavy load; the waits on elements, which their host lets go itself
  ([`debt.md`](debt.md)).
- **Done when.** A tool waits for the editor's dialog to close, seen once; a still frame's
  counters as before; a program at rest with a wait in flight runs no frame for 10 s; CI is green,
  closing M6d.9a2.
- **Measured.** From a change to the waiting tool's answer, on the editor; the journal's beside it,
  at rest; a still frame's counters.
- **Result.** Done on 2026-11-25, CI green on `86124cca` ([ADR-0316](adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)), closing M6d.9a2:
  - `slime-app`'s channel holds `interface/wait` in a `uwui::agents::Waits`, beside the journal's
    waits, neither of them running frames; it checks them after `extract`, and again after a drawn
    `render`, where an overlay frames its interface (`Presentation::ui` says so).
  - One count of 8 a connection for both kinds; a wait that would be held past it is `BUSY`,
    uwui's let go at once, and one met at once is answered, as ADR-0310 says; ADR-0316
    supersedes ADR-0314's count first. Cancels are answered at the frame's start, before the requests are
    taken; a wait cancelled later is answered `CANCELLED` when found met or asked again. A wait
    on a target other than the window's is refused. The run's end clears the waits, their
    readers with them, and drops their requests, answered "the game has stopped".
  - Tested: in `slime-app`, on a listener of the test's own, a dialog's presence and absence seen
    once, a change not framed read by no check, a cancel met in its frame, a cancel swept at
    the frame's start, uwui's wait let go with it, another target and no
    interface refused, both kinds in one count, a cancel and a new wait in one frame, a cancel not
    swept, the run's end; through the MCP server, the editor's *Open a level…* dialog waited for
    until it closes, seen once, a third wait held to its bound, and the editor at rest with an
    interface wait and a journal's in flight; *Hunna Wood*, paused, answers a wait for its world
    panel's closing from the check after the drawing. 16 mutations, each failing a test; the check
    after `extract`, and the windowed driver's call at the run's end, are untested, the first shown
    by the measure alone.
  - A fresh agent attacked the design first: a test seam that needed a new dependency, no test of
    the check after the drawing, a count that made a wait met at once `BUSY`, a message of the
    run's end of its own, a wait cancelled in its frame answered with what it found, and documents
    behind. All settled before the closing review, which found a cancel's release in uwui
    untested, the two calls above unrecorded, uwui's rustdoc on counting and documents behind;
    all fixed.
  - Measured at rest ([`measurements.md`](measurements.md#m6d9a2c4b-the-engine-that-waits-on-the-interface)):
    from a press to the waiting tool's answer on the editor, a median of 0.71 to 0.81 ms, against
    6.4 to 6.6 ms checked after the drawing alone; the journal's wait beside it, 0.67 to 0.75 ms;
    the counters of `editor.hierarchy.100k`'s waits as before.
  - Left for later ([`debt.md`](debt.md)): the waits that a host keeps past a panicked run, uwui
    telling no target closed, and the two calls untested, for uwui's first stage.

### M6d.9a3a1 — Secrets, and what a person types

M6d.9a3a, "Attaching, and the person's consent", is cut in two
([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)).

- **Goal.** A secret field that no agent, capture or clipboard reads; what a person types kept as
  the program changes the interface under it.
- **Crates.** `uwui`, `uwui-accesskit`, `uwui-agent`, `uwui-mcp`, `slime-app`, `slime-editor`.
- **Delivers.** `Element::secret_field`, drawn masked, one mask's character for each character
  typed, the caret and the selection on the mask; given to screen readers as `PasswordInput`, its
  value the mask and no runs; given to agents by its role, without a value, an agent's setting of
  it refused; nothing copied or cut, no undo, nothing for the host's questions; the interface
  family's new version naming its role, with its kept copy. The engine's log of platform events
  without a key's or an input method's text; uwui's screen readers' log without a value. A field
  removed, or made another kind under its key, while it holds what the person typed, gives the
  program that text as committed. The editor's hierarchy keeps a rename on its entity: its text
  and focus come back in the entity's new row.
- **Debt settled.** uwui has no secret text; a field removed loses what the person typed, but for
  a kept field given another text ([`debt.md`](debt.md)).
- **Done when.** An agent reads no secret field's text, nor sees it in a capture, and cannot set
  it; a screen reader reads its role and its mask; copy and cut give nothing; an entity added
  above a row being renamed loses nothing typed, and the rename goes on; CI is green, Windows
  included.
- **Measured.** The counters of `editor.hierarchy.100k`, as before.
- **Result.** Done on 2026-12-12, CI green on `c8264dd0` ([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)):
  - `Element::secret_field` draws one `MASK` for each character, the caret and the selection
    mapped onto the mask, a word its whole text; it copies, cuts and undoes nothing, answers the
    host's questions with nothing, and reads to screen readers as `PasswordInput`, its value the
    mask, without runs or a selection to set; agents read its role and name alone and cannot set
    it, the interface's family 5. The engine's log of platform events writes no typed text, Space
    included, and uwui-accesskit's no value set.
  - A field removed, or made another kind, commits what the person typed; `Ui::restore_typed`
    gives it to another field. The editor's hierarchy keeps a rename on its entity as rows move
    under it, and ends one out of sight as the focus goes elsewhere, with what was typed.
  - Tested: the mask through keys, words, the pointer, a composition whose cursor falls inside a
    character, a field turned secret and back; copy, cut, undo and the host's questions; the role
    and the mask through AccessKit; agents refused; the log; the commit of a field removed, made
    another kind or in a box that goes; the rename moved, hidden by a search, given up by Escape;
    the `interface` example's secret field read through the MCP server in a headless Weston. 16
    mutations each failing a test; two more, the cursor moved to a character's start and the
    mask's count that slices nothing, fail none alone, each keeping a secret out of a panic
    without the other. That no capture shows the secret rests on the display list, which holds
    the mask alone.
  - The closing review found rustdoc failing CI, a panic on such a cursor that carried the secret
    into the log, Space named in the log, a rename out of sight that took the focus back, an undo
    lost on a field made plain, and documents behind. All fixed.
  - Measured ([`measurements.md`](measurements.md#m6d9a3a1-secrets-and-what-a-person-types)): the
    counters of `editor.hierarchy.100k` as before.
  - Left for later ([`debt.md`](debt.md)): a secret's memory, input methods told its purpose and
    screen readers following its caret, for uwui's first stage; a kept field given another text,
    and the rename's frame of the old name, for E1.

### M6d.9a3a2a — The windowed checks in Yuna

M6d.9a3a2, "Attaching, and the person's consent", is cut in five, its questions decided by the owner
([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

- **Goal.** The checks that ran in a headless Weston run in a headless Yuna, whose seat takes a
  person's keys and pointer.
- **Crates.** None: `flake.nix`, `scripts/check.sh`, CI, and the tests that start a compositor.
- **Delivers.** Yuna pinned in `flake.nix`; `check.sh`'s windowed and game parts in Yuna; a
  way for a test to press keys and click there as a person; the documents that name Weston for
  these checks. The series of compositors stays as it is; the scripts that measure move at their
  next measure, against a new baseline.
- **Done when.** Every check that ran in Weston passes in Yuna, a test clicks the example's *Add*
  as a person; CI is green, its jobs within their time.
- **Measured.** CI's jobs' times, before and after.
- **Result.** Done on 2026-12-14.
  - `flake.nix` pins Yuna by its revision, built from its source on the shell's nixpkgs with its
    own rust-overlay, so that it raises its toolchain apart; Weston stays in the shell for the
    series and the measures.
  - `.github/actions/nix-shell` keeps Yuna's store path in GitHub's cache, keyed on `flake.nix`
    and `flake.lock`, its references fetched from nixpkgs' cache: the one cache of CI's but the
    zone's ([ADR-0327](adr/0327-yunas-build-kept-in-cis-cache-an-exception-to-adr-0228.md)).
    Every Linux job of CI and of the series enters the shell through it.
  - `scripts/check.sh` starts `yuna --headless --agent-seat` where it started Weston, in the
    windowed and game parts. `rest`, in a Yuna of its own, hovers, clicks the field, types `s` and
    `a` and clicks *Add* through the seat's virtual pointer and keyboard, served by
    `scripts/compositor-input.py`, which speaks Yuna's protocols as sway's; its window's origin is
    found by the bar's tests' probe, Yuna laying a first window in a column at the left.
  - The lifecycle test's `resized`, `resized-while-submitting` and `oversize` run in a Yuna whose
    windows float (`--floating`): once the child's window opens, the test turns the output's scale
    from 1 to 2 through `yuna msg`, as Weston at scale 2 told its scale after the first frame, and
    checks that the first frame was drawn at 1. `drive`'s game minimized rests in Yuna, which
    minimises a window that its client asks to hide. Both waited for Yuna to learn them, the
    owner's choice of 2026-12-12.
  - Measured ([`measurements.md`](measurements.md#m6d9a3a2a-the-windowed-checks-in-yuna)): CI's
    jobs before and after, each within its 20 minutes, and what Yuna's build costs them.
  - Left for later ([`debt.md`](debt.md)): the measures' scripts still start Weston and sway, to
    move at their next measure; Yuna is not a compositor of the series.

### M6d.9a3a2b — The channel's transport in uwui

- **Goal.** One transport for the channel, in a crate of uwui's, on Unix sockets and Windows' named
  pipes; nothing else changes.
- **Crates.** `uwui-channel` (new), `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`.
- **Delivers.** Both ends, generic over the families that a host serves: the listener, its bounds
  and threads, the folder of the user's own, the peer's user and process from the system, a socket
  left behind told by its lock; the tool's finding and client. `slime-channel` on it, its TCP gone;
  a program started by a tool reached through its socket or pipe, its token kept in its
  environment. The transport relicensed under MIT OR Apache-2.0.
- **Done when.** Every session test passes on it, a peer of another user refused, on Linux and in
  CI on Windows.
- **Measured.** `slime-mcp`'s answer, as before.
- **Result.** Done on 2026-12-14.
  - `uwui-channel` holds the listener, the client, `launch`, the token and the session's bounds,
    moved from `slime-channel`, generic over `Families`, the families that a host serves and how
    their messages read into its types; `slime-channel` keeps the engine's families, `Engine`, and
    names uwui's types for them. The listener's tests moved with it, on a family of the tests' own.
  - On Linux, a socket in `$XDG_RUNTIME_DIR/uwui-agents`, mode 0700, which the channel refuses
    unless it is the user's alone; the socket, of mode 0600, named after the program and its
    process, a process's later listeners numbered; its lock, which `find` tries, removing a socket
    whose lock is free. On Windows, a pipe named after the user's identifier, the program and its
    process, open to the user alone, its first instance claimed, read and written overlapped so
    that a read and a write go at once. The peer's user from the system on both ends: a listener
    closes another user's process before its hello, a tool refuses another user's program before
    it sends the token.
  - The token is given in `UWUI_AGENT_TOKEN` and the address announced after
    `uwui-agent-channel `, uwui's names, which `SLIME_DEV_TOKEN` and `slime-dev-channel` were.
  - macOS waits for M6d.7d and its job of CI, the owner's choice of 2026-12-14: the channel
    neither listens nor connects there ([`debt.md`](debt.md)).
  - Tested: every session test of the listener and the client, moved, on both systems; another
    user's process closed before its hello, and another user's program refused by its tool, each
    through a user given in place of the system's; a socket left behind found and removed, a lock
    that its path no longer names, the folder's refusals, several listeners of one process, the
    listener's drop; `slime-app`'s, `slime-mcp`'s and the editor's tests through the new transport.
    The closing review's findings are answered (`.delegation/m6d9a3a2b-review-1/`).
  - Measured ([`measurements.md`](measurements.md#m6d9a3a2b-the-channels-transport-in-uwui)):
    `slime-mcp`'s answer before and after, on the Steam Deck under the load of other work, every
    pass marked so; the channel's own answer, some 20 µs sooner on a socket than on TCP.
  - CI green on `a0c4b8e6`, every job within its 20 minutes.
  - Left for later: a socket whose program was killed stays until a tool's `find` removes it;
    `uwui-channel`'s listener keeps the bounds until a second carrier, as `slime-channel`'s did
    ([`debt.md`](debt.md)).

### M6d.9a3a2c1 — Consent in the core

- **Goal.** A program asks the person before an agent drives it, out of every agent's reach.
- **Crates.** `uwui-agent`, `uwui`, `slime-channel`.
- **Delivers.** The ask as an outcome of the core's session; `Author`; the origin of each of uwui's
  actions; the person's root, which no agent lists, waits on, captures or acts on, by an element or
  the focus; the prompt, *Allow this time*, *Always allow this agent*, *Refuse*, no button focused
  at first, none acting in its first half second; the mark, *Detach* and *Forget this agent*; a
  refusal kept for the run.
- **Done when.** Without a window: a person's pointer answers the prompt; an agent's element
  action, `Accept`, command, key or wait does not; CI is green.
- **Result.** Done on 2026-12-14.
  - `uwui-agent` judges each hello by the program's *door* (`Door`), given what its secret
    proves (`Proof`): the token welcomes it, and a *grant* where the door asks; an agent and client
    refused in this run are refused, by their names; any other is refused by a door that asks no
    one, `Door::closed`, or asked: `FromTool::Ask`, the session answering any request `INVALID`
    until `ProgramSession::allow`, this time or always, the welcome giving the grant
    (`Welcome::grant`, an optional field, the core at version 2), or `ProgramSession::refuse_asked`,
    kept by the door for the run. `Author` names the person or an `Agent`, with its client, the
    executable that the system names and its session.
  - Each of uwui's actions carries its origin (`Action::origin`), the person or an agent by its
    session, which `uwui::agents::answer` takes and `uwui-channel` numbers across the process
    (`Incoming::session`); what follows from an action keeps it, a picker's colour included, and
    what the person typed commits as the person's.
  - The *person's root* (`RootSettings::person`) stands above the program's roots, a modal one of
    the program's opened meanwhile waiting below it; no agent lists, finds, waits on, captures,
    styles or acts on it, takes the focus into it or out of it or acts through it, and an agent's
    acts on a target where a modal one stands are refused (`Ui::asks_person`). Its elements take
    no action in the half second after its first frame there, or after its window takes the focus,
    a press begun then acting at no release; a modal one gives no button the focus, and the
    person's Tab reaches the mark after the program's roots.
  - `uwui::agents::consent` holds the prompt (`Prompt`), a dialog to screen readers, and the mark
    (`Mark`), a status, each reading a person's press alone; names shown cut and cleaned of what
    controls lines and directions or shows nothing, an executable's path cut in its middle.
  - The listener keeps today's behaviour behind `Door::closed()`: listening for a tool that did not
    start the program, and the door that asks, come with M6d.9a3a2c2.
  - Tested without a window: a person's click answers the prompt half a second after its first
    frame, not before, nor after a rest, nor by a press begun too soon, nor just after its window's
    focus; an agent's press, focus, `Accept`, `Next`, `Cancel`, command, pixel, capture, style and
    wait do not, nor its press or `Accept` given to `Ui::act`; the program's roots below the
    prompt, one moved there too; the mark's names, numbers, buttons and target, and the person's
    focus on it kept; the door's token, grant, ask and refusal kept for the run; each session's
    number. An agent's keys, `play/press`, reach the game's input and never uwui's: the hosts
    refuse them while the prompt shows at M6d.9a3a2c2.
  - The closing review found the half second counted from a clock left behind at rest, a press
    begun in it acting, a grant welcomed by a closed door, an agent's colour reaching the program
    as the person's, the scene example deaf to agents' sliders, the mark left on its old target,
    an agent taking the person's focus from the mark, paths cut at their end, the prompt silent to
    screen readers, guards no test held, and documents behind. All fixed; a check of the fixes
    found agents shut out of a window by the person's Tab onto the mark, a prompt moved to another
    target acting at once, invisible characters left in names, and guards still untested, fixed
    in turn (`.delegation/m6d9a3a2c1-review-1/`, `.delegation/m6d9a3a2c1-review-1-check/`).
  - Nothing measured: without a person's root, each check is one test of an empty list.
  - CI green on `ae0db14f`, every job within its 20 minutes, the longest `windows (tests)`'s
    16.4; on the branch, `slime-app`'s channel test of a page that waits lost its game once, the
    known failure under load, and passed when run again.
  - Left for later ([`debt.md`](debt.md)): what a host captures or injects, a sign of the half
    second, and a wait's cost while the mark shows, with M6d.9a3a2c2.

### M6d.9a3a2c2a — Attaching to the engine's programs

M6d.9a3a2c2, "Attaching, end to end", is cut in two
([ADR-0333](adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)).

- **Goal.** An agent attaches to an engine's program already running, as the person consents.
- **Crates.** `uwui`, `uwui-agent`, `uwui-channel`, `slime-channel`, `slime-app`, `slime-editor`,
  `slime-mcp`.
- **Delivers.** Listening turned on by `UWUI_AGENTS=listen` or the program's command; the door
  that asks, one prompt at a time within the listener's bounds; grants kept, hashed; the prompt
  and the mark in the engine's host, the person's actions the host's, the half second shown; an
  agent's keys and captures refused while the prompt shows; the played game's mark; the editor's
  operation; `slime-mcp` listing programs and attaching, reconnecting by itself only to what it
  started.
- **Done when.** A named agent attaches to the `interface` example already running in a headless
  Yuna, after the person's *Allow this time*, by the keys through Yuna's seat (the owner's choice
  of 2026-12-14: no test can place the prompt's buttons, which no agent reads), and drives it; one without consent is refused; an
  attached agent's `Accept` leaves the prompt as it is; a grant lets an agent in again in a new
  run; CI is green.
- **Measured.** `interface/wait` with the mark shown, against without.
- **Result.** Done on 2026-12-14, CI green on `ccbb998c` ([ADR-0333](adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)):
  - `uwui-channel`'s listener takes an optional token, a door and the person's grants: a hello
    without the token or a grant waits, keeping its place among those that wait and those served,
    while the program asks the person about the oldest (`Listener::asked`), one at a time; the
    person allows it this time or always (`Listener::allow`), or refuses it for the run
    (`Listener::refuse`), its other hellos that wait with it; a hello whose tool leaves takes its
    question away; a detach stops the agent's requests at once. *Always* draws a grant,
    which the program keeps hashed by BLAKE3 with the executable that the system named, in a KDL
    document of its state (`Grants`), and the tool whole (`Keys`). `Listener::attached` names the
    agents for the mark, but the tool that started the program driving it for the person;
    `detach` and `forget` are the mark's. A grant lets no agent in while the program shows no
    mark (`Listener::set_marked`): its hello waits, and is welcomed once the mark shows. Each
    change of the grants reads their document again under its lock, so that two runs never undo
    each other's. `Client::attach` attaches with a grant or none.
  - The engine's host listens as `UWUI_AGENTS=listen` or `Context::listen_for_agents` asks, the
    editor's `file.listen_for_agents` among them; it shows the prompt and the mark on the
    presentation's interface, gives the listener the person's answers, which uwui keeps from the
    program (`Ui::take_person_actions`), asks for the person's attention, and refuses an agent's
    keys and captures while the prompt shows. A run without a window asks no one. The prompt's
    buttons go *Refuse*, *Allow this time*, *Always allow this agent*, disabled during its half
    second, `Ui::next_frame_due` asking for the frame that enables them; *Always* is offered only
    where the system names the executable. No agent runs the editor's operation that listens.
  - `slime-mcp`'s `list_programs` and `attach_program`; `stop_game` detaches; the server never
    attaches again by itself, and keeps its agents' grants.
  - Tested: the listener's asks, answers, grants, refusals for the run, one question at a time, a
    tool that leaves, the bounds, the mark's list; the grants' documents, their hash, executable,
    later version and bounds, two runs sharing them; the engine's prompt and mark answered through
    the host's events, an agent's key, capture and `Accept` refused meanwhile; the run without a
    window, and a grant held until the mark shows; listening turned on while the program runs;
    `launch` keeping listening from the program it starts; the editor's operation refused to
    agents. The card, by
    `slime-mcp`'s `attach` test in a headless Yuna: the person allows an agent, refuses a second
    while the first one's `accept` leaves the prompt as it is, and grants the first always, which
    lets it in again once the example runs again; once the example ends, the server attaches to
    nothing by itself. The person answers there by the seat's keys ([`debt.md`](debt.md)).
  - The closing review found the ADRs' index without ADR-0333, a detach that let the agent's
    queued requests run, a forgotten grant written back by another run, a granted agent let in
    unmarked before the first frame or without an interface, the editor's listening open to
    agents, and tests missing for six protections. All fixed; a check of the fixes found a
    listener that welcomed grants before its host said that its mark showed, a waiting grant let
    in after listening was turned off, and tests that failed only by hanging, fixed in turn
    (`.delegation/m6d9a3a2c2a-review-1/`, `.delegation/m6d9a3a2c2a-review-1-check/`).
  - Measured ([`measurements.md`](measurements.md#m6d9a3a2c2a-attaching-to-the-engines-programs)):
    a wait's check after a scroll, 16 elements read, costs 3.1 µs with the mark shown, 2.9 µs
    without; after a pointer's move, the same.
  - CI green on `ccbb998c`, every job within its 20 minutes, the longest `check (headless)`'s
    15.3; on the branch, `windows (tests)` held a pipe open after a detach and `check (windowed)`
    typed before the prompt showed, both fixed
    ([`measurements.md`](measurements.md#m6d9a3a2c2a-attaching-to-the-engines-programs)).
  - Left for later ([`debt.md`](debt.md)): the mark in a capture of the engine's whole window,
    uwui's desktop host and a click through a compositor, at M6d.9a3a2c2b; a cancelled
    `attach_program` whose prompt stays up, and `uwui-channel`'s own writer and reader of
    versions, at uwui's first stage.

### M6d.9a3a2c2b — uwui's desktop host serves agents

- **Goal.** A program on uwui alone serves agents, as the person consents.
- **Crates.** `uwui`, `uwui-desktop`, `slime-app`.
- **Delivers.** `uwui-desktop` serving the interface's family through `uwui-channel`, behind its
  feature `agents`, its waits kept, captures refused; the prompt and the mark in its look; the
  `application` example's button that turns listening on; the person's roots drawn in a pass of
  their own in both hosts, after the image that an agent captures.
- **Done when.** An agent attaches to the `application` example after a person's click, in a
  headless Yuna, and a click injected on Windows' CI answers too; a capture of the engine's window
  leaves the mark out; CI is green.
- **Result.** Done on 2026-12-24 ([ADR-0336](adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)):
  - `Ui::frame` gives a window's list without the person's roots, `Ui::person_frame` theirs, which
    both hosts draw in a pass of their own over the image, once the captures that wait read it,
    within the window's rounded shape. An agent's capture of the engine's window holds neither the
    prompt nor the mark.
  - `uwui::agents::consent::Person` shows the prompt and the marks for either host, and gives what
    the person decided as `uwui_agent::Decision`, which `Listener::decide` takes: `slime-app`'s own
    copy of it is gone. The prompt opens on the window used last, and a mark stands on each window.
    Both take eight colors of their own, tokens that the editor's look gives, with fallbacks legible
    alone; a program's rules give them their fonts and nothing else.
  - `uwui-desktop`, built with its feature `agents`, off by default, listens on
    `UWUI_AGENTS=listen` or `Windows::listen_for_agents`, answers the interface's family
    (`uwui_channel::Interface`), holds its waits, keeps the person's grants beside its crash
    directory, refuses captures, and refuses acts on every window while the prompt shows. The
    `application` example's *Agents* turns it on.
  - Two defects found and fixed: a program's rule that names a state, `hover` say, repainted the
    prompt's buttons; and the prompt never dimmed what lay below it, though the look asked for it.
  - The closing review found no way for an agent to answer, read or pass the prompt, and defects
    fixed since: a program's ordinary rules still painted the prompt and the mark, or left them
    without words; a small window cut *Refuse* before *Allow this time*; an agent's press of
    *Agents* reopened the door that the person closed; requests that a turn left waited on a hidden
    window; and, older, the engine let an agent minimize the window that asks.
  - Tested: the two lists, the prompt and the mark under a program's rules, their
    contrast, small windows, what the prompt dims, the host's decisions, in `uwui`; a canvas kept
    within a window that another drew, in `uwui-render`; the mark in the image that the engine's
    frame renders, in `slime-app`; `uwui-desktop`'s channel attached, refused while the prompt
    shows, waiting, bounded, cancelled, a grant kept out unmarked, its window closed. The card, by
    `uwui-desktop`'s `rest` test in a headless Yuna and its `windows` test on Windows' CI: *Agents*
    clicked, a tool attached by a click on *Allow this time*, its press of *Agents* without effect,
    *Add* pressed, a wait answered, a capture refused, *Detach* clicked, at rest with the mark shown under Yuna; and by
    `slime-mcp`'s `attach` test, two captures of the engine's window alike under two marks.
  - Left for later ([`debt.md`](debt.md)): captures of an application on uwui alone, a tool that
    starts one, and a test that reads the prompt's pixels there, at uwui's first stage.
  - CI green at its first try on `25dbdbf5`, the fixes in: its times in
    [`measurements.md`](measurements.md#m6d9a3a2c2b-uwuis-desktop-host-serving-agents).

### M6d.9a3a2d — The author kept

- **Goal.** The agent named in what it changes.
- **Crates.** `slime-channel`, `slime-app`, `slime-editor`.
- **Delivers.** The author and time of each step of the editor, undo and redo included, in its
  history and its journal, version 2; a journal of version 1 read with its authors unknown, its
  version line written again on recovery; the history panel showing the author; the engine's log
  of an agent's changes to a world and acts on an interface, with its agent.
- **Done when.** An agent's step shows its author in the history and the journal, kept through a
  recovery; a journal of version 1 is read; CI is green.
- **Result.** Done on 2026-12-24 ([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)):
  - Each step of the editor has the signature of who made it and of who last undid it or did it
    again. An agent signs whichever way it acts: a request, a value set, an act on the editor's
    interface, an operation that the window runs later, a paste.
  - The journal, version 2, holds the signatures; one of version 1 is recovered of unknown authors,
    and goes on as version 2, its entries as they were.
  - The history panel names agents alone; `editing/history` and `slime-mcp`'s `editor_history` give
    every author and time.
  - The log says what an agent changed, never a value nor a text.
  - Tested: a journal of version 1, with and without its version's line, recovered, gone on with and
    recovered again; one that cannot be written again, kept byte for byte; one with a rewrite
    interrupted beside it; one of each version cut at every byte after its first step, refused as it
    was or recovered without a wrong author; three authors in one frame; two pastes at once; the
    panel's rows, as shown and as heard. The card, by `slime-mcp`'s `edit` test, through two
    recoveries, and by its `edit_window` test in a headless Yuna, through the editor's interface.
  - Fixed on the way, older: a file let go (`HeldFile`) stayed held while another thread started a
    program; a refused command of a panel was logged with its value.
  - The closing review and the check of its fixes found no journal lost and no agent's step signed
    as the person's. They found an agent named by a blank sign shown as the person, a step's name
    that forged an author in `editor_history`, a command's name, any text, in the log, a journal
    that a full disk kept from its version 2 told as one to discard, a step's name that pushed its
    author out of the panel, and eleven behaviours that no test held. All fixed, each behaviour's
    test seen to fail without it (`.delegation/m6d9a3a2d-closing-review/`,
    `.delegation/m6d9a3a2d-fixes-check/`).
  - Left for later ([`debt.md`](debt.md)): the history panel builds every row, three elements for an
    agent's step; an agent's many changes push the rest out of the log that the tools read.

### M6d.9a3b — Rights, and previews before applying

Each agent's rights, and a change seen before it is applied. Cut in three on 2026-12-24
([ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)), each part of use alone, in its session.

### M6d.9a3b1 — An agent looks or acts

- **Goal.** What each agent may ask, checked by the program.
- **Crates.** `uwui-agent`, `uwui-channel`, `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`.
- **Delivers.** Three levels, *look*, *act* and *everything*, which each request of each family asks
  one of; the listener refusing one past its session's, at once when the person lowers it; the
  widest kept to the tool that started the program, commands by name with it, until M6d.9b
  ([ADR-0293](adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md));
  passes drawn from the token, one for the tool that drives a program for the person, which
  `uwui_channel::Incoming` says, one for the agent that an editor lets into the game that it plays.
  Nothing changes on screen: an agent that the person lets in acts.
- **Done when.** A request outside an agent's level is refused; an agent without the widest level
  sends no command by name; CI is green.
- **Result.** Done on 2026-12-24 ([ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md)):
  - Each request of each family asks a level, and the listener refuses one past its session's as
    the program would take it. An agent that the person lets look alone stops at once, in all its
    sessions, for the rest of the run; `slime-app` lets go the edits, the steps and the keys that a
    session lowered or gone still holds.
  - The token draws passes: the editor's Play drives its game by the one for the person, which the
    mark leaves out and the log keeps at `DEBUG`, and an agent enters that game at the level that it
    has in the editor.
  - Tested: each request of the engine's families at each level, each action of the interface's, an
    agent lowered with requests queued or held, its return by the token, two agents' steps dropped
    and kept. The card, by `slime-mcp`'s `attach` test in a headless Yuna: a command by its name, a
    save and a minimize refused to an agent that the person let in.
  - The closing review found no way past a level. It found a run ended by a panic as an agent left
    with steps not run, an agent let in to look that the person could not let act, and nine
    behaviours that no test held: all fixed (`.delegation/m6d9a3b1-closing-review/`). Three older
    tests that failed now and then no longer do.
  - Left for later ([`debt.md`](debt.md)): a pass into the played game outlives a lowering in the
    editor, until M6d.9a3b2.
  - CI's times are in
    [`measurements.md`](measurements.md#m6d9a3b1-an-agent-looks-or-acts).

### M6d.9a3b2 — The person's choice

- **Goal.** The person chooses what an agent may do, and changes it at any time.
- **Crates.** `uwui`, `uwui-agent`, `uwui-channel`, `slime-app`, `uwui-desktop`, `slime-mcp`.
- **Delivers.** The prompt's row of two choices, *Look*, chosen beforehand, and *Act*, its three
  buttons unchanged, *Refuse* still first in the order of Tab; in the mark, each agent's level and
  a button that changes it at once, *Let it act* or *Only look*, and *asked to act* beside an agent
  refused for its level, no dialog opening; the level kept with the grant by *Always*, the grants'
  document at version 2, one of version 1 read; the tool told its level as it attaches.
  Lowering an agent in an editor lowers it in the game that the editor plays, and a pass into that
  game holds for the names of the agent that asked for it alone ([`debt.md`](debt.md)).
- **Settled at its start**, by the owner: a grant of version 1 lets its agent look; a level that a
  later version wrote reads as *Look*, its word kept; an agent that the person detached comes back
  by no secret in that run; *Let it act* lasts for the session, *Only look* is kept with the grant;
  the pause or the speed that an agent set stays as it is lowered.
- **Collides with.** M6d.7d2: `crates/uwui-desktop/tests/macos.rs` clicks the prompt's *Allow this
  time* by its place in the tree.
- **Done when.** An agent let in to look changes nothing until the person lets it act from the mark,
  in a headless Yuna; a grant given with a level gives it back in the next run; CI is green.
- **Result.** Done on 2026-12-25
  ([ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)):
  - The prompt asks what the agent may do, *Look*, chosen beforehand, or *Act*; the mark shows each
    agent's level by the same two choices, in place of the button planned, whose second click would
    have given the right back, and says *asked to act*.
  - Beyond the card, `slime-channel` and `slime-editor`: what the person takes away from an agent in
    an editor, the editor takes away in the game that it plays (`play/limit_agent`).
  - The card, by `slime-mcp`'s `attach` test in a headless Yuna, the person's clicks and keys
    through the seat: an agent let in to look, refused without a prompt, acts once *Act* is clicked
    in the mark; a grant gives *Act* back in the next run; an agent lowered in the editor is refused
    by the game that it plays, a check seen to fail without the link.
  - The closing review found that a new grant revived those before it, that *asked to act* could
    slide *Act* under a click for *Detach*, that a double click on *Detach* reached the next agent,
    that a newcomer refused in the editor took the first out of the game, and rules that no test
    held: settled, each with its test.
  - How long CI's jobs took is in
    [`measurements.md`](measurements.md#m6d9a3b2-the-persons-choice).
  - Left for later ([`debt.md`](debt.md)): two runs of one program share their grants' file, not a
    lowering made meanwhile.

### M6d.9a3b3 — Previews in the editor

- **Goal.** A change that an agent proposes, seen before it is applied.
- **Crates.** `slime-channel`, `slime-editor`, `slime-mcp`.
- **Delivers.** A step proposed by an agent, of the level *look* too: checked as a step is, shown in
  the scene, applied or refused by the person, and nothing of the level, the history, the journal
  nor the played game changed until then; the agent told what became of it; the step applied signed
  by the agent.
- **Settled at its start**, by the owner: a bar at the foot of the viewports, which the agent's tile
  joins later ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md));
  a proposal follows the level, tried again on it as it is, and the person's work never waits for
  it; kept whole or refused; the zone that no agent presses in uwui, the rest in the editor.
- **Done when.** A step proposed changes nothing until applied; CI is green, closing M6d.9a.
- **Result.** Done on 2026-12-25
  ([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)):
  - `editing/propose` and `editing/proposal`, tools `propose_step` and `read_proposal`, of the level
    *look*: the step is tried on a copy of the level's world, which the viewports draw when the
    person asks to see it. Kept, it is a step signed by the agent.
  - The bar says who proposes, what the editor counts and its first changes, never the agent's words
    alone; *Now* and *Proposed* compare the two, what it touches boxed in pink; *Keep* comes once the
    viewports drew it, and waits half a second after what it would do changed.
  - Beyond the card, `uwui` (`Element::guarded`), `slime-world` and `slime-reflect` (`World::copy`),
    `slime-app` (`Simulation::sessions`).
  - The card, by `slime-mcp`'s `attach` test in a headless Yuna, the person's clicks through the
    seat: an agent lowered to *look* proposes; the level and the game played stay as they were; its
    own press on the bar is refused; the person shows the proposal and keeps it; the step is the
    agent's, and the game played gets it.
  - The closing review found, and the milestone settled: a press or a key held kept what the person
    had not seen; what a deletion took could change unsaid; an agent that only looks held up those
    that act, and could keep *Refuse* out of reach by proposing again and again; the bar covered what
    it showed, and took the foot of the viewports from the pointer. A second look found, settled too:
    another agent at work beside a proposal could keep it from ever being kept; a second Enter in the
    palette, or a click that closed a menu, kept one; the agent's texts could end their quotes.
  - What it costs is in [`measurements.md`](measurements.md#m6d9a3b3-what-a-proposal-costs).
  - Left for later ([`debt.md`](debt.md)): ticking some of the changes, the border dragged between
    the two sides, a copy of the whole world at each change while the person looks.

### M6d.9b — Actions declared once

Cut in two
([ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)):
[M6d.9b1](#m6d9b1--the-declaration-and-the-editor-its-first-client), then
[M6d.9b2](#m6d9b2--agents-run-the-declared-actions). The card of the whole:

- **Goal.** An application declares its actions once, in uwui's core, for its shortcuts, palette,
  menus and agents, and the editor's operations are the declaration's first client
  ([ADR-0293](adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)).
- **Crates.** `uwui`; uwui's core for agents; `slime-editor`.
- **Delivers.** Actions declared once in `uwui`, in every build: a name, typed parameters, a
  description, a permission, a family, and whether it can be undone. Shortcuts' tables, the palette
  of commands, menus and agents read it; `ActionKind::Command(String)` and `PaletteCommand` give way
  to it; a command that names no declared action refused. The program runs each action, told who ran
  it; uwui's interface of undo, which the program fills, the editor's journal behind it. The
  declaration checked on paper against Android's AppFunctions, Apple's App Intents and Windows'
  registry of agents, so that an adapter never changes it
  ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)). The editor's operations
  declared: what each changes becomes its permission and family, its parameters typed, and whether it
  works in the window alone.
- **Done when.** The comparison with the three systems is written in the declaration's ADR; every
  operation of the editor is declared, reached by its shortcuts and palette through the
  declaration, and an agent runs each one without a window through the MCP server, but those that
  work in the window alone, refused saying so, and undoes it as a person would; an agent's command that names no declared action is refused; CI is green.
- **How to test.** `cargo test -p slime-editor`; the MCP server's session tests.
- **Measured.** The MCP server's start with the editor's actions declared.

#### M6d.9b1 — The declaration, and the editor its first client

- **Goal.** What a person runs, by a key, the palette, a menu or a button, is declared once.
- **Crates.** `uwui`; `slime-editor`, `slime-devui`, the examples.
- **Delivers.** `uwui::declaration`; what runs an action of the person's alone guarded from agents;
  the comparison with the three systems; the editor's operations one enum, declared, their
  parameters typed; a command that names no declared action refused, an agent's too.
- **Done when.** Every operation of the editor is declared and reached by its shortcuts and palette
  through the declaration; an agent runs nothing of the person's alone, nor has the person's next key
  run it; CI is green.
- **How to test.** `cargo test -p uwui --features agents,editor-look`; `cargo test -p slime-editor`.
- **Result.** Done on 2026-12-25
  ([ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)):
  - Every operation of the editor is one variant of an enum, declared from one table and matched
    whole. The dev overlay and the examples declare theirs.
  - The design was attacked before it was finished. Found then: an agent could give a person's button
    the focus, or find its action in the palette, and the person's next Enter ran it. Such an element
    is guarded now, and the palette that an agent had a hand in gives nothing of the person's.
  - The closing review found the same Enter reached another way: a row that an agent focused, then
    searched under. The focus keeps who gave it now, through layers too; the editor's menus, dialog and
    renames that an agent asks for leave the person's focus where it is.
  - A shortcut pressed while agents' mark holds the focus reaches the program; it was lost before.

#### M6d.9b2 — Agents run the declared actions

- **Goal.** An agent lists the actions that a program declares, and runs them by their names.
- **Crates.** uwui's core for agents; `slime-channel`, `slime-app`, `slime-editor`, `slime-mcp`.
- **Delivers.** A family of agents' that lists and runs the declared actions, in place of the editing
  family's operations and of the interface family's command; which builds serve it.
- **To settle.** Which shipped builds answer it: the owner's. A run's reply: done, with the label and
  the author of the step that an undo took back; or handed to the program, its outcome not known, for a
  program that takes its actions from the queue.
- **To keep.** The person's alone refused by its name, whatever the agent's level; why an action cannot
  run now told in the refusal; a request that changes something counted so wherever `slime-app` sorts
  them; no argument in a log.
- **Done when.** The rest of the card above holds.
- **Measured.** The MCP server's start, before and after.
- **Result.** Done on 2026-12-26
  ([ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)):
  - The family `actions`, version 1, lists and runs what a program declares, in the editor with and
    without its window, in games and in applications on uwui; `list_actions` and `run_action` are its
    tools. The two ways before it are gone.
  - A session test runs each of the editor's operations through the MCP server without a window, and
    undoes each one that makes a step; those of the window and the person's are refused, saying why.
  - The owner chose: each application says whether its shipped build answers agents; an agent that did
    not see the last change of the history or of the selection reads it again before it undoes or
    changes them; the editor's layout reset and its sets of keys are the person's alone.
  - The design was attacked before it was finished. Found then: an agent could undo the person's step,
    paste over what they had copied, and read `done` for what had only begun.
  - The server starts as fast as before ([`measurements.md`](measurements.md#m6d9b2-the-declared-actions-as-tools)).
  - Left for later ([`debt.md`](debt.md)): an operation of the window tells no outcome.

### V1 — uwui's documents versioned

Not a milestone of agents': uwui's documents, on track A after M6d.9a2b2
([ADR-0286](adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md)).

- **Goal.** Every document of uwui carries its format's version, as dock layouts do, before the
  theme Pro and uwui's first stage write theirs.
- **Crates.** `uwui`'s readers of themes, style sheets and tables of shortcuts.
- **Delivers.** `version N` the first node of each; a document without it read as version 1; a
  later version refused with both versions named, a file that a program writes never written over
  then; a fixture of each version in the readers' tests; the documents' rustdoc and uwui's README
  updated.
- **Done when.** `scripts/check.sh` passes; each reader's tests read version 1 with and without its
  node, and refuse version 2.
- **Result.** Done on 2026-11-17, CI green on `e1667667`
  ([ADR-0286](adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md), made precise):
  - Themes, style sheets and tables of shortcuts start with `version 1`; without it, a document
    reads as version 1. `Theme::VERSION`, `StyleSheet::VERSION` and `Shortcuts::VERSION` give the
    version that uwui reads.
  - A later version is refused whole, whatever else its node holds, the error naming both versions
    and keeping the later one in `DocumentError::later`, even past `DocumentErrors::MOST`. No
    program writes these documents to a person's file yet; the field is what one will check.
  - One reader of the node serves the four formats, a dock's layout among them, which still requires
    it. A node `version` anywhere but first is refused, so no rule of a style sheet is named
    `version`, the owner's choice.
  - The repository's own documents write `version 1`.
  - Tested by `uwui`'s `src/versions_tests.rs`: version 1's fixtures, in `tests/versions`, read as
    `1.expected` records, the same with their node and without it, with CRLF too; version 2
    refused for each format, and for a layout; a later document in a stack, past the most errors
    kept; a version written wrongly or out of place, each at its line.
  - The closing review found a later version missed when its node held more than its number, two
    readers of the node, fixtures that recorded no meaning and a group of a style missing from one,
    and the rule named `version` decided without the owner; all settled.
  - Measured ([`measurements.md`](measurements.md#v1-uwuis-documents-versioned)): CI's jobs each
    within 20 minutes; reading the editor's default layout allocates once fewer.
  - Left for later ([`debt.md`](debt.md)): a later version told two ways, `ReadError::Later` for a
    layout and `DocumentError::later` for the others, settled with uwui's rule for errors.

### S1 — Saves migrated from layout 5

Not a milestone of uwui's: the engine's saves, on track A after V1
([ADR-0288](adr/0288-saves-migrated-from-their-layout-5-on.md)).

- **Goal.** A save of a layout from 5 up to the reader's own reads, each layout upgraded to the
  next in turn; the files that the engine, its tools and games keep for the user written one safe
  way ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
- **Cut in three** at its start, on 2026-11-18 ([ADR-0303](adr/0303-s1-cut-in-three-safe-files-the-editors-journal-saves-migrated.md)):
  safe files first, since the journal and the saves write through them; then the editor's journal;
  then the saves and the rule of a panic. S1 is done when S1c is.

### S1a — Safe files

- **Goal.** One crate of the engine holds how a file the user cannot recover is kept, and every
  such file is written through it.
- **Crates.** `slime-files`, new, on the standard library alone; its callers, `slime-cook`,
  `slime-app`, `slime-editor` and *Hunna Wood*; CI's workflows and `scripts/check.sh`.
- **Delivers.** The writer of a file whole or not at all, its directory synced where the system
  allows it, what Windows gives written in its rustdoc; `HeldFile`, its errors an enumeration,
  `set_aside` and the data and state directories, out of `slime-app`; the cooker, the editor and
  *Hunna Wood* writing through it, their copies and the editor's plain write of its keys gone.
  Beside them, from [`debt.md`](debt.md#left-by-the-review-of-the-architecture-before-m6d10): a
  `cargo tree` check that the engine's data layer and `slime-files` build without wgpu, winit or
  uwui; the cooked zone's key in CI taken from `cargo tree -p slime-cook`, written once.
- **Done when.** `scripts/check.sh` passes; no file of a user's is written but through
  `slime-files`; its tests write a file whole, leave nothing beside it after an error, and tell
  `HeldFile`'s errors apart.
- **Result.** Done on 2026-11-18:
  - `slime-files`, on the standard library alone: `write`, `HeldFile` and `HoldError`,
    `set_aside`, `data_directory` and `state_directory`; `slime-app` holds none of them now.
  - `write` syncs the file's directory after its rename, on Linux as POSIX asks, on Windows through
    a handle of the directory open for writing; its rustdoc says what each system promises.
    `WriteError` tells a file not written from one written whose directory could not be synced:
    the editor and *Hunna Wood* take the second as written and log it, the cooker refuses it.
  - The cooker, the editor and *Hunna Wood* write through it; the two copies of the writer and the
    editor's plain write of its keys are gone. A new journal's first entry is written whole; its
    later entries are appended, as a log is.
  - Directories are made one way, each synced into the one that holds it, by `write` and by
    `HeldFile::hold` alike.
  - Precision of [ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md),
    the owner's choice of 2026-11-18: `slime-files` writes its errors' `Display` and `Error` by
    hand, as `slime-reflect` and `uwui-kdl` do, since it depends on nothing; D1 consolidates it
    into the rule on errors.
  - `scripts/check.sh` checks with `cargo tree` that the data layer, `slime-files` to
    `slime-world`, builds without wgpu, winit or uwui; `scripts/cooked-zone-key.sh` alone says what
    CI's key of the cooked zone holds, the cooker's crates taken from its tree, `slime-tasks` and
    `slime-files` among them.
  - The closing review found the editor refusing its own level once a write succeeded but its
    directory's sync did not, `HeldFile::hold` making directories unsynced, the drift from ADR-0282,
    a new journal written outside `slime-files`, a debt item measured against the wrong budget, a
    measure that could not be run again, and smaller points; all settled.
  - Measured ([`measurements.md`](measurements.md#s1a-safe-files)), under load: the directory's
    sync adds about 2.3 ms to a write; to measure again at rest.
  - Left for later ([`debt.md`](debt.md)): a file written on a frame's thread, a save or the
    editor's level, its speeds and layout, which the sync makes longer.

### S1b — The editor's journal

- **Goal.** An editor tells a journal it cannot play from a damaged one, and a crash at the wrong
  moment no longer refuses its next start.
- **Crates.** `slime-editor`.
- **Delivers.** The editor's journal opened by `# journal 1`, a later version refused with both
  named and left as it is, a journal without the line read as version 1; from
  [`debt.md`](debt.md#left-by-the-review-of-the-architecture-before-m6d10), a crash between a
  level's write and its journal's mark no longer refusing the next start.
- **Done when.** `scripts/check.sh` passes; the journal's tests read version 1 with and without its
  line, and refuse version 2; a test of the crash between the write and the mark starts again.
- **Result.** Done on 2026-11-18:
  - A journal's first line is `# journal 1` (`Editor::JOURNAL_VERSION`); one without it reads as
    version 1. A later version is refused whatever its line holds after the number, nothing more
    of it read (`EditError::LaterJournal`, both versions named); a version written wrongly, or the
    line past the first, is no journal. A copy on the clipboard carries the line too, so that an
    editor of another version tells a copy it cannot read.
  - The editor's program reads a journal's version and level from its text up to a byte that is
    not UTF-8, and refuses a later journal before anything writes it, left as it is; `--discard`
    sets it aside. In the user's directory of journals, this level's own journal is taken first;
    else the first later journal, as it may be its own, so that what it holds is not passed by.
    A journal torn inside a character past its first entry, skipped there before, is now found and
    refused as not text.
  - `Editor::recover` takes a level's file that holds, byte for byte, what writing the level played
    again gives as written: the `# written` entry that a crash lost, which the journal it goes on
    with then holds, written whole with it, after a line's end if a crash cut the last one. Chosen
    over an entry before the write, which would have changed the entries for what the file already
    tells. It makes ADR-0134's rule of recovery precise, which refused any file but the one last
    written; D1 carries it into the editor's topic.
  - Tested: version 1 with its line, without it, with CRLF, and a fixture of version 1 as written
    before versions were named; versions 2 and 3 refused, and six versions written wrongly; copies
    with and without the line, and a later one refused; a lost entry recovered by the core and by
    the program's start; a later journal refused and kept, given by `--journal` or found in the
    directory, its bytes UTF-8 or not; a later journal of a copy that does not hide this level's
    own; a level whose directory cannot be synced written twice without `EditError::Changed`, on
    Unix, which guards S1a's fix.
  - The quality bar: "a file of an older version" now lists the journal, read through its fixture;
    "a crash or a full disk while a file is written" stays met, a torn journal still refused;
    "no work lost after a crash" loses one case, the crash between a write and its entry.
  - The closing review found a later journal of one copy hiding another copy's own, a later journal
    that is not UTF-8 passed by, a debt item and the architecture's page left stale, the wrong ADR
    in a fragment, copies without the version, no fixture of version 1, and smaller points; all
    settled.
  - Measured: no budget's figure moves; recovering a lost entry writes the scene once more.
  - Left for later: the lost entry is recognised only while the scene's writer gives the same text
    twice; an identity drawn at random as the level is written, which no editor path is known to
    reach, would make the start stop as before.

### S1c — Saves migrated, and a panic's end

- **Goal.** A save of a layout from 5 up to the reader's own reads; a panic in a game's code ends
  its run without handing its state back to be kept.
- **Crates.** `slime-world`'s reader of saves; *Hunna Wood*'s fixtures; `slime-app`.
- **Delivers.** The reader of layouts from 5 on, as scene files read theirs; a fixture of layout 5
  loaded in CI; the rule that a change of the layout comes with its upgrade, in the reader's
  rustdoc; layouts 1 to 4 set aside as today. `slime-app`'s half of
  [ADR-0298](adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md): a panic in a
  game's code ends the run with its error, without `stop`, as `run`'s and `stop`'s rustdoc say.
- **Done when.** `scripts/check.sh` passes; a test reads layout 5's fixture through the reader of a
  layout 6 made for the test, then thrown away; a test's simulation that panics ends `run` with its
  error, its `stop` not called.
- **Result.** Done on 2026-11-18; with it, S1 is done:
  - `slime-world`'s reader of saves reads every layout from 5 to the one it writes, each brought to
    the next by its upgrade in turn, then reads the save at its own layout. Its table of upgrades,
    `LAYOUT_UPGRADES`, is empty: the layout written is 5 plus its length, so that a new layout
    cannot be written without its upgrade. The table's rustdoc holds the rule of a change of the
    layout: its upgrade and a fixture of the layout before. Layouts 1 to 4 are refused as before,
    and *Hunna Wood* sets them aside; `DocumentError::Layout` names the layouts read.
  - An upgrade takes the save's fields as its text holds them and gives them back at the next
    layout, as a type's upgrade takes its value ([ADR-0085](adr/0085-reflection.md)).
    `slime-serialize` gains `Document::upgrade`, through which it runs; the errors of a document
    upgraded name their path and no line, since a part that moved has no line in the text.
  - The fixture of layout 5, `crates/slime-world/tests/reference/saves/layout-5.toml`, written by
    the writer of layout 5 from a run made for it, holds every section of the layout but an
    entity's identity in a scene file written from the world, which is drawn at random. The engine
    keeps it, since *Hunna Wood*'s fixture is made again when its zone changes.
  - `slime-app` catches a panic around the headless run and around each call that the platform's
    event loop makes of its driver, the release of the window included: the run ends at once,
    neither `stop` nor any other method of the game's is called, and `run` returns
    `RunError::Panicked` with the panic's message, where the panic used to unwind out of `run`. A
    panic in the engine's code that the run calls ends it the same way, as uwui's host does
    (M6d.7a2b3): neither host can tell whose state is broken. A panic inside the windowing layer
    itself, `slime-platform`'s adapter or winit, is not caught, as `run`'s rustdoc says.
  - *Hunna Wood* saved nothing after a panic before, and still does not: its last save stays, as
    F5 or the last quit wrote it, and the run since then is lost, as after a crash; the game now
    exits with a failure rather than as a panic does.
  - The editor's window, dropped after a run that panicked, no longer writes the dock's layout
    that waited to be: it forgets it first (`Window::after_panic`), since its `Drop` wrote it from
    the state that panicked, during the unwinding before S1c.
  - Checked on Linux, under Wayland; on Windows and macOS, not checked: no program makes a windowed
    run panic, and those systems' event loops call the driver otherwise.
  - Tested: the fixture loads as the run that wrote it, and saves again as that run does; read
    through readers of one and two layouts past the engine's latest, made for the tests alone and
    chained after the engine's upgrades, each upgrade in turn, and saves of those layouts through
    the second; a layout before 5 and one past the reader's refused, naming the layouts read; an
    upgrade that refuses refuses the save whole, the world unchanged. `Document::upgrade`: a type's
    version still applies after it, its errors name no line, a refusal empties the document. A
    panic in a frame and in `start`, headless, end `run` with the panic's error, no `stop` called;
    windowed, a panic in the presentation's `render` and in the simulation's `update`, the same,
    the call that panicked the game's last.
  - The quality bar: "a file of an older version" now reads saves from layout 5.
  - The closing review found the architecture's page still saying that both `stop` methods always
    run, the docs promising to catch panics that the release of the window and the windowing layer
    raise, a change claimed of *Hunna Wood* that a panic had already made, tests of later layouts
    that the first real upgrade would break, `Document::upgrade` silent on what an upgrade gives
    back, a windowed check weaker than it said, and smaller points; all settled, but two written
    in [`debt.md`](debt.md): the windowed panic checked under Wayland alone, and a panic's message
    read in two places.
  - Measured: no budget's figure moves; a save of the latest layout takes no upgrade.

### R1 — Rust 1.100

Not a milestone of uwui's: the toolchain, on track A after S1c and before M6d.9a2c, arranged with
track B between two of its parts ([ADR-0304](adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)).

- **Goal.** The workspace on Rust 1.100, nothing broken by Cargo's new build directory.
- **Crates.** Every crate, `rust-toolchain.toml`, the workspace's `Cargo.toml`, `.cargo/config.toml`,
  new, `scripts/check.sh`; track B's tests that find their binaries, with track B's go.
- **Delivers.** The toolchain and `rust-version` at 1.100, its new warnings fixed; each test or
  script that assumes where Cargo puts its binaries (`std::env::current_exe()`,
  `target/<profile>/deps`) checked, those that break finding them through Cargo; the six
  `strip_prefix(…).unwrap_or(original)` written with `trim_prefix`, behaviour unchanged; Cargo's
  lint of unused dependencies run on Linux and Windows, what it finds removed, an error in
  `scripts/check.sh` if its results hold across features and targets, else its reason in
  [`debt.md`](debt.md); `registry.global-min-publish-age` at three days, the way to an exception in
  `CONTRIBUTING.md`.
- **Done when.** `scripts/check.sh` passes on 1.100; CI is green on Linux and Windows; the build
  and test times beside 1.99's in [`measurements.md`](measurements.md).
- **Result.** Done on 2026-11-18.
  - Rust and `rust-version` at 1.100.0, rust-overlay moved in `flake.lock` to give it. Clippy 1.100
    found two things, fixed: a loop that indexed the text field's offset, and a needless boolean in
    `slime-app`'s `waiting`.
  - Cargo 1.100 puts each test program in a directory of its own,
    `<profile>/build/<package>/<hash>/out/`, no longer `<profile>/deps/`; programs and examples stay
    in `<profile>/` and `<profile>/examples/`. Of the 25 uses of `std::env::current_exe()`, three
    broke, the rest restarting their own program, reading its name or naming a final program:
    - Windows CI put DXC in `target/debug/deps`, where no test runs any more, and the tests fell back
      to FXC without failing. `scripts/test-directories.sh` asks cargo where it built them, and each
      part of the Windows job names its packages once, for that step and its tests.
    - Play's `profile` in `slime-editor` read `out` as a test program's profile: it reads the new
      place, and a test checks the running test program's own path.
    - `uwui-desktop`'s `rest` test, with track B's go, takes the nearest ancestor that holds its
      example.
    The last two still read Cargo's build directory rather than asking Cargo, as ADR-0304 asks:
    Cargo tells no program its own profile, and the second waits for a check that cargo can run
    inside `cargo test`; both in [`debt.md`](debt.md).
  - Eight `strip_prefix(…).unwrap_or(original)` or `strip_suffix` written with `trim_prefix` and
    `trim_suffix`: the six that ADR-0304 counted, and `Path::trim_prefix` in `slime-cook` and
    `[u8]::trim_suffix` in `uwui-windowing`, found by the same search; behaviour unchanged, as
    std writes each so.
  - Cargo's lint of unused dependencies found none, on Linux and Windows, with default, all and no
    features, per package and for the workspace. `scripts/check.sh lint` makes Cargo's lints errors
    (`CARGO_BUILD_WARNINGS=deny`) on its four clippy runs that build every target: a `[dependencies]`
    entry that neither the library nor a program uses fails, as one unused on purpose showed.
    Dev-dependencies stay unchecked.
  - `registry.global-min-publish-age` at three days in `.cargo/config.toml`; on the day, it held
    back six versions that `cargo update` would have taken. CONTRIBUTING.md gives the exception.
  - Checked on Linux, whole; on Windows, by CI: DXC is put beside each test program that cargo
    names, and the samples' logs show it loaded; the tests log nothing, so that they load it is not
    shown ([`debt.md`](debt.md)).
  - The closing review found the new script hiding the compiler's errors, the lint's rule told
    wrongly, the two lookups above not recorded against the ADR, and smaller points; all settled,
    the lookups and the Windows tests that pass without DXC written in [`debt.md`](debt.md).
  - Measured ([figures](measurements.md#r1-rust-1100)): the workspace's build, its tests' build
    and their run take as long on 1.100 as on 1.99, within the gap between two runs; every CI job
    within its 20 minutes, the zone cooked again since its key holds the toolchain.

### E1 — The element's contract

Not a milestone of agents': uwui's core, on track A after M6d.9b and before M6d.10a2, while track B
goes on ([ADR-0294](adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md)).

- **Goal.** One contract for what an element of uwui is, designed whole and tried on a prototype
  thrown away, so that M6d.10b cuts uwui's first stage on figures. Builds nothing kept.
- **Cut in three,** the owner's decision of 2026-12-26
  ([ADR-0388](adr/0388-e1-cut-in-three-centred-on-what-is-wrong-today-speed-measured-only.md)):
  [E1a](#e1a--the-profile-the-survey-a-draft-attacked), then
  [U1](#u1--two-faults-of-uwui-settled-before-the-prototype), two faults that E1a found, then
  [E1b](#e1b--the-prototypes-four-first-cases) and
  [E1c](#e1c--the-five-other-cases-yuna-the-decisions), which ends E1. Speed is only measured.
- **Crates.** None kept. The prototype on a branch of its own, from `main`, the signals of
  `m6d1c-bench` brought onto it, never merged.
- **Delivers.**
  - A profile of the editor's frame after one value of the inspector changed, on the high tier,
    the machine quiet: where its time goes.
  - The survey, in uwui's
    [`survey-writing-an-application.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md):
    how rivals let a program's widget do what theirs do, keep an item's state by its key in a list
    that reorders, and draw again only what changed, accessibility kept; each fact with its source,
    version and date.
  - A prototype on four cases: a list of rows that a person edits, reordered while rows load; one
    indicator moving on the editor's tree; a canvas of a crate of its own, used by a screen reader
    and by an agent; a component that owns a layer, as the palette of commands.
  - Five cases more, from uwui's design session of 2026-12-24
    ([ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)): rows of any height, with a
    selection that reaches rows not built; one view shown twice; two roots, each with its gamepad
    and its focus; a group slanted and masked, which moves and is clicked; a chip in a field's line
    while an input method composes there.
  - What Yuna's hosting asks of the contract ([ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)): a `Ui`
    dropped after a panic at any point, without panicking, what several share left whole; the
    renderer made again without touching a `Ui`; a move of an interactive box known to the host.
  - The contract's ADRs, put to the owner: a widget written outside uwui, measured, laid out,
    drawn, taking input and the focus, giving its meaning and actions, carrying a theme's parts and
    states; its kind registered for layouts and style sheets, its styles declared outside uwui;
    items keyed by what they show, their state following the key, and what two equal keys do; the
    kinds of change, with room for a display list kept across frames later, the meaning computed from
    the tree; what reading a signal of a scope disposed does; how long
    `Ui::build` stays public. Text and pointers as ADR-0284 and ADR-0285 shaped them.
- **Done when.** The owner has validated the contract's ADRs. On the prototype: what a person typed
  and composed in a row follows its item through a reorder; the moving indicator draws one element
  again, and the items sent to the GPU are bounded by a number written in the ADR; the canvas's
  actions are reached through a screen reader's tree and an agent's request; ADR-0283's cost is
  weighed in figures for M6d.10b.
- **Measured.** The profile; each case's frame, elements drawn, items sent and allocations, on the
  high tier; in uwui's [`measurements.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md).

### E1a — The profile, the survey, a draft attacked

- **Goal.** Know whether the contract is worth its prototype, and what the prototype must answer.
- **Delivers.** The profile and the survey of [E1](#e1--the-elements-contract)'s card; a draft of the
  contract, [`element-contract.md`](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md), attacked by a reviewer, its questions each
  with what counts as an answer.
- **Done** on 2026-12-26.
  - The profile, in [uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#one-value-of-the-inspector-changed-2026-12-26):
    the editor's window holds its budget without signals; most of a large tree's frame
    goes to texts that a clip hides whole.
  - The survey, [its section 11](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#11-what-an-element-is-a-programs-widget-an-items-identity-what-is-drawn-again):
    eighteen references.
  - The draft, written again after the attack: most widgets are functions that compose, the trait
    keeps to what measures, draws or takes text; the cause of a change goes through signals; the tree,
    not the widget, judges that a person types; things drawn by the thousand are elements first.
  - Left to [U1](#u1--two-faults-of-uwui-settled-before-the-prototype): two faults of `main`.
    A third, [in the debt](debt.md), a row that an agent scrolls away while a person types in it, is
    the contract's.
  - Not measured: a modest laptop, the GPU's time and power. The machine was not quiet: the load is
    written beside the figures.

### U1 — Two faults of uwui settled before the prototype

- **Goal.** What E1a found wrong in `main` is right before [E1b](#e1b--the-prototypes-four-first-cases)
  measures and tests on it.
- **Crates.** `uwui`; its benchmarks.
- **Delivers.**
  - A guard follows a layer to the element that owns it, and no control writes its state before the
    action is allowed ([#86](https://github.com/Slime-Corp/SlimeEngine/issues/86)): the choice and
    the color well, then every control read for the same order.
  - What a clip hides whole is left out of the display list. `gather` stays right for shadows,
    transforms and texts that overflow their box.
  - A benchmark of the frame with the renderer's part, its count of glyphs looked up checked by CI.
- **Done when.** The issue's test and its like for the color well pass; the picture of the editor and of
  uwui's examples is the same to the byte, before and after; the figures are in uwui's measurements.
- **Done** on 2026-12-26.
  - A guard holds every layer opened from what it guards, those that the program opens included, and no
    agent acts in one whose opener is gone. What is not allowed writes no state, for agents and for a
    person's press or drag in the guard's half second; a guarded field keeps what is typed for a later
    commit. The program itself still folds a section, chooses a tab or moves two panels at any time.
    This also gave the person back the list of a guarded choice, where their own choice was refused.
  - `Primitive::hidden_by` says what a clip hides whole. A text is judged by how far its face's glyphs
    may draw, not by its box: a text near its clip may stay in the list and draw nothing. The pictures
    of the editor and of uwui's examples are the same to the byte, on lavapipe and on a real card.
  - `ui.draw.editor` draws `ui.tree.editor`'s tree. [The figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#what-a-clip-hides-left-out-of-the-display-list-2026-12-26):
    on that tree, some thirty times fewer glyphs looked up; the editor's own window, whose lists
    build only the rows that show, costs the same.

### E1b — The prototype's four first cases

- **Goal.** The contract holds or falls on what the rest depends on.
- **Delivers.** The seven steps of [the draft](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md#e1b-the-four-first-cases-in-this-order),
  in their order, on a branch of its own; the draft corrected by what they show; the figures, in uwui's
  measurements. If the steps do not fit, the last ones go to E1c, said here.
- **First.** The signals of `m6d1c-bench` (`benches/src/prototypes/signals`, `Ui::change`) brought onto
  `main`: 966 commits apart, with conflicts in `uwui`'s tree, layout and painting.
- **Done when.** Each step's question has an answer in the draft, a figure or a test behind it; or the
  trait or the rules fell, and the owner was told.
- **Done** on 2026-12-27, the seven steps whole: the trait holds, and the rules, but for a secret and what an
  agent read, which need a type of uwui's and a change of the agents' protocol.
  - The prototype, on the branch `e1b-prototype`, from which E1c starts: a button, a field, a list, a
    timeline, a knob and a palette of commands written outside uwui.
  - What each step showed, its tests and what was not checked are in
    [the draft](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md#what-the-prototype-answered); the figures, in
    [uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-elements-contract-on-its-prototype-2026-12-27).
  - What the attack on the draft had not seen: a cause must be the least trusted of *all* that was
    written, not of what woke a binding; one test for each rule leaves ways around it, so that uwui's kit of
    tests goes through each way in; a secret cannot be kept by the tree in a widget that holds its own
    text; a person's own removal of a row must be said; a layer closed by the person stays closed until its
    program gives it no more.
  - For E1c, to put to the owner beside its cases: a text given while a person types, with the gesture that
    gives up; a type of uwui's for secrets; as whom a host's plain build acts, and how long a value stays
    an agent's ([the draft](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md#2-what-an-agent-may-do), "Left open").
  - For [M6d.10a2](#m6d10a--what-the-move-needs): no crate more nor less, and
    [what the facade must give](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md#what-the-contract-asks-of-the-crates).

### E1c — The five other cases, Yuna, the decisions

- **Goal.** The owner has decided the contract, on figures; E1 ends.
- **Delivers.** The cases of [the draft](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md#e1c-the-five-others-then-yuna-then-the-decisions);
  the contract's ADRs, put to the owner one at a time; the cost of moving uwui's kinds, for M6d.10b.
- **Done when.** [E1](#e1--the-elements-contract)'s own "Done when" is met.
- **Done** on 2026-12-27.
  - The contract holds in the seven cases. The owner decided seven points, each as recommended after a
    `challenger`'s attack. The ADRs are [ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md), the widgets; [ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md), what keeps an element itself;
    [ADR-0403](adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md), who acts; [ADR-0404](adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md), a frame, layers and shapes; [ADR-0405](adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md), failures.
  - ADR-0283's cost, for M6d.10b: 1.6 to 1.8 µs more for each widget that changes in a frame, 0.2 to 0.3 for each
    given again unchanged, as many lines
    ([figures](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#two-of-uwuis-kinds-written-outside-it)).
    The first writing cost up to 3.4 times uwui's own: a scope made at each call, a style copied for each text laid out,
    a text kept for one width alone.
  - For [M6d.10a2](#m6d10a--what-the-move-needs): none of the crates that leave is added nor removed; the core gives `slime-input`'s types and
    the colour, so that a widget's crate names `uwui` alone; the kit of tests for agents' rules reads through
    `uwui-accesskit` and `uwui-agent`, so it lives in one of theirs, or in a crate of its own that uwui's first stage would add. Nothing is asked of
    the platforms, nothing of M6d.10a1's decisions is contradicted, and no rule is added to those that [ADR-0396](adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md) lists.
  - Not measured, which E1's card asked: the frame of a view shown twice, of two seats, of a group turned and of an element in
    a text. Their tests pass; nothing timed them.
  - One debt leaves [`debt.md`](debt.md): a guard follows a layer opened over a person's root, tried on the prototype and
    read on `main`.
  - Not checked: a window, a gamepad, an input method, a screen reader, a person: tests drove all. The modest laptop
    [waits for the owner](PLAN.md#checks-by-hand-waiting-for-the-owner).
  - The draft is deleted. [Its last version](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md), before the decisions, holds each case's
    test by name; where it differs from an ADR, the ADR holds. The prototype is the branch `e1c-prototype`, at
    [`60ae46a0`](https://github.com/Slime-Corp/SlimeEngine/commit/60ae46a043a010fdec858f2ae243d12b1d21404f), whose tests and
    [trait](https://github.com/Slime-Corp/SlimeEngine/blob/60ae46a043a010fdec858f2ae243d12b1d21404f/crates/uwui/src/behaviour.rs) uwui's first stage reads.

### M6d.10 — uwui designed as a project

Cut in two ([ADR-0300](adr/0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md)): M6d.10a before D1, what the move needs; M6d.10b
after M6d.11, uwui's first stage planned in uwui's repository. What changes which crates leave,
their names or uwui's CI is M6d.10a's; the rest is M6d.10b's, and a decision of M6d.10b that would
change what left goes back to the owner first.

### M6d.10a — What the move needs

Cut in two ([ADR-0390](adr/0390-m6d10a-cut-in-two-what-e1-cannot-change-decided-beside-it-the-crates-names-after.md)): M6d.10a1 beside
[E1b](#e1b--the-prototypes-four-first-cases), what E1 cannot change; M6d.10a2 after
[E1c](#e1c--the-five-other-cases-yuna-the-decisions), the crates and their names. Where a document says
that M6d.10a names a crate, M6d.10a2 does.

- **Goal.** uwui's repository is ready to receive its code. Builds nothing.
- **When M6d.10a2 begins.** After [M7.2a](stage-7.md#m72a--the-simulations-host-apart) if that one is about to be merged; it never
  waits for it.
- **M6d.10a1.** Done on 2026-12-26: six decisions of the owner's, each in its ADR. What each asks of
  M6d.11 is in [its sheet](#m6d11--the-move).
  - An ADR that moves keeps its number, and uwui's own start at 5001
    ([ADR-0391](adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md)).
  - uwui's own colour: one closed type
    ([ADR-0392](adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md)).
  - uwui's platforms, on a page that names each function's test, written in uwui's repository
    ([ADR-0393](adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md)).
  - Each budget of the interface in the repository of the code that it judges
    ([ADR-0394](adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)).
  - The engine keeps its series of compositors, on its own copy of the tools
    ([ADR-0395](adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md)).
  - uwui's rules for agents, its own, written as its code arrives
    ([ADR-0396](adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md)).
- **M6d.10a2.** Done on 2026-12-27: six decisions of the owner's, in two ADRs, after a `challenger` had
  attacked the draft and turned two of its points. What they ask of M6d.11 is in [its sheet](#m6d11--the-move).
  - The crates that leave, and their names: one new crate, `uwui-types`, for the input, the times and the colour;
    `uwui-channel` renamed `uwui-agent-channel`; the reader of the system's preferences, `uwui-system-preferences`
    ([ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)).
  - `uwui` stays the core's name, and the facade is `uwui-app` ([ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)).
  - The twelve new names kept on crates.io by a version 0.0.0 each, at the owner's go
    ([ADR-0290](adr/0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md)).
  - E1 contradicts no decision of M6d.10a1.
- **Done when,** for each. The owner has validated its decisions; each is recorded in an ADR.

### M6d.10b — uwui's first stage planned

In uwui's repository, after M6d.11 and before M6d.12, its decisions written on uwui's pages of rules.

- **Goal.** uwui's Stage 1 is cut into milestones on E1's figures, Stage 6d's exit. Builds nothing.
- **Decided before it,** by uwui's design session of 2026-12-24, with the owner: uwui's stages, their
  order, their exits and what the 1.0 freezes
  ([ADR-0354](adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)); its platforms, what waits and what is
  withdrawn, the web's trial and the services of files, settings and the network among them
  ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md));
  where each heavy component and each look lives
  ([ADR-0355](adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md),
  [ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); who writes screens in
  files ([ADR-0357](adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md));
  the measure that confirms games' interfaces, at the end of uwui's Stage 2; what the engine, Opium,
  Pluto's client, Slatty, Magnolia, Aerith, Hollow and Yuna ask, each placed in a stage of
  [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages).
- **Decided too,** on 2026-12-27: Pluto right after Stage 1, on the desktop, on Android, then on the web, before
  the engine's editor, Yuna's first interface, a game's interface and Slatty; the web among the 1.0's platforms
  ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).
- **And on the same day:** uwui leaves wgpu for each system's own graphics interface, Vulkan first
  ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
- **How uwui's core moves onto the contract,** the owner's choice of 2026-12-28: in place, one kind of element at a time.
  - The contract is placed beside `Kind`, taken from the prototype, the branch `e1c-prototype`. The components' crate opens with the first kind moved. `Node` and
    `Interaction` are cut part by part, each in the milestone that replaces it; a part badly made is written afresh then.
  - A kind that moves leaves the old way in the same milestone, its fields and branches deleted: never two ways to do one thing.
  - A check in CI refuses a new field in `Ui` or `Node` without its reason written.
  - Stage 1 does not end, and Pluto does not begin on uwui, while the core names one component. This binds the thin slice below: it waits for that end, or is
    a trial thrown away.
  - Looked at again if a part that is kept can hold neither the contract nor its budget: that part is written again, not the core.
  - Refused: a new core beside the old one, which writes again some 6,700 lines that the contract keeps, has the ways round the guard against agents to find
    again, and runs nothing until its end; and the cut of `Ui` first, since layers, seats and the text field would be cut twice.
- **What the core keeps, so what the 1.0 freezes,** the owner's choice of 2026-12-28: a small core.
  - It keeps the box, the text, the image and the behaviour; scrolling and rows; layers; styles, state, tasks, motion, clocks, input, actions and shortcuts, meaning; what
    caused an act, and a person's root with its half-second delay, which keep an agent from answering in the person's place.
  - All else leaves for the components' crate, free to change after the 1.0: every other kind, the text field among them, docks, the window's frame, the palette, the
    picker, the sheet of shortcuts, notices, and the look of the prompt that asks the person to let an agent in.
  - First of all, the guard of a person's root speaks of layers: it names menus and tooltips today, which leave.
  - Each kind's own properties replace `ControlStyle` and `Icons`, the parts of components that `Style` holds.
  - As Stage 1 begins, each public structure of the core gets a constructor and may grow, or is written down as closed: 62 have every field public, and a field
    added to one breaks each program that builds it.
  - `cargo-semver-checks`, a tool of development that runs on stable Rust, finds in CI what breaks a program. It does not see every break: reviews still look.
    `cargo public-api` was refused, since it needs a nightly Rust.
  - Refused: the text field and the prompt kept in the core. Both will change with Pluto, and the core would keep buttons only to draw the prompt.
- **Only what changed sent to the GPU,** the owner's choice of 2026-12-28, in two parts.
  - In Stage 1, the display list becomes opaque and able to say what changed: `DisplayList::items` promises one whole slice today, which the 1.0 would freeze.
  - Between Stages 4 and 5, before Pluto on Android, the canvas keeps its items from one frame to the next and writes what changed; it leaves Stage 2. It begins by
    a measure on the owner's Pixel and on the modest laptop: the
    [figures there are](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#an-indicator-that-moves), 0.45 to 0.8 ms saved of a frame, come from the high tier alone.
  - Refused: both in Stage 1, where all of Pluto would wait for a gain hardly seen on a PC; and the canvas left to Stage 2, where Pluto would be tuned twice on phones.
- **Long texts laid out by paragraph, before Stage 4,** the owner's choice of 2026-12-28, for every text, shown or edited; code, line by line.
  - Only the paragraph that changed is laid out again; one not seen yet waits, its height estimated. Today a letter typed lays the whole text out again, some
    1.1 ms for 4,000 bytes on the high tier. Pluto asks that a text that streams in cost what is appended, and that a paste of 100,000 characters freeze nothing.
  - It stays on the interface's thread, as the web needs. `Measured`, what a behaviour's `measure` returns, is built by a constructor, so that "not ready yet" may be
    added after the 1.0, if a measure asks for it. A huge paragraph in one piece stays slow until then.
  - The milestone kept for a huge text in a field ([`PLAN.md`](PLAN.md#ideas-waiting-for-their-milestone)) joins it: undo by edits, a maximum length, a large layout outside the
    cache's budget.
  - Refused: texts laid out in the background now, a case for each component to handle without a proof of the need; and fields alone, where each program would
    cut its long texts itself.
- **uwui's documents take the engine's shape,** the owner's choice of 2026-12-28.
  - A plan of one page, a file for each milestone to come, a short roadmap of the stages, and the quality bar in a file of its own, each budget with its latest figure.
  - Before Stage 1 is cut: the pages of rules on actions, agents' acts and widgets are written, and those on the tree, the styles and the state are checked. The others are
    checked by the milestone that touches them.
  - uwui's `measurements.md` and its survey stay until Stage 1 is cut. Then the latest figures go to the quality bar, the reasons of what was refused to the pages of
    rules, and the two files leave, kept by Git; the engine's links to them name a commit first, so that none breaks.
  - Refused: all fifty pages checked first, since Stage 1 changes a part of them; and the documents left as they are, sorted later with more to sort.
- **How its milestones are held.** Each starts from its share of the prototype's 293 tests of the contract, failing first, and lists the old tests that a decision changes. The guard's
  tests are ported before the guard changes. Three programs of test stay alone: `role_warnings.rs`, `token_warnings.rs` and `vain_states.rs`. The core of uwui's desktop host,
  which knows no platform, takes a crate of its own when Android's host begins.
- **uwui is made for the agents that write with it, from Stage 1,** the owner's choice of 2026-12-28. The goal of [ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md) was measured at
  the public launch alone, once the API is frozen, while agents write Pluto right after Stage 1.
  - *What compiles and stays silent is closed before the contract settles*: refused by the compiler, else told with the file, the line and the fix, and a headless test fails on it.
    First: a signal read outside a closure, in a view that runs once; a value that a later builder of `Children::live` captured, never seen; a behaviour that ignores each new
    description, since `given` does nothing by default; a `rekey` or a `refuse` forgotten; a duplicate key; a token or a class that names nothing; an action that no agent may
    ask for, listed by the tests.
  - *A program is tested without a window*: act by role and name, read the tree as text, assert. One command gives the errors, the tree and an image.
  - *The errors have one form*, the same in the tests and to agents. The obvious way to silence one is the fix. Tests hold the text of the likeliest ones.
  - *The short reference* that Stage 1 already had becomes an index shipped with the crate, for its exact version: examples that compile, and a page of traps for who comes from
    React, Flutter or Dioxus.
  - *A small bench of agents*, 20 tasks: screens from a brief, widgets, a feature added to a program, silent bugs to find. Hidden headless tests judge it, themselves tried on wrong
    answers; no network. Claude Code, Codex and a cheaper model, three runs each; success, tokens, traps met. Run at Stage 1's start, then after a large change of the API or the
    reference. It shows large differences alone. The bench against the rivals stays at the launch.
  - Refused: the first four without the bench, a guess left unchecked; the plan as it was; a language or a markup of its own for agents, a whole manual given at once, and a skill as
    the only carrier, which agents often do not open.
- **To settle with it.** The size of Pluto on the web; whether Pluto begins with the thin slice that it
  [proposes](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md#a-first-slice-on-three-platforms), on
  Linux, on the Pixel and in a browser, and which of its needs Stage 1 then takes;
  [what the web asks of Pluto](https://github.com/Slime-Corp/Pluto/blob/main/docs/uwui-needs.md) is there too. How uwui's GPU time is judged before Stage 2. The size
  of the five effects that Pluto takes from Stage 2 into Stages 4 and 5, estimated at 6 milestones.
- **Delivers.** Put to the owner, then recorded: Stage 1's milestones and their order, the path of
  [E1](#e1--the-elements-contract)'s contract first, uwui's widgets moved onto it, before its
  components ([ADR-0294](adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md),
  [ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md) to [0405](adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md)), `Ui::build` closed as it ends;
  among them hover, press and capture kept for each pointer, gestures and inertia, with touch
  ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md));
  a text as a message or a literal, a locale and a fake language of test
  ([ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)); a
  surface that declares its actions
  ([ADR-0283](adr/0283-uwuis-widgets-and-a-programs-on-one-public-path.md)); agents' families
  versioned by major and minor
  ([ADR-0278](adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)); the
  types of the colour model ([ADR-0234](adr/0234-uwuis-colour-model-before-its-api-is-stable.md)); the
  removal of the path of WebGL2 and OpenGL ES. The figures of compiling for an application on uwui.
  uwui's rule for its errors: derived with `thiserror` or written by hand ([`debt.md`](debt.md)). Of [E1](#e1c--the-five-other-cases-yuna-the-decisions)'s contract, what was not tried, in each ADR's last part; the list of the ways by which an agent's act
  reaches a widget, call by call, which the kit of tests goes through; the types to settle before the 1.0
  ([ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)); whether `Secret` comes with it, since Pluto holds keys of APIs. Which types of `uwui-kdl` and `uwui-agent` the core shows, hidden or frozen with it; the window's words and the preferences moved into `uwui-types` ([ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)); how a macro of uwui's names the core, `uwui::…` in scope, and the core's first page of documentation, which sends whoever writes an application to `uwui-app` ([ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)). MyGo read for its contracts with the platforms and its delivery. Each item of
  [`debt.md`](debt.md) that says "uwui's first stage" given its stage. uwui's plan updated.
- **Done when.** The owner has validated Stage 1's milestones; each decision is on a page of uwui's rules, with its reason and what was refused.

### D1 — The decisions consolidated

Not a milestone of uwui's alone: every ADR of the repository, between M6d.10a2 and M6d.11
([ADR-0281](adr/0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md)).

- **Goal.** One ADR read for each topic: every rule spread across amendments stated whole, before
  the move splits the ADRs between the two repositories.
- **Delivers.** The cut of topics, each falling to uwui or to the engine, put to the owner first;
  then, for each topic, one ADR that supersedes those it replaces, the rule in force stated whole,
  written by one agent and checked by another against the ADRs that it replaces;
  Stage 6d's own ADRs among the topics, D1 among its milestones; the documents that link to a
  superseded ADR pointed at its successor, the comments of the code too
  ([ADR-0391](adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md)); the index written again
  (`scripts/adr-index.py`).
- **Done when.** No ADR in force is amended; each topic's ADR has been checked against those it
  replaces; `scripts/check.sh` passes; the owner has validated the cut of topics.
- **Measured.** The ADRs in force and their words, before and after.
- **Where it stands,** 2026-12-28, on the branch `d1`, not merged. The form changed twice, the owner's choices: pages of rules in place of ADRs
  rewritten whole ([ADR-0410](adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md)), then those pages the one layer of rules: no new ADR after
  0410, the old ones kept as history. 119 pages of 122 exist; [their README](rules/README.md#pages-not-checked-yet) says which are not checked.
- **Beside it, a design session on the whole engine,** opened by the owner on 2026-12-28 and not finished: the foundations are kept, the documents, the largest
  types, what is added through a central list and the border with uwui are taken up. Its other decisions are put one at a time; D1's end follows them.
- **What is left,** decided by the owner on 2026-12-28: the frame now, the pages as the work goes.
  - Here, in D1: `AGENTS.md` under 120 lines; `docs/ARCHITECTURE.md` cut to what is essential, what it alone says (threads, invariants and ownership, limits and recovery)
    first put on pages; no ADR after 0410, the old ones kept as history, ADR-0410, `docs/rules/README.md` and `docs/adr/README.md` made to say so; the method's
    `scripts/rules.py` in the place of the check that asks an ADR of each rule; [`debt.md`](debt.md) sorted into what is paid, kept or dropped, the list of what
    is dropped shown to the owner before it goes; [`glossary.md`](glossary.md) and [`history.md`](history.md) removed, Git keeping them; `scripts/check.sh`, the closing review.
  - Here, the plan and the roadmap (the owner, 2026-12-28). `docs/PLAN.md` on one page: what is in progress, then what follows, in order. **A file for each milestone to
    come,** `docs/plan/<id>.md`, removed once it is done, in the place of `stage-6c.md`, `stage-6d.md` and `stage-7.md`, of which some 95 % of this one tells milestones
    done: an agent reads its milestone alone, and two sessions seldom change one file. It also holds what was tried and failed, and why, or the next session tries it
    again. What a finished milestone says and nothing else does goes to a page of rules or to
    the debt first. The checks by hand in a file of their own. `docs/ROADMAP.md` without the finished stages, nor what `ARCHITECTURE.md` and the rules say (its sections 2,
    6 and 10, and *Fixed*); the quality bar in `docs/quality-bar.md`, each budget with its latest figure. `CONTRIBUTING.md` and the crates' READMEs are shortened as they are
    touched. One plan for all was refused: it grows as soon as several tracks advance, and `PLAN.md` changed 368 times in two months.
  - Here too, a check of lengths: a file, its tests left out, or a function that is too long fails, but for those of today, listed, whose lengths may only fall. It
    bounds a size, not the quality of a cut, which reviews judge.
  - After D1: a milestone that touches a topic checks its page first, ADRs in hand, and takes it off [the list](rules/README.md#pages-not-checked-yet). A rule that a test
    or the compiler holds leaves the page. No number of pages is aimed at.
  - [`measurements.md`](measurements.md) stays for now: it holds the calibration of the budgets, and the trial of physics that M7.5a's acceptance reads.
  - Every page finished and checked at once was refused: some 34 million tokens (estimated from the first pages), and pages that age before they serve.
- **Questions for the owner,** each found between two ADRs, to look at again before asking: a save that holds a newer version of a known type (0080, 0368), or one
  part refused (0096, 0368); Escape and a press outside for floating panels (0404); the engine's frames just in time, on winit or on uwui's layer (0271, 0309);
  screen readers in *Hunna Wood*'s editor (0146); the power budget on the new graphics card (0193, 0335);
  whether the engine's own backends ship their shaders compiled (0066, 0400); a stylus acting as a mouse (0318, 0353); an application's warm start, 100 or 150 ms (0190, 0192);
  a component without a look (0230, 0356); an application that refuses power saving (0190); one seat and several windows (0256, 0404); the editor's texts through translation tables
  (0207, 0284); the royalty on a game that uses the services (0214); engine code given to uwui at the port (0279, 0321); contributions to `slime-color` (0214);
  the cells of a large world (0112, 0208); M7.4 before or after M7.2b2 (0373).

### M6d.11 — The move

- **Changed by the owner on 2026-12-28,** and right over the text below where the two differ.
  - **In two milestones.** M6d.11a, here: `uwui-types`, uwui's own colour, the editor's look out of uwui, the files that uwui's tests take from the
    engine by their paths, and a check that uwui builds and passes its tests copied alone. M6d.11b: the extraction with its history, the exact commit,
    the script for a change of both sides, each repository's CI.
  - **Every ADR stays in the engine's repository,** as history: none moves, and uwui's number none. uwui leaves with its pages of rules, whose links to an ADR
    are made absolute; a page not checked says so there too.
  - One repository for both was looked at again and refused: uwui breaks its API for Pluto before the engine is ported
    ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)), and of the 37 commits that touched both
    sides from 1 to 27 December, some 32 were work of the decoupling or of the channel for agents, now done.
  - The prototype's branch, `e1c-prototype`, goes with uwui: Stage 1 takes from it. Nothing of uwui's core is cut before the move.
  - To put to the owner here: where a fix that the engine needs before its port is written. Proposed: a branch of uwui's at the move's commit, though
    [ADR-0276](adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md) follows `main` alone.
- **Goal.** uwui's code lives in its repository, and the engine depends on it.
- **When.** After [M7.2b1](stage-7.md#m72b1--steps-and-commands-alone-change-the-world), which frees
  `slime-sim` from `slime-input`, the owner's choice
  ([ADR-0378](adr/0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md)).
- **Delivers.** The history of uwui's files filtered from a clone by `git filter-repo`, following
  their former paths, and merged into uwui's repository, checked for personal data, authored by
  the owner's identity alone, its links to the engine's ADRs made absolute; the crates that leave
  with it, as M6d.10a decides, under MIT OR Apache-2.0 and free of the engine's crates
  ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)):
  `slime-color` stays in the engine, uwui's own colour built first and the engine
  converting at its bridge ([ADR-0296](adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)); its CI on Linux,
  Windows and macOS on Apple's chips, and its builds for the web and Android
  ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)); the editor's look, `uwui::look` and the
  feature `editor-look`, moved into a crate of the engine's, which the editor, the dev overlay, the
  benchmarks and the examples then name, uwui's own tests and its desktop host's example taking
  a small style sheet of their own ([ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); the engine depending on it;
  uwui's files removed here, every document updated, and the *Status* column of
  `docs/ARCHITECTURE.md`'s table of crates removed, each crate's status in its README alone
  ([ADR-0299](adr/0299-what-an-agent-reads-before-a-crate-the-crates-status-in-its-readme-alone.md)). The engine following uwui by one exact commit
  ([ADR-0276](adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)): the commit written once and checked, `slime-app`'s re-exports for games,
  the script for a change of both sides, `deny.toml`'s source, both `AGENTS.md` naming the libraries
  that move together, and the engine's weekly job against uwui's `main`. `scripts/check.sh`
  checks that, in the engine, `slime-gfx` alone depends on wgpu and `slime-platform` alone on
  winit, by `cargo tree` as uwui's crates are; the quality bar's scenario of a new major version
  then names that check instead of review
  ([`ROADMAP.md`](ROADMAP.md#architecture-and-stability)).
- **Delivers too,** decided by M6d.10a2 ([ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md), [ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)):
  - `uwui-types`, of `slime-input`, `uwui-time` and uwui's colour, which `uwui` gives again as `input`, `time` and
    `color`; `uwui-channel` renamed `uwui-agent-channel`. Both before the history is filtered.
  - What names these crates by their paths, under the new names or from uwui's commit: `scripts/check.sh`'s lists of
    what each crate may depend on, `scripts/compile-times.sh`, which edits a file of `slime-input`'s, and the paths that
    start `.github/workflows/compositors.yml`.
  - Copies for uwui's tests, which read them by their paths: `crates/slime-assets/tests/common/damage.rs`, and
    `interface.style.kdl`, `dark.theme.kdl` and `light.theme.kdl` of `examples/assets/ui`.
  - The other way, for `slime-app`'s tests of its drawing of uwui with wgpu, `canvas_wgpu.rs` and `drawing_wgpu.rs`, which
    take the scenes, the tests and the reference images of `crates/uwui-render/tests` by their paths: a copy, named after
    uwui's commit that it comes from, until the engine leaves wgpu
    ([ADR-0406](adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)).
  - uwui's scripts moved: `host-cost.py`, `windows-host-times.ps1`, `subset-fonts.sh`, and `uwui-program.sh`, which then
    builds a program of uwui's in place of an example of the engine's. `screen-reader-check.sh`, with its Python half, in
    both.
- **Delivers too,** decided by M6d.10a1:
  - The ADRs of uwui's topics, whole, their numbers kept; `scripts/adr-index.py` in both repositories, taking an
    absolute link to the other's, and a sentence in each index on the numbers that jump or left; the links and
    the comments of the engine's code that cite an ADR that left, made absolute ([ADR-0391](adr/0391-an-adr-that-moves-keeps-its-number-uwuis-own-start-at-5001.md)).
  - uwui's `Color`, closed, in place of `LinearColor` and of the token's kind `theme::Color`, OKLCH moved
    into it, no image changed ([ADR-0392](adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md)).
  - uwui's `docs/platforms.md`: each cell read again, M6d.8d's tests among them, the script that checks it, the
    rows of uwui's host from [`compositors.md`](compositors.md)
    ([ADR-0393](adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md)).
  - The benchmarks that need uwui's crates alone, with their counters, and a copy of their harness free of the
    engine's crates; `ui.tree.look` split, its tree and its targets leaving; `render.canvas`, `render.frame` and
    the `ui.draw` ones stay; the scenarios of architecture and stability that judge uwui's code ([ADR-0394](adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)). Those that stay, and the examples, read
    uwui's fonts and texts of test by their paths: they need them otherwise.
  - The series of compositors in both repositories, each with its rows and its copy of the tools
    ([ADR-0395](adr/0395-the-engine-keeps-its-series-of-compositors-on-its-own-copy-of-the-tools.md)).
  - uwui's `AGENTS.md`, by the nine points of
    [ADR-0396](adr/0396-uwuis-rules-for-agents-its-own-and-short-written-as-its-code-arrives.md), and its parts of
    `ARCHITECTURE.md`, `debt.md`, `glossary.md`, `dependencies.md` and `CONTRIBUTING.md`; the account of this stage taken out of uwui's
    roadmap.
- **Size.** Judged at its start, on this list; cut, with the owner, if one session cannot hold it.
- **Done when.** Both repositories' CI are green; the editor draws as before, in its image tests;
  the budgets of both repositories are unchanged.
- **Measured.** Both CIs' times; the engine's build time.

### O1 — The editor's state, each part with one owner

- **When.** After M6d.11, the owner's choice of 2026-12-28. The renderer waits for [M7.6](stage-7.md#what-follows-cut-when-it-begins), and what builds the elements of
  `window.rs` for the editor's port onto uwui, which rewrites it.
- **Goal.** A change to one part of the editor reads and touches that part alone.
- **Why.** The rule "split when a milestone works in it" held nothing back: without tests, from 16 November to 28 December, `session.rs` went from 1,496 lines to
  2,410, and `crates/slime-app/src/channel.rs` from 1,091 to 1,911. The session and the window share one `State` of 34 fields that either may change
  (`crates/slime-editor/src/shared.rs`): methods moved to other files would leave that as it is.
- **Delivers.** `State` cut by subject, such as the history, Play, the proposals, the user's files, the clipboard, each a type with private fields and one side that changes
  it; then `Session` cut along the same lines. No behaviour changes.
- **Done when.** The editor's tests, its image tests and its counters pass unchanged; no field of the shared state is written by both sides, or the exception is
  written with its reason.

### O2 — The development channel, a file for each family of requests

- **When.** After M6d.11, beside O1 or after it.
- **Delivers.** `DevChannel::reply` and `answer` made one line a request, each family answered in a file of its own; the matches stay exhaustive, so that the compiler
  refuses a request forgotten. No registry: it would move that refusal to run time. No behaviour changes.
- **Done when.** The channel's tests and `slime-mcp`'s pass unchanged; the budget of an answer holds.

### T1 — The tools, ready for agents that write scripts

The owner's request of 2026-12-26: after [M6d.11](#m6d11--the-move), beside any other milestone, which it
holds up in nothing.

- **Goal.** An agent that calls the tools from a script it writes (*code mode*, which the agent's own
  program gives) reads each result without guessing, and reads without asking the person.
- **Crates.** uwui's MCP library, in uwui's repository; `slime-mcp`, in the engine's.
- **Delivers.** Each tool's result told, and MCP's hints, reads only or may destroy, on every tool, as
  `list_actions` and `run_action` have them since M6d.9b2; the library asking both of every tool that a
  server declares. No tool that runs a script: agents bring their own.
- **To settle.** How a result is told, in the description or by MCP's `outputSchema`: the owner's,
  in an ADR, once it is checked that no agent loses a tool's images by it.
- **Done when.** A test refuses a tool without its result told or its hints; one scenario of the editor,
  its entities read, some changed, then undone, is played by Codex and by OpenCode from a script and
  by direct calls; CI is green in both repositories.
- **Measured.** That scenario's tokens, calls and time, each way; the tools' list, before and after.

### M6d.12 — The audit of Stage 6d

- **Goal.** Both repositories examined in every dimension before Stage 6d closes.
- **Delivers.** As [ADR-0177](adr/0177-audits-and-releases.md) decides: its scope, a reviewing agent
  for each dimension, each finding verified and put to the owner; every budget measured again;
  the record, `docs/audits/<date>-stage-6d.md`; the fixes done or planned in
  [`debt.md`](debt.md). A reading of the radar first, before the dependencies are updated
  ([ADR-0323](adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md)).
- **Done when.** The record is written; the fixes that the owner chose are done; CI is green.
