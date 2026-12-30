# Solo motion capture, contacts and animation scaling

Concerns: `crates/slime-editor`, `crates/slime-world`, `docs/ROADMAP.md`, `docs/plan/m7.10.md`

How one person captures and assembles multi-character performances on consumer hardware without mandatory cloud services, how
the engine scales locomotion and clothing for a solo creator, and where the boundary sits between the engine and offline
vision tools. All of this was decided on 2026-12-30 and comes with Stage 7 (format hooks only) and Stage 9b, part 2.

## Not built yet

### Format hooks at Stage 7

At [M7.10](../../plan/m7.10.md), with zero capture code or solver in Stage 7:

- **Four optional format hooks are reserved in [the performance scene file](characters.md#a-performance) (owner, 2026-12-30)**
  so Stage 9b never forces a breaking format rewrite:
  1. a three-level layer provenance slot (*raw take* → *derived or generated* → *hand retouch*), naming a source take;
  2. structured contact constraints on marks (start and end, two targets of actor/bone or prop/socket, lead or follow role),
     with unknown constraint forms kept intact;
  3. rigid prop tracks (a cup, a sword, a chair) beside humanoid actors in the same scene file;
  4. an optional dialogue line identifier and source hash on voice tracks.
  Refused: deferring these format hooks to Stage 9b and migrating files written at M7.10.

### Solo capture in the editor

At [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011), part 2 (amends ADR-0239, which kept all capture sessions
outside the engine):

- **The editor owns solo multi-take sessions and local source ingestion (owner, 2026-12-30):** one actor plays several
  characters sequentially in one calibrated room frame, keeping raw skeletal takes untouched while solved motion is derived
  from them, with direct ingestion of local sources (BVH, local sensor suits over Open Sound Control and Virtual Motion
  Capture, generic pose tracks). Refused: keeping capture sessions entirely outside the editor, which leaves no unified way
  to act against the real scene and breaks cross-take contacts.
- **Cross-take contacts and prop grasps are solved in the engine (owner, 2026-12-30):** a contact constraint solver
  (full-body inverse kinematics, root warp, lead/follow) runs after capture and again after retargeting onto unlike body
  proportions, paired with authored hand-grasp sockets on props so occluded fingers in video never block clean grabs.
- **Prior takes play back as 3D characters on a screen facing the play area (owner, 2026-12-30),** with audio cues in
  headphones and physical floor marks, keeping the face unobstructed for facial capture. Virtual reality playback through
  OpenXR stays in the [horizon](../../ROADMAP.md#horizon), after Stage 9c. Refused: advancing OpenXR into Stage 9b, which
  adds a stage detour and hides the upper face; and audio-only with no visual option.
- **Legal review gates live visual replay during capture (owner, 2026-12-30):** before building live visual replay of an
  earlier take beside a live capture, counsel must read US patent 10885691 (active until 2038) and any foreign equivalents.
  If risk is found, solo capture falls back to audio cues and floor marks during takes, with 3D review between takes.
- **Raw capture video stays outside version control (owner, 2026-12-30):** multi-camera video weighs tens of terabytes over
  a large narrative game. Only lightweight raw skeletal takes are versioned; raw video is kept in an external archive
  referenced by content hash and is never required to cook or build a game.

### Offline companion bridge for video and heavy models

At Stage 9b, part 2:

- **Multi-camera consumer video reconstruction lives in a swappable offline companion tool (owner, 2026-12-30),** outside the
  engine core, never shipped in games, and run out-of-process so heavy inference never crowds the editor's memory on the
  modest tier. It covers video decoding (already [kept external for good](independence.md#the-boundary)), variable-frame-rate
  synchronisation (claps at start and end plus per-frame timestamps), camera calibration, prop marker tracking and heavy
  video/face models. Refused: writing the full multi-camera vision and model stack inside the engine core, which inflates
  Stage 9b, couples the engine to fast-churning models, and still needs external video decoding.
- **A small measured trial precedes any heavy vision commitment (owner, 2026-12-30):** at Stage 9b's start, one real-room
  trial (portrait consumer cameras in a 2×2 to 3×3 m room plus a tracked prop on the owner's GPU) measures contact error,
  jitter and cleanup time before committing to custom calibration or video pipelines.
- **Models integrated in engine tools keep strict commercial licences, clean training-data rules and any-vendor GPU support
  (owner, 2026-12-30):** per [dependencies](dependencies.md#fonts-and-learned-models) and [learned
  models](light-ahead.md#learned-models), non-commercial body models or weights whose licence forbids commercial games never
  enter engine tools. Specific models are chosen at Stage 9b's start, never frozen earlier.

### Locomotion scaling and garments

At Stage 9b, part 2:

- **Locomotion and combat libraries scale procedurally (owner, 2026-12-30):** a small room fits standing acting, not running,
  jumping or combat. Stage 9b's animation tools include a coverage analyser for motion matching (finding missing speeds,
  turns and slopes), procedural stride, orientation and slope warping, and clip mirroring so a compact clean library covers
  full movement.
- **Character-creator garments bake at creation or load time (owner, 2026-12-30):** skin-hiding masks and garment fitting
  across body recipes bake into standard skinned meshes when a character is created or loaded, never as extra per-frame crowd
  deformation, to protect Steam Deck frame budgets. Base garment variants per body family are authored externally (Blender or
  garment tools). Refused: real-time per-NPC garment fitting across dense crowds.

## See also

- [Characters and performances](characters.md): the shared skeleton, face controls and scene file
- [Solo production, provenance and checks](solo-production.md): asset tracking, narrative loop and audio
- [Worlds by density, and how content is made](worlds-content.md): what stays outside the engine
