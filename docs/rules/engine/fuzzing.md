# Fuzzing

Concerns: `fuzz`, `scripts/fuzz.sh`, `.github/workflows/fuzz.yml`, `crates/slime-assets/tests/common/damage.rs`

How the engine's [readers of files](files-read.md) are tried on files that nobody would write. A *fuzzer* gives a reader changed files, and changes again those that reach new code: it finds what lies far from a valid file, where
the tests of damaged input do not go.

- **Each reader of files from outside has a target** in [`fuzz/`](../../../fuzz/Cargo.toml), a package outside the workspace, on `cargo-fuzz` (owner). A target
  holds no code: it names the valid files and the function that `tests/damaged.rs` gives the reader too, in the crate's
  `tests/common/fuzzed.rs`, so that both hold it to the same. `scripts/check.sh lint` builds the targets, and refuses one that no test tries.
- **The function checks more than the lack of a panic:** what the reader accepts is written back and read again the same; a command applied is
  undone; one refused changes nothing; what a level's folder holds changes nothing out of it. A scene file of the layout before is converted into one that says
  the same, as a level and as a part; one that holds versions of types and no entity is refused as a part once converted, rather than
  losing them.
- **An input that broke a reader is kept,** made as small as it can be, in `fuzz/seeds/<target>/`, with the fix: the reader's test gives it
  again, on the stable toolchain. What else the fuzzer finds stays out of the repository, in CI's cache.
- **CI runs each target twice a week,** eight minutes, or five for the two that build the editor, in a job of its own (`.github/workflows/fuzz.yml`). Refused: at each push, where the jobs lack the
  minutes; once a week, after which GitHub has dropped the inputs found. A longer run is made by hand, one target at a time:
  [how](../../../CONTRIBUTING.md#fuzzing).
- **Without a target,** since the engine does not read them from outside, or alone: the shaders' packages, which are built into the program;
  the cooker's record of an import, which it wrote itself, whose manifest the target `manifest` tries, and without which it imports again; the lines of the
  [development channel](engine-channel.md), whose JSON uwui's session reads, and whose values and commands the targets `document` and `command` try;
  the interface's documents, which uwui reads.

## See also

- [The files read and written](files-read.md): the promise that the targets hold the readers to
- [Checks and CI](ci.md): the other workflows
