# Solo production: provenance, checks, narrative and audio

Concerns: `crates/slime-cook`, `crates/slime-editor`, `docs/ROADMAP.md`, `docs/quality-bar.md`

How a solo creator or small team keeps track of tens of thousands of assets, licences, story lines, audio mix, game feel and
post-launch crashes without slowing the editor or inflating Stage 9b. All rules below were decided on 2026-12-30.

## Boundaries that hold today

- **No mandatory cloud services, permanently (owner, 2026-12-30):** the engine and editor send nothing over the network of
  their own accord, and solo production tools never require a cloud service.
- **External authoring tools stay outside the engine (owner, 2026-12-30):** modelling, sculpting, retopology, garment pattern
  drafting and photogrammetry stay in Blender and dedicated tools, never rewritten inside the engine.

## Not built yet

### Provenance, status and three-tier checks

Foundations in [M6c.7](../../plan/m6c.7.md) and [M7.3](../../plan/m7.3.md); complete at
[Stage 9b](../../ROADMAP.md#stage-9b--content-production--011), part 1:

- **`<file>.meta` stays strictly for identity and importer settings (owner, 2026-12-30)**
  ([its rules](cooking.md#the-identity-of-an-asset)). Mutable workflow state, tags, notes and rights never enter `.meta`: at
  100,000 assets, editing them there would churn identity files, trigger unnecessary recooks, miss embedded glTF sub-assets
  and break [the editor's warm start](../../quality-bar.md#budgets). Refused: storing status, tags or provenance inside
  `<file>.meta`.
- **Provenance and rights live in pack- or folder-level manifests (owner, 2026-12-30),** generalising
  [the sample game's source list](cooking.md#the-sample-games-source-assets): licence, usage restrictions (such as
  no-AI-training clauses) and an optional AI-generated flag. At packaging (Stage 9b, part 1), they generate both the required
  licence notices and an optional storefront AI-disclosure report.
- **Editorial status and dependencies live in a separate index (owner, 2026-12-30),** never hashed by `slime-cook` and never
  shipped in games: completion state (*blockout*, *draft*, *needs-polish*, *final*) and notes so a solo creator can resume
  after months, plus incremental reverse-dependency queries ("which levels or quests use this asset?") and orphan source
  detection derived from the cooked manifest.
- **Whole-game verification runs in three tiers (owner, 2026-12-30),** so neither editor startup nor
  [CI's job budget](../../quality-bar.md#budgets) breaks at scale:
  1. *Incremental cooker checks:* broken references, missing rights records, and game-configured technical checks (scale,
     pivot, texel density, physically plausible material ranges — never universal hardcoded thresholds).
  2. *Fast manifest and graph checks:* orphan sources, leftover draft or blockout assets in shippable levels, stale dialogue
     and translations.
  3. *Heavy or nightly headless runs:* navigation islands, floating props, full save-compatibility matrices.
  Refused: one monolithic scanner run at startup or on every push.
- **Human hours per accepted asset (owner, 2026-12-30)** (including retakes and integration) are recorded in
  [the creation bench](../../quality-bar.md#budgets) so solo scope rests on measured cost.

### Narrative, scratch voices, translations and lighting per shot

At Stage 9b, part 3, extending the planned writer's tool, world's bible, Fluent tables and sequencer:

- **Every dialogue line tracks staleness by content hash (owner, 2026-12-30),** wired to the line identifier in
  [performances](capture.md#format-hooks-at-stage-7): editing a line flags stale voice takes, lip-sync and translations, and
  distinguishes draft voices from final ones.
- **Scratch voices record inside the editor against the script (owner, 2026-12-30),** with a pluggable out-of-process hook
  for a local draft voice model (chosen at Stage 9b's start). Swapping a draft line for a final take keeps all anchored
  gesture marks intact.
- **The world's bible holds structured facts (owner, 2026-12-30)** (validity window, witnesses, source quest) checked
  deterministically for contradictions and impossible preconditions beside branch reachability, and exposed to agents for
  lore audits. Translation checks also verify glossaries and translated text or audio duration against scene timing.
- **Sequencer shots carry local light rigs and look overrides (owner, 2026-12-30)** so character faces stay readable in
  dynamic day-night worlds.

### Audio mix basics and procedural sound

- **Automatic loudness hygiene and bus ducking come in Stages 7 and 9b (owner, 2026-12-30):** cooker-side clip loudness
  normalisation, loudness metering (LUFS), declarative bus-ducking rules (dialogue ducks music and effects cleanly) and
  per-scene mix snapshots.
- **The procedural sound graph moves to [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10)
  (owner, 2026-12-30),** beside the full sound editor, with strict voice CPU caps and pre-baked variant buffers to hold the
  Steam Deck's audio budget. Refused: adding a full synthesis graph to Stage 9b.

### Game feel, repro capture, saves, post-launch and official modules

- **Live parameter replay on dev rewind and one-button repro capture (owner, 2026-12-30)** (Stages 7–8): on
  [M7.6](../../plan/m7.6.md)'s development rewind, editing a gameplay parameter replays the last seconds immediately for
  rapid feel tuning; a single command dumps save state, seed, recent inputs, screenshot and note into a minimal reproduction
  bundle for agents.
- **Save-schema diff check in CI (owner, 2026-12-30)** (Stage 9b, part 1): CI fails whenever a persisted reflected type
  changes layout without a version bump and a migration fixture ([save files](save-files.md#from-a-games-first-release)).
- **Crash symbolication and deduplication CLI (owner, 2026-12-30)** (Stage 11): turns player-submitted crash reports into
  grouped, reproducible tickets that one person and agents can triage.
- **Official modules born in games first (owner, 2026-12-30; ADR-0348):** automated dialogue camera staging, local or
  consented playtest heatmaps (never default telemetry) and per-game balance aggregators over headless `slime-sim` runs start
  in games and become official modules once a second game needs them.

## See also

- [Solo motion capture, contacts and animation scaling](capture.md)
- [What SlimeEngine is for](aims.md): neutral stance on how games author their source assets
- [The asset pipeline](cooking.md); [What the engine's systems promise](promises.md)
