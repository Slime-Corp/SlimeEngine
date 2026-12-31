# Characters, performances and what the runtime's files hold

Concerns: `crates/slime-cook/src/gltf_import.rs`, `crates/slime-world`, `docs/minutes-of-play.md`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How a character is made and acts, and the units, axes and names that every file of the engine shares. A *performance* is
how characters act a moment: voice, face, gaze, hands and body. Of this, only the units, the axes, a body's front and former names are
built; the milestones named are [Stage 7's](../../PLAN.md#what-follows).

- **Units:** metres, kilograms, seconds, radians, newtons, decibels, hertz; candelas and lux for [light](lights.md); beats
  for music. An importer turns any other measure. An editor may show degrees.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **Axes:** glTF's, right-handed, +Y up. A camera and a light look along −Z.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **A body faces +Z,** as the person of `games/open-world`. *Hunna Wood*'s hero faces −Z until that game leaves.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **A name once shipped is never given to another thing.** One that is replaced keeps its
  [former names](reflection.md). A renamed node of a glTF file has nowhere to say its own ([known debt](../../debt.md)):
  to settle before a clip names one.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))

## Not built yet

### What files name

- **A 2D game writes how many pixels make a metre,** a power of two, so that a whole pixel is exact.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **A curve names what it moves** by a type and its field, `Light.intensity`, with the type's version, so that its upgrades
  reach the curve; or by the name of a control of the face.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **Each triangle of a physics shape names a surface,** wet stone or thick glass, at M7.8. One table of the game has a
  column for each system that reads it: friction, a step's sound, whether it burns. A new system changes no shape.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))

### The skeleton

With [clips](../../plan/m7.5b.md), M7.5b, then in a game at M7.10.

- **A person has, or maps its own bones onto, a list of 55 named bones and a root,** those of VRM 1.0, an open format of
  avatars. Fifteen are required: hips, spine, head, and on each side the upper and lower leg, foot, upper and lower arm,
  hand. A character keeps its own skeleton, with any bones beside. The editor proposes the map, a person corrects it; a
  listed bone may map to several.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))
- **Another kind of body,** a horse, gets its own list when a game needs it. One that follows no list has its own clips.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))
- **At rest, a listed bone's +Y points to its child, and it bends about +X.** A file names a bone by its
  entity, then by the list's name, or by the bone's own when it is not in the list.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md),
  [ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **A clip** moves rotations, translations, scales by axis that children do not inherit, and choices of image. Its keys are
  held, linear or curved: a pose held for several images stays so. It says whether its travel follows the height of the
  hips, and, if it adds to a pose, to which one. It never moves the list's eyes and jaw, which gaze and face hold. Contacts
  of feet and hands, and events, are written beside its source, not in the cooked clip.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))

### The face

At M7.10. These names, and those of the bones, may change until the first game ships.

- **Intents drive controls.** An *intent* is what a face expresses: seven emotions, fifteen mouths of speech, blinking. A
  *control* is one movement, named after a muscle, one of the 61 that the ADR lists. Each character maps them to its bones,
  shapes, textures, drawn mouths or shadows. An intent keeps, weakens or replaces speech, blinking and gaze, and says so for
  each. The gaze is apart: a point or a direction, never a shape.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))
- **A character fills what it has.** A control of its own names the common one that plays where it is missing. For a drawn
  face, the map turns values into one choice, held a least time.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))
- **Other systems' names,** such as ARKit's, are read through a table, and never are the format.
  ([ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md),
  [ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))

### A performance

- **One system serves every style,** realistic or drawn. A track, for the body, gestures, hands, gaze, face or secondary
  motion, holds values that add, choices that exclude each other, or events. It is filled by hand, from a voice and its
  text, a camera or motion capture, and replaced alone.
  ([ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md))
- **One file holds a scene,** with all its actors and the place that they share, reserving [four optional format hooks at
  M7.10](capture.md#format-hooks-at-stage-7) for solo capture, contacts, props and dialogue lines (owner, 2026-12-30). A
  gesture hangs there on a *mark*, a word, a contact or a pause, at a distance in seconds: a voice recorded again more slowly
  carries it along. The editor shows seconds too.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))
- **What a hand corrected is a layer of its own** over what was generated: it can be hidden or compared, and is kept when
  what is under it is made again. A correction whose mark is gone is set aside and shown, never placed at random.
  ([ADR-0370](../../adr/0370-a-list-of-bones-a-faces-intents-and-controls-and-the-file-of-a-performance.md))

### Making characters

At [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011), but the first rule, at M7.10.

- **A character is a component, not a file format:** a base, parameters by name, parts by asset, colours. Every value is
  written, even one left as it was, so that a new default changes nobody. An unknown name is kept and set aside. Saves and
  the network carry it. A car is written so too.
  ([ADR-0371](../../adr/0371-what-the-files-of-the-runtime-hold-units-names-surfaces-a-characters-recipe.md))
- **Who makes what.** Blender: the model, the rig, animation from nothing. The engine: a first performance from the voice
  and the text, and what lives by itself, blinks, breath, hair. The editor: its retouching, in the scene. Players, and
  those who fill a world, have a *creator* that edits a character's parameters. The engine's add-ons for Blender stay apart
  from its code, under the licence that Blender asks of them.
  ([ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md))
- **Faces come from people captured or from artists,** never from a library of the engine's. The way from a person scanned
  or sculpted to a character is decided at the start of Stage 9b.
  ([ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md))
- **A body's capture,** from a video, a suit of sensors or an optical studio's files, is imported and cleaned in the editor,
  extended on 2026-12-30 by [solo multi-take capture](capture.md) (owner; amends
  [ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md)).
- **Voices.** Games are written and voiced in English first. A synthetic voice serves drafts, tried on the owner's AMD card
  first. Models in engine tools keep [strict licences and training-data rules](dependencies.md#fonts-and-learned-models);
  for a game's shipped voices, the engine imposes no consent-proof gate and judges by the quality bar alone (owner,
  2026-12-30; amends [ADR-0347](../../adr/0347-one-performance-system-for-every-style-characters-made-in-blender-acted-and-retouched-in-the-engine.md)).
- **Language models write, in tools, variants of lines and reactions,** which authors read and freeze. Those that a game may
  let speak [in play](promises.md#sound-fights-characters) use a server only through the game's own services.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))

## See also

- [Solo motion capture, contacts and animation scaling](capture.md): M7.10 format hooks, multi-take solo sessions, cross-take contacts and garments
- [Solo production](solo-production.md): dialogue line staleness and scratch voices
- [Transforms and the hierarchy](transforms.md#not-built-yet): a skeleton is not made of entities
- [Light, geometry and learned models](light-ahead.md): what runs a model in play
