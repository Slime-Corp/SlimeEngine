# Audits, releases and the radar

How a milestone, a stage and a release are examined, and how the project learns of what changed outside it. For whoever plans
or closes one of them.

## In force

### Three examinations

- **A review closes each milestone:** its changes, against [`AGENTS.md`](../../../AGENTS.md), the ADRs and the
  [quality bar](quality-bar.md). ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **An audit closes each stage,** in a milestone of its own before the stage's release: the whole engine, in every dimension
  below. A review sees one milestone's changes, not what the milestones do together.
  ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **An audit comes before each release:** the stage's, and [the release's checklist](#a-release).
  ([ADR-0177](../../adr/0177-audits-and-releases.md))

### A stage's audit

- **Its dimensions:** correctness; edge cases, from empty and huge to malformed, interrupted and concurrent; performance, every
  budget of the quality bar measured again; resources at rest; security and privacy; the safety of the user's data, its
  formats versioned, their migrations tested, its writes atomic; tests, each of which must fail when what it names breaks,
  checked by *mutation*, the code broken on purpose, with `cargo-mutants`; readability; documentation; dependencies;
  accessibility; debt. ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **What it examines is written first:** its scope, its dimensions and its commit.
  ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **One reviewing agent for each dimension,** with fresh eyes, on the strongest model available. It is given the code and the
  bar, never the conclusions expected. ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **A finding counts once verified:** by a test that fails, a measurement, or the exact line and the reasoning. One that is
  not verified is dropped, or marked a doubt. ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **Findings are ranked:** data lost, a crash or a breach first, then wrong behaviour, then a budget missed, then readability
  and documentation. ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **The owner decides the fixes that change direction,** one at a time. The others are planned.
  ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **Its record** is `docs/audits/YYYY-MM-DD-<scope>.md`: the scope, the findings, the decisions and what was fixed. What stays
  open goes to [`debt.md`](../../debt.md). The folder comes with the first such audit, Stage 6d's, at
  [M6d.12](../../stage-6d.md#m6d12--the-audit-of-stage-6d). ([ADR-0177](../../adr/0177-audits-and-releases.md))

### A release

- **Its checklist:** the changelog; the version; the update from the previous release tested, its user's data, saves, levels,
  layouts and keys opened by the new one; the programs' debug symbols kept beside the release, so that a crash report's
  backtrace can be read; the programs run on each platform. ([ADR-0177](../../adr/0177-audits-and-releases.md))

### The dependencies

- **At each stage's end,** the dependencies and `flake.lock` are updated, each in a commit of its own. A reading of the radar
  comes first, and says which major versions to take. ([ADR-0177](../../adr/0177-audits-and-releases.md),
  [ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))

### The radar

- **A reading of the radar** is a session of its own that reads what changed outside the project since the last one, judges
  each change for the engine and uwui, and records its verdicts. It changes no code. One reading covers both while they share
  this repository.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **When:** at each stage's audit, before the dependencies are updated, and at most two months after the last reading,
  whichever comes first. It ends by writing the next one's date in [`PLAN.md`](../../PLAN.md#current)'s *Current*.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **It reads primary sources alone,** release notes, changelogs and specifications, each linked in the record.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **It covers:**
  - Rust: its stable releases, Cargo, Clippy, rustfmt, the edition;
  - each crate that `cargo update --dry-run --verbose` shows with a newer version, majors included, with the notes of those
    that shape the architecture: wgpu, naga, winit, accesskit and its adapters, parley, fontique, swash, taffy, rmcp and the
    Model Context Protocol, tokio; and `flake.lock`'s inputs;
  - the platforms: Vulkan's extensions, Mesa's drivers, lavapipe among them; Direct3D 12 and its Agility SDK; Metal; WebGPU;
    wgpu's experimental features that the roadmap waits for (rays, mesh shaders, bindless resources); Wayland's protocols and
    the compositors of [`compositors.md`](../../compositors.md); Windows and macOS; screen readers' services; HDR and colour
    management;
  - the techniques of the stage in progress and of the next one, when they build techniques.

  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **A technique is described in its own terms.** Engines and games are named only as benches of measure, where
  [the market's page](market.md) allows it.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **A verdict takes one line:** what is new; what it gives the project, measured or expected; then *adopt now*, in a milestone
  of its own; *adopt at* a named milestone or stage; *wait*, with what would change it; or *not for this project*, with why.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **A verdict counts once checked** by the session's lead against its source, as an audit's findings are. The sources are
  gathered by the web-research role of `delegate`, the skill by which the project's agents hand over work, which keeps them.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **The owner decides a verdict that changes direction:** a dependency added or replaced, a platform, an architecture, a format,
  the roadmap. Each is put to them one at a time, with its options. The reading takes the others, and states them. A new
  dependency or version still passes [its own rules](dependencies.md).
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))
- **Its record** is `docs/radar/YYYY-MM-DD.md`: its scope, its sources, its verdicts. A verdict's work goes to its home, which
  the record links: a milestone's plan, *Ideas waiting for their milestone* in `PLAN.md`, `debt.md`, or an ADR. One for a stage
  not yet planned stays in the record: each stage's planning reads the records since the last stage began.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))

## Decided, not built

- **`cargo-mutants`** enters the development shell, [`dependencies.md`](../../dependencies.md) and
  [`CONTRIBUTING.md`](../../../CONTRIBUTING.md) with Stage 6c's audit,
  [M6c.Q5](../../stage-6c.md#m6cq5--the-audit-of-stage-6c). ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **The release's checklist** joins [`CONTRIBUTING.md`](../../../CONTRIBUTING.md#releasing), "Releasing", with the release of
  0.7, [M6c.9](../../stage-6c.md#m6c9--windows-check-documentation-release-07). Until then it stands above alone.
  ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **Packages signed and built reproducibly** come at [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10);
  until then they are debt. ([ADR-0177](../../adr/0177-audits-and-releases.md))
- **After 1.0, the checklist gains** the façade, [the part of the engine's API promised stable](aims.md), checked by a tool, and
  the fixes carried to the previous minor version. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **After [M6d.11](../../stage-6d.md#m6d11--the-move),** each repository keeps its own radar;
  [M6d.10b](../../stage-6d.md#m6d10b--uwuis-first-stage-planned) plans uwui's.
  ([ADR-0323](../../adr/0323-a-radar-of-what-is-new-read-at-each-stages-audit-and-at-most-two-months-apart.md))

## See also

- [The quality bar](quality-bar.md): the budgets that an audit measures again
- [The toolchain, dependencies and their licences](dependencies.md)
- [The engine's stages and releases still to come](stages.md)
