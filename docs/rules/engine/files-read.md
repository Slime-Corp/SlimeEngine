# The files read and written

Concerns: `crates/slime-files`, `crates/slime-serialize`, `crates/slime-assets`, `crates/slime-editor/src/level.rs`,
`crates/slime-editor/src/saving.rs`

What the engine promises when a file that it reads is damaged or edited, and how it writes those that the user cannot get
back. It concerns every crate that reads a file from outside the program, and whatever writes one for the user, through
`slime-files`.

## The promise

- **The files:** *cooked data*, which a game loads, and the manifest that lists it; saves; scene files; source assets and
  their metadata files (`.meta`). Any of them may be damaged, edited by a player, or made by a tool with a bug, the
  engine's own cooker of another version included. ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **None of them may make the program panic, hang, exhaust its memory, or lose the player's progress.** Each gives a clear
  error, which names the file and, where the reader can tell, what in it is wrong. The program stays in a safe state: an
  asset refused is not drawn, a save refused is set aside, and neither is applied in part.
  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **What a tool sends** on the [development channel](engine-channel.md) is held to it too: bytes from a connection never
  make the game panic, hang or exhaust its memory, and a defect there is ranked as below.
  ([ADR-0122](../../adr/0122-the-development-channel.md))
- **Not covered:** an attacker who tries to run code through a file; the network, which the engine does not have yet; a
  game's own code, and the engine's API used against its rustdoc. Mods are not isolated from the program: a file that meets
  these rules may still make a game do what its own rules allow. A game that ships mods that it does not trust, or reads
  files from the network, needs more: isolation, and rules against an attacker.
  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **Damage that leaves a file readable is not found:** a texel or a number changed within its range draws wrong. Checksums
  may come later beside these rules, never in their place: a bad file can have a right one.
  ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md),
  [ADR-0096](../../adr/0096-the-files-the-engine-reads.md))

## Writing a reader

- **It checks before it uses.** A value that came from a file is never something that the program guarantees: it is checked
  where it enters, and refused with an error, never a panic. Panics are for the program's own bugs.
  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **It is bounded by the file's size.** Before it allocates, it bounds the memory that the file can make it take, and its
  time, linear in that size. A limit on the file's size or on its count of entities is not enough: a small file can ask for
  gigabytes. One reader still takes more time than that ([known debt](../../debt.md)).
  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **It comes with its tests of damaged input,** through the helper that the engine's crates share,
  `crates/slime-assets/tests/common/damage.rs`: a valid file cut at every byte, each byte changed, copies changed at random
  from a fixed seed. No read may panic or take too long.
  ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **Its rustdoc says** what it bounds and what it refuses. ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))

## The rank of a defect

- **A defect against these rules is ranked** so, in the plan and in reviews:
  - *critical*: the player's progress lost, or made wrong without a word; a game that cannot start; a crash that no damaged
    file causes;
  - *high*: a crash, a hang or memory exhausted by one of these files; a wrong result given without a word; a defect in an
    API that the editor is about to build on;
  - *medium*: rare conditions, or a workaround exists;
  - *low*: an unlikely case.

  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))

## Writing for the user

- **What the player cannot recover** is written whole or not at all; it is on the disk once reported written; and it never
  replaces a file that could not be read, which is set aside under a name of its own.
  ([ADR-0096](../../adr/0096-the-files-the-engine-reads.md))
- **One crate does it, `slime-files`:** the one way to write a file safely, for the engine, its tools and its games, with no
  plain write of a user's file. One file differs: [the editor's journal](editor-journal.md) is started this way, then grows
  by entries added at its end. The crate depends on the standard library alone, below `slime-cook`, `slime-app` and every
  game.
  ([ADR-0297](../../adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md))
- **What it holds:** `write`, which forces a file beside the old one to the disk, renames it, then syncs the directory where
  the system allows it; `HeldFile`, a file that one program at a time holds; `set_aside`, which renames a file that does
  not read, never over another; `write_new`, which never replaces a file; `read` and `read_text`, which take a file alone,
  never a pipe, up to a bound; the user's data and state directories. Its rustdoc says what each system guarantees.
  ([ADR-0297](../../adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md))
- **The cooker writes all its files this way,** the cooked ones and the metadata files.
  ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **A level's files are in its directory,** or in one inside it (owner): a level comes with a folder that anyone may
  have made, and the editor reads and writes nothing out of it. A path that goes up or starts elsewhere, and a link
  that leads out, be it the level itself, a part, a metadata file or the record of a cut save, is refused, and the
  person told what to move or open. Refused: following the person's own link to a level, which cannot be told from one
  that came with the folder. The cooker, which writes no part, takes one from elsewhere. Checked by
  `crates/slime-editor/tests/files.rs`.

## Not built yet

- **The readers are fuzzed,** at [M6c.Q4](../../plan/m6c.q4.md): a program feeds each one
  changed files, and changes again those that reach new code. A package `fuzz/`, outside the workspace, holds a
  target for each reader of files from outside, on `cargo-fuzz`. Its nightly toolchain, pinned to a date, serves nothing
  else, in a development shell of its own. CI's weekly run gives each target a few minutes, within a job's 20.
  ([ADR-0176](../../adr/0176-fuzzing-and-crash-reports.md))
- **An input that crashes a reader** is then kept in the repository, made as small as it can be, and `cargo test` replays it
  on the stable toolchain. The other inputs that the fuzzer keeps stay in CI's cache, and the tests of damaged input stay.
  ([ADR-0176](../../adr/0176-fuzzing-and-crash-reports.md))
- **What comes from others:** at Stage 8, what players make in a game and send to each other is data alone, never code, read
  as a file that may be hostile; a mod's code runs only in a sandbox. At Stage 10b, these rules extend to the network.
  ([ADR-0352](../../adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md),
  [ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))
- **The user's cache directory** comes with its first user, the editor's thumbnails, at
  [M6c.7](../../plan/m6c.7.md).
  ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))

## See also

- [A save's file, and what an update keeps](save-files.md): when a save is refused and set aside
- [Documents: text, binary, versions, bounds](serialization.md) and [Scenes](scenes.md): their limits
- [The asset pipeline](cooking.md): what the cooker and the cooked data's readers check
- [Errors, logs, assertions, panics and crash reports](errors.md)
