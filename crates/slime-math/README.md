# slime-math

The engine's mathematics: the functions, sine to power, then vectors, rotations, matrices and transforms, in `f32` and `f64`. They give
[the same bits on every system](../../docs/rules/engine/tasks.md#the-same-bits-on-every-system), so that a game's rules and its physics
do, and that a run can be played again elsewhere.

## Status

Every crate, game and tool of the workspace that needs vectors or rotations uses it. Computed on `x86-64` alone so far, on Linux and
Windows.

## Entry points

```rust
use slime_math::{DVec3, Quat, Vec3, sin};

// The functions take either type, and are the crate's own: `f64::sin` is each system's.
assert_eq!(sin(0.5_f64), 0.479425538604203);

let heading = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
assert!((heading * Vec3::Z).abs_diff_eq(Vec3::X, 1e-6));

// Places are in `f64`, and what is near a place in `f32`.
let place = DVec3::new(100_000.0, 0.0, 2.0) + Vec3::X.as_dvec3();
assert_eq!(place.x, 100_001.0);
```

- `sin`, `cos`, `sin_cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `exp2`, `ln`, `log2`, `log10`, `pow`, `powi`, `hypot`: the latest version of
  the functions. `v1` is the first, whose documentation gives their error and says what a version promises.
- `Vec2` to `Vec4`, `Quat`, `Mat3`, `Mat4`, `Affine3` in `f32`; `DVec2` to `DVec4`, `DQuat`, `DMat3`, `DMat4`, `DAffine3` in `f64`. Each pair is
  one generic type, `Vector3<T>` for `Vec3` and `DVec3`.

## What keeps the bits the same

- **Plain arithmetic.** `+`, `−`, `×`, `÷`, the square root and the roundings to whole numbers are exactly defined by the standard IEEE 754: any
  processor gives the same. The rest is made of them, in an order that Rust does not change.
- **A multiply and an add in one operation** (FMA, `mul_add`), rounded once, is as exactly defined, and used only where the code writes it: in the
  functions, sums of products of vectors and of matrices. Not in the product of two rotations: a turn around x, y or z and its inverse give exactly
  no rotation. [Every processor supported](../../docs/rules/engine/tiers.md#the-processor) has it; built
  for an older one, the crate gives the same bits through a slow function.
- **Four numbers at once.** Products by matrices, of transforms and of rotations use vector instructions of `x86-64`, AVX2 and FMA, where the crate is
  built for them: each does to every number what plain arithmetic does to one, in the same order. Elsewhere, on ARM or an older processor, the same code
  computes the numbers one after the other. This is the crate's only `unsafe` code, all of it in `src/lanes.rs`, and the types keep the size and the
  alignment of their numbers.
- **What is not a number** is the exception: its bits differ between processors, and are not promised.
- **In a game's rules,** the standard library's `sin`, `powf`, `powi` and the like are each system's, and `f32::min` and `max` leave the sign of a
  zero open: call this crate's.

## How it is judged

| By | What | When |
|---|---|---|
| `tests/reference.rs` | Each function against exact results, but `sin_cos`, held to `sin` and `cos`, which `tools/exact.py` computes on whole numbers | every run |
| `tests/exhaustive.rs` | Each function of one number, on every `f32` there is | by hand |
| `tests/matrices.rs` | Matrices and transforms, number by number, against the plain formulas, to the last bit for the products, zeros of both signs and infinities included | every run |
| `tests/special.rs` | Zeros, infinities, what is not a number, the smallest and the largest | every run |
| `tests/algebra.rs` | The laws of geometry, and examples | every run |
| the tests of `src/lanes.rs` | Each operation on four numbers against the same on each alone, zeros, infinities and what is not a number included | every run |
| `tests/golden.rs` | The hash of the results, the same on Linux and Windows, in debug and release builds | every run, both builds in CI |

`scripts/check.sh` runs them with the vector instructions, as the workspace is built, and once without, for any `x86-64`: no processor of ARM's runs them yet.

`tools/tables.py` computes the constants of the functions from their definitions and writes `src/v1/tables.rs`; `tools/reference.py` writes the
exact results, and as many more as asked. They need Python alone. No code nor table comes from another library: the methods are known
ones, each named where it is used.

`reference/`, a workspace apart, holds glam, the library whose place this crate took, which no crate of the engine's sees through it: its program
times the two on a large step of a simulation and on each function and type alone. On a quiet machine, from the repository's root, whose
configuration builds both for the oldest processor supported:

```sh
cargo run --release --locked --manifest-path crates/slime-math/reference/Cargo.toml --target-dir target/slime-math-reference
```

## Dependencies

None: the standard library alone, at the bottom of the workspace, so that every crate can use it.

## Must not

- Depend on any crate, of the engine's or not.
- Call the standard library's functions whose result a system may choose, those above.
- Hold `unsafe` code outside `src/lanes.rs`.
- Move a bit of a version's results once something kept rests on them: `v1`'s documentation says how one changes then.
