# 0323. A radar of what is new, read at each stage's audit and at most two months apart

- Status: Accepted
- Date: 2026-12-13

## Context

The engine and uwui aim at the top of their fields, and that top moves: a new Rust each six weeks,
a new major version of wgpu every few months, Wayland protocols, Vulkan extensions, Direct3D 12's
features, HDR and colour management, accessibility services, the protocol that agents speak. The
architecture keeps such changes local: each fast-moving dependency is wrapped by one or two crates,
and the quality bar holds a scenario for its new major version
([`ROADMAP.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/ROADMAP.md#architecture-and-stability)). Being able to take a change is not
knowing that it came.

Today the project learns of what is new by chance. Rust 1.100 was taken because a session noticed
it ([ADR-0304](0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)).
[ADR-0177](0177-audits-and-releases.md) updates the dependencies at each stage's end, within their
declared versions, and reads nothing of what a new major version or a platform brings. On
2026-12-13, `cargo update --dry-run --verbose` named parley 0.14 and taffy 0.16, two majors above
the workspace's, which no document mentioned.

The owner decided on 2026-12-13 that the project reads what is new on a fixed schedule.

## Decision

**A reading of the radar.** A session of its own reads what changed outside the project since the
last reading, judges each change for the engine and uwui, and records its verdicts. It changes no
code: its verdicts become work in their homes.

**When.** At each stage's audit, before ADR-0177's update of the dependencies, and at most two
months after the last reading, whichever comes first. The date of the next reading is in
[`PLAN.md`](../PLAN.md)'s *Current*, which every session reads. The first reading was made on
2026-12-13 ([its record](../radar/2026-12-13.md)).

**What it reads.** The primary sources alone, each linked in the record: release notes, changelogs,
specifications.

- Rust: the stable releases, Cargo, Clippy and rustfmt; the edition.
- The dependencies: each crate that `cargo update --dry-run --verbose` shows with a newer
  version, majors included; the notes of each one that shapes the architecture (wgpu and naga,
  winit, accesskit and its adapters, parley, fontique and swash, taffy, rmcp and the Model Context
  Protocol, tokio); `flake.lock`'s inputs.
- The platforms: Vulkan's extensions and Mesa's drivers, lavapipe among them; Direct3D 12 and its
  Agility SDK; Metal; WebGPU; wgpu's experimental features that the roadmap waits for (rays, mesh
  shaders, bindless resources); Wayland's protocols and the compositors of
  [`compositors.md`](../compositors.md); Windows and macOS; screen readers' services; HDR and
  colour management.
- The techniques of the stage in progress and of the next one, when they build techniques,
  described in their own terms:
  engines and games are named only as benches of measure, where
  [ADR-0215](0215-the-engine-measured-against-the-market.md) allows it.

**Each verdict, one line.** What is new; what it gives the project, measured or expected; then one
of: *adopt now*, a milestone of its own as R1 was; *adopt at* a named milestone or stage; *wait*,
with what would change it (stable in wgpu, shipped by Mesa, a measure); *not for this project*,
with why. A verdict that changes direction (a dependency added or replaced, a platform, an
architecture, a format, the roadmap) is put to the owner, one at a time, with its options; the
others the reading takes, and states. A new dependency still passes
[ADR-0006](0006-dependency-policy.md)'s admission, and a new version waits three days
(ADR-0304).

**Where.** Each reading in `docs/radar/YYYY-MM-DD.md`: its scope, its sources, its verdicts. A
verdict's work goes to its home, which the record links: a milestone's plan, *Ideas waiting for
their milestone* in `PLAN.md`, [`debt.md`](../debt.md), or an ADR. A verdict for a stage not yet
planned stays in the record: each stage's planning reads the records since the last stage began.
The reading ends by writing the next one's date in `PLAN.md`.

**How.** The sources are gathered through the `delegate` skill's web-research role, which keeps
them; the lead verifies each verdict against its source before it counts, as an audit's findings.

**uwui.** One reading covers both while they share this repository. After the move (M6d.11), each
repository keeps its own radar; M6d.10b plans uwui's.

## Alternatives considered

- **Reading when a need comes, as before:** costs nothing, but a change is found late or never, and
  the gap to the current versions grows until a costly jump.
- **A bot that opens a pull request for each new version (Dependabot, Renovate):** automatic, but it
  sees crates alone, not platforms or techniques; it judges nothing, and adds a service with
  write access to the repository.
- **At each stage's audit alone:** no session apart, but a stage lasts months; a security fix, a
  feature or a deprecation would wait for it.
- **Each month:** sooner, but a session a month for a stream of changes that rarely asks for one.

## Consequences

- A session at least every two months, and at each stage's end, reads instead of building.
- The project knows, with sources, which new versions and features it takes, when, and why it
  leaves the others.
- `docs/radar/` gains one file a reading, as `docs/audits/` one an audit.
- The update of the dependencies at a stage's end (ADR-0177) follows a reading, which says which
  majors to take.

## Validation and reconsideration

Checked: `cargo update --dry-run --verbose` names the newer versions above the declared ones, and
their age, without changing `Cargo.lock`. Proposing another decision is justified if two readings
in a row find nothing to adopt (the period lengthens), or if a change that mattered was found
between readings (it shortens).
