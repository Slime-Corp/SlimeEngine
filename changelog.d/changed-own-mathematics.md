- **Breaking:** the engine's vectors, matrices and rotations are its own, `slime-math`'s, in the place of glam's. `slime_render::glam` and
  `slime_world::glam` are gone: a game depends on `slime-math` and writes `use slime_math::{DVec3, Quat, Vec3};`. The types keep their short
  names, and levels and saves written before load as they are. The matrices of a view and of a projection are `Mat4::look_at`, `look_to`,
  `perspective_infinite_reverse` and `orthographic`.
- A camera that looks nowhere, or whose projection has no size, draws no instance in every build, and no option of a library makes it
  panic; one whose target is farther than 2 × 10¹⁹ m draws again.
