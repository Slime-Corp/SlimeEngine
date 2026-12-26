# 0395. The engine keeps its series of compositors, on its own copy of the tools

- Status: Accepted
- Date: 2026-12-26

## Context

After the move, uwui keeps the series of compositors for its desktop host; how the engine keeps one for its
platform layer was left to M6d.10 ([ADR-0195](0195-a-series-of-headless-compositors.md)). The series is
Yuna, sway, KWin, Mutter and X11 through Xvfb ([ADR-0337](0337-yuna-in-westons-place.md)).

- Of the 27 rows of [`compositors.md`](../compositors.md), 12 are uwui's host's; the others tell what the
  engine does through winit in each: decorations, scale, cursor, clipboard, a minimized game, agents'
  sessions at rest.
- The engine moves onto uwui's windowing layer at a port before uwui's 1.0, Linux first, each platform once
  it passes the engine's tests
  ([ADR-0279](0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).
- The engine's own checks and measures use the series' input too, `scripts/compositor-input.py`. Of its 825
  lines, some 230 drive input methods, for uwui's tests alone.
- The engine changes its commit of uwui at the end of uwui's stages, and between them for a fix that it
  needs ([ADR-0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).

## Decision

The owner's decision of 2026-12-26.

**The engine keeps a series on the same five compositors, for its own rows.** `docs/compositors.md` stays
here with them; those of uwui's host leave for uwui's page of platforms
([ADR-0393](0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md)).

**Each repository has its own copy of the tools,** without what only the other uses. Nothing keeps the
copies alike: they may drift.

**It is judged again as the engine's port moves Linux onto uwui's layer.** The rows of the engine's series
are then compared before and after.

## Alternatives considered

- **The tools in uwui's repository alone,** the engine running those of the commit that it names: nothing
  written twice, but a key missing from a test would wait for the end of a stage of uwui's, or ask a port;
  and the scripts, which build both sides' programs, would first be cut in two.
- **Yuna alone for the engine,** counting on uwui's series: the least to keep, but uwui's series never runs
  winit, and a fault of the editor's in GNOME or KDE would go unseen.

## Consequences

- Some 600 lines of the input's tool, and what starts the compositors, exist twice until the port.
- A fault of the tools found in one repository is told to the other by hand.
- Each repository's CI runs its own rows alone; M6d.11 measures both.

## Validation and reconsideration

Read: the series' scripts, its workflow and its table. No document dates the port of the engine's layer: it
is dated when the engine's first port onto uwui is planned. Another decision is justified if the copies cost
the same mend several times before the port.
