# A save's file, and what an update keeps

Concerns: `crates/slime-world/src/document.rs`, `games/hunnawood/src/saves.rs`, `games/open-world-rules/src/saves.rs`, `crates/slime-files`

How a save's file is versioned, written and refused, and what an update of a game must never break. It concerns whoever
changes the format of saves in `slime-world`, or makes a game that saves. What a save holds of a run is in [What a save
holds](saves.md).

## The format

- **A save is TOML text of limited size** (`slime_serialize::MAX_SIZE`): saving refuses a larger one.
  ([ADR-0087](../../adr/0087-the-worlds-documents.md))
- **A save says its layout,** the version of how its sections are written. The reader takes every layout from 5 to its
  own, each upgraded to the next in turn, and refuses any other (`DocumentError::Layout`), for the game to set it aside.
  ([ADR-0288](../../adr/0288-saves-migrated-from-their-layout-5-on.md))
- **A change of the layout comes with its upgrade** from the layout before, and with a fixture of that layout, which CI
  loads. Without them it does not pass review, even before the engine's 1.0.
  ([ADR-0288](../../adr/0288-saves-migrated-from-their-layout-5-on.md))
- **A save begins with what the game says of it,** `about`: keys and texts that the engine does not interpret.
  `World::about` reads them without loading the save, so that a game knows whether it can load it, or lists its saves.
  ([ADR-0088](../../adr/0088-saving-and-resuming-a-run.md))
- **What the program does not know,** a type, a field, a section, is left out of a load with a warning
  (`Loaded::warnings`), and lost if the game then saves.
  ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))

## *Hunna Wood*'s save

The rules of the sample game, `games/hunnawood`:

- **The run goes on from one session to the next:** the game saves when the player quits and resumes when it starts,
  from one file in the user's data directory. `--new` starts a new run, whose first save writes over the one before;
  `--save <file>` names another file. ([ADR-0081](../../adr/0081-stage-5a-the-world.md),
  [ADR-0088](../../adr/0088-saving-and-resuming-a-run.md))
- **A save is checked before it is resumed.** It can be read; no later version of the game wrote it; it was made on the
  present layout of the zone, the game's level, where its colliders and markers stand; it holds nothing unknown; the
  game can be played from it. Changes that a load set aside do not stop it.
  ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))
- **A save not resumed is set aside, never written over:** renamed under a name that says why, never in place of one set
  aside before; a new run starts. One that can be neither resumed nor renamed stays, and the run is not saved.
  ([ADR-0088](../../adr/0088-saving-and-resuming-a-run.md),
  [ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))
- **One copy of the game at a time holds the save** (`slime_files::HeldFile`), and writes it whole or not at all
  (`slime_files::write`). Another copy plays a run that it does not save.
  ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md),
  [ADR-0297](../../adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md))
- **The checks never touch the user's save.** They run the game with a data directory of their own, and `--new`, or
  `--save` on a copy of the fixture. ([ADR-0088](../../adr/0088-saving-and-resuming-a-run.md))
- **The save kept as a fixture,** `games/hunnawood/fixtures/save.toml`, is resumed by a test in every later version.
  Until the game's first release, it may be made again: when the zone's layout changes, in the commit that changes it.
  ([ADR-0088](../../adr/0088-saving-and-resuming-a-run.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))

## The open world's save

`games/open-world` follows the same rules, in a folder of its own, but for three:

- **A save is resumed whatever changed in the place since,** [as it is being made](test-game-open-world.md#its-code).
- **Its save kept as a fixture,** `games/open-world-rules/fixtures/save.toml`, is resumed and its run finished by a test (`tests/played.rs`). As such a save is resumed whatever changed, it is never made again.
- **A run that cannot be saved says so on the screen,** and the program ends in an error if that is still so as it stops: a player who
  reads no log must know.

## The user's data

- **Before the engine's 1.0, any API may break, the user's data never:** levels, saves, dock layouts and key bindings
  are migrated. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0288](../../adr/0288-saves-migrated-from-their-layout-5-on.md))

## Not built yet

### A new file

At [M7.6](../../plan/m7.6.md), part 4:

- **A save is compact, no longer text.** A tool shows it as text, for people and for agents.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **It is made of parts, all of one same step:** a region, a person, the story's facts. A part is read, checked and put
  back alone. One put back alone, or written alone, as at once after a death, says so to the game, which decides what
  happens to what had passed between it and the others since.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **It is copied between two steps, then written in the background,** whole or not at all.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **Its end is marked:** a save cut short is refused. Until then, one cut between two sections loads what it holds
  without an error, which only a file written whole prevents.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **What a version does not know, or cannot place, is kept whole and written back,** with the version that wrote it: a
  component, a field, a piece of a mod that is absent. It is kept by the means that [the editor's
  levels](../../plan/m6c.6a2b.md) will use.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **Saves of layout 5 on are converted,** the old file kept beside.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))

### From a game's first release

No game on the engine has had its first release.

- **An update of a game never breaks what its players made:** saves; characters and other creations; the story's
  choices; a car's settings; key bindings; ghosts and races kept, which hold poses. They are converted for ever; cooked
  data is made again. ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A game keeps a fixture of each version shipped,** and CI loads them all. From Stage 9b, part 1, CI also checks
  persisted reflected schemas and fails when a layout changes without a version bump and migration fixture (owner,
  2026-12-30; [solo production](solo-production.md#game-feel-repro-capture-saves-post-launch-and-official-modules)).
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A change of the engine that would break a shipped game's saves** comes with the upgrade that brings them forward,
  even before the engine's 1.0. ([ADR-0100](../../adr/0100-updates-of-shipped-games.md))

## See also

- [What a save holds](saves.md)
- [The files read and written](files-read.md): damaged files, and how a file is written safely
- [Documents: text, binary, versions, bounds](serialization.md)
- [Reflection](reflection.md): the version and the upgrade of a component's type
- [A simulation and a presentation](simulation.md): recordings, and the return to an earlier step
