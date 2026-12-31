# What the engine writes itself, and what proves it

Concerns: `Cargo.toml`, `deny.toml`, `docs/dependencies.md`, `crates/slime-assets`, `crates/slime-cook`, `crates/slime-serialize`, `crates/slime-gfx`, `crates/slime-platform`

Which parts of a game engine SlimeEngine writes, which it takes from uwui or keeps for good, and what a part of its own must prove. The owner's
choice of 2026-12-29: independence, with the highest bar, as for
[uwui](https://github.com/Slime-Corp/uwui/blob/d23a63001c1dc70536384e9de3b510f62b5a0a20/docs/rules/independence.md), whose rule holds here but for what this page
changes. The order and the sizes are in [the roadmap](../../ROADMAP.md#the-engines-own-parts); when a new dependency may enter, on
[its page](dependencies.md#a-new-dependency).

A *part* is what one library does today, or would do for a system to come.

- **A library in use stays until the engine's part has proved itself, whatever the date (owner).** Nothing below forbids its new versions. One not in use yet never enters
  in the place of what the engine is to write.
- **The engine writes its mathematics,** [`slime-math`](../../../crates/slime-math/README.md). glam, whose place it took, is named by the bench beside the crate alone, a workspace
  apart. Checked by `deny.toml`, which bans it from the engine's.

- **The engine writes KTX2 files and makes the identifiers of assets:** `CookedTexture::to_ktx2`, and `slime_cook::ids`, UUIDs as RFC 9562 lays them out.
  The crates whose place they took are named by [the program that compares them](../../../crates/slime-cook/README.md#beside-the-libraries-replaced) alone, a workspace apart, which
  has Khronos's validator judge the files too. Checked by `deny.toml`, which bans `ktx2` from the engine's, and `uuid` but for the
  libraries that bring it.
- **The engine computes tangents,** `slime_cook::tangents`, after MikkTSpace's code in C, whose notice the file keeps. The same program compares them with that code's and
  with those of `bevy_mikktspace`, whose place they took and which `deny.toml` bans. That crate's differ from the code in C for a mesh that has triangles without a surface.
- **The engine reads TOML,** in `slime-serialize`, judged by `toml-test` and compared with `toml_edit`, whose place it took, by [a program apart](../../../crates/slime-serialize/README.md#the-reader-of-toml-and-what-judges-it).
  `deny.toml` bans `toml_edit` but for `proc-macro-crate`, a tool of derives that other libraries build with.

## Not built yet

### The boundary

- **One rule for the three programs (owner):** a game as it ships, the editor, and the cooker, `slime-cook`, which turns sources into what a game loads. Refused: the game
  alone, which left the cooker's formats to others; and everything without exception.
- **The engine writes (owner):**
  - *physics*, [on its own page](physics.md);
  - *formats*: the reading of glTF, and the compression of textures;
  - *sound*: the mixer, sounds placed around the head, rooms, and the output to the system's devices;
  - *animation* whole, the compression of clips and the reading of BVH included;
  - *gamepads*, wheels and their forces; *paths* for characters; *the network's* messages between a game's machines.
- **It takes from uwui:** windows and what comes with them ([how](following.md#one-windowing-layer-for-both)), JSON, the log, errors, signals, base64, BLAKE3, randomness,
  PNG and JPEG, the names of Vulkan's, Direct3D's and the systems' functions.
- **It keeps for good (owner),** because its own would lower the quality:
  - *cryptography*, TLS included: a fault there is grave and shows nothing, and those who know it advise against writing one's own;
  - *the reading of FBX*, by ufbx, in the cooker alone: the format has no specification, and ufbx is tried on thousands of files that nobody else holds;
  - *the decoding of video*: some 240,000 lines of assembly in dav1d, AV1's. Which codec, a library's or the system's, is chosen at Stage 9b;
  - *Opus*, if a compressed sound asks for it: no official test judges its encoder, tuned for years;
  - *compilers of shaders*, naga and DXC, as tools that enter [no shipped game](gpu-layer.md#not-built-yet);
  - *optional crates of vendors, stores and anti-cheats*;
  - *what the tools for agents use*: rmcp and tokio; serde and schemars until uwui's JSON serves the development channel. No shipped game holds them.
- **It keeps too, as uwui does,** the systems' own libraries, `libc`, `raw-window-handle` and the data of standards; and, for sound, that of heads measured.
- **Decided when their stage is planned:** the machine that runs scripts, OpenUSD, Alembic, OpenEXR, and whatever else the roadmap brings. The question is then this page's: written, taken from uwui, or
  kept because ours would be worse.
- **A part that another project of the owner's can use is born in uwui's repository,** in a crate that depends on nothing else there, under MIT OR Apache-2.0. The first
  that needs it writes it. SlimeEngine is likely first for the log with its spans of time, for gamepads and for the output of sound.
- **The data layer may name such a crate,** which brings neither uwui's core, nor a window, nor the GPU: the log and errors are used there. The check of `scripts/check.sh`, which refuses every
  crate of uwui's there, then lists those allowed, one by one.
- **No type of a library to be replaced crosses a crate's public API.**

### The proof

uwui's conditions hold: official tests, comparison on real files, figures at least as good, hostile input; never two ways in the product; the replaced library kept as a reference
in a workspace apart with its own `Cargo.lock`. What an engine changes:

- **The specification judges, never the replaced library alone,** whose faults would pass for the rule:

  | Part | Judge |
  |---|---|
  | glTF | Khronos's validator and sample files |
  | TOML | the suite `toml-test`, version 1.1 |
  | Tangents | MikkTSpace's own code in C, bit for bit |
  | Textures | a decoder true to Direct3D's specification, then quality at equal time beside the best free encoder |
  | KTX2 | Khronos's validator |
  | Physics | [four judges](physics.md#what-judges-it) |

- **The same bits on Linux and Windows** for all that a simulation reads, by [hashes that CI compares](tasks.md#the-same-bits-on-every-system).
- **The figures** are the [quality bar](../../quality-bar.md)'s, of a frame, a step, a load and cooking, on the owner's machine and on the Steam Deck. A part names the budget that it touches.
- **The test games run (owner):** their images unchanged, a recorded run played again to the same hash. Until [M7.2b3](../../plan/m7.2b3.md) builds recordings, a script of inputs
  serves.
- **Readers of files are fuzzed,** once [M6c.Q4](../../plan/m6c.q4.md) has built what fuzzes; one written sooner is tried on files damaged on purpose.
- **No stop at a cost (owner).** uwui's part stops at twice what its trial gave; here the work goes to its end, however long. What a result costs a program is another matter:
  a figure missed is still put to the owner. Its first two milestones still give the true cost and the figures beside the
  library's, told to the owner. A library in use stays until the conditions are met.
- **uwui's condition on screen readers** has no object here: the engine takes that from uwui.
