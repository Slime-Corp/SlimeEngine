# Measurements

What the engine's builds and benchmarks measured, one section per milestone or machine, newest last
([ADR-0104](adr/0104-the-build-ci-and-measurements.md)). Each section names its commit, its date and
its machine, which a figure compares with only: the same benchmark on the same machine, driver and
build. A change that claims a gain shows the section before it and the section after it.
A figure taken on the measuring machine checks a budget only through its calibration ratio to the
RX 6900 XT and the Ryzen 7 5800X, which [the calibration](#calibration-rx-9070-xt-and-ryzen-7-7800x3d) gives, the GPU's clock at `profile_peak` ([ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md), [ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).

[`scripts/measure.sh`](../scripts/measure.sh) writes a section:

```sh
VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" scripts/measure.sh "<milestone>, lavapipe" >> docs/measurements.md
scripts/measure.sh "<milestone>, <GPU>" >> docs/measurements.md                # on a machine's own GPU
```

It measures the build of the workspace and of its tests from an empty target directory, with the
default debug settings, the run of the workspace's tests, and the benchmarks of
[`slime-benches`](../benches/README.md), which says what each scenario is and how its figures are
read. The figures that the known debt ([`debt.md`](debt.md)) and the ADRs give were measured once; this file holds
those that are measured again.

## P5, lavapipe

Commit `2d71729`, on 2026-10-19.

| Build | Measure | Value |
|---|---|---|
| `cargo build --workspace` | from an empty target directory | 113.1 s |
| `cargo test --workspace --no-run` | after it | 64.6 s |
| `cargo test --workspace --no-run` | libraries compiled again | 0 |
| target directory | after both | 8.18 GB |
| `cargo test --workspace` | its tests run, once built, doc tests included | 78.6 s |

4 logical CPUs, linux on x86_64, GPU `llvmpipe (LLVM 21.1.8, 256 bits)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render`, median of 30 | 275.14 ms |
| `render.instances.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 318.60 ms |
| `render.instances.10k` | frame, until the GPU finished it, median of 30 | 301.15 ms |
| `render.instances.10k` | frame, until the GPU finished it, 90th percentile of 30 | 345.61 ms |
| `render.instances.10k` | scene pass on the GPU, median of what 30 frames reported | 139.41 ms |
| `render.instances.10k` | draw calls: scene, shadow cascades | 10000, 1715 |
| `render.shaders` | pipelines made again, shaders unchanged, median of 5 | 55.48 ms |
| `render.shaders` | pipelines made again after an edit of the scene's shader, median of 5 | 57.10 ms |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 23.11 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 25.86 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 5.32 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 5.78 ms |
| `world.children` | a parent of 10000 children emptied, once | 49.70 ms |
| `world.children` | a parent of 20000 children emptied, once | 202.27 ms |
| `world.placements` | 2000 placements resolved, median of 3 | 47.95 ms |
| `world.placements` | 8000 placements resolved, median of 3 | 321.72 ms |
| `world.sky` | `FrameBuilder::build`, median of 24 | 73.04 ms |
| `world.sky` | `FrameBuilder::build`, slowest of 24 | 99.25 ms |
| `world.sky` | frames that made the sky again, longer than 1 ms, of 24 | 14 |
| `loading.batch` | a load started, the manifest of 10000 assets, median of 5 | 4.68 ms |
| `loading.batch` | a load started, the manifest of 100000 assets, median of 5 | 73.79 ms |
| `loading.zone` | cooked zone opened | 144.9 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 1912.54 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 7 | 51.41 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 7 | 73.15 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 828.18 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 1131.44 ms |

## P4, lavapipe

Commit `0a5c7da`, on 2026-10-20.

| Build | Measure | Value |
|---|---|---|
| `cargo build --workspace` | from an empty target directory | 123.4 s |
| `cargo test --workspace --no-run` | after it | 70.1 s |
| `cargo test --workspace --no-run` | libraries compiled again | 0 |
| target directory | after both | 8.20 GB |
| `cargo test --workspace` | its tests run, once built, doc tests included | 82.5 s |

4 logical CPUs, linux on x86_64, GPU `llvmpipe (LLVM 21.1.8, 256 bits)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render`, median of 30 | 295.74 ms |
| `render.instances.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 318.98 ms |
| `render.instances.10k` | frame, until the GPU finished it, median of 30 | 323.98 ms |
| `render.instances.10k` | frame, until the GPU finished it, 90th percentile of 30 | 352.96 ms |
| `render.instances.10k` | scene pass on the GPU, median of what 30 frames reported | 154.56 ms |
| `render.instances.10k` | draw calls: scene, shadow cascades | 10000, 1715 |
| `render.unseen.10k` | CPU of `Renderer::render`, median of 30 | 230.77 ms |
| `render.unseen.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 262.63 ms |
| `render.unseen.10k` | frame, until the GPU finished it, median of 30 | 256.34 ms |
| `render.unseen.10k` | frame, until the GPU finished it, 90th percentile of 30 | 287.85 ms |
| `render.unseen.10k` | scene pass on the GPU, median of what 30 frames reported | 78.23 ms |
| `render.unseen.10k` | draw calls: scene, shadow cascades | 10000, 2447 |
| `render.shaders` | pipelines made again, shaders unchanged, median of 5 | 64.31 ms |
| `render.shaders` | pipelines made again after an edit of the scene's shader, median of 5 | 58.20 ms |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 17.02 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 18.40 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 5.08 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 5.22 ms |
| `world.children` | a parent of 10000 children emptied, once | 169.9 µs |
| `world.children` | a parent of 20000 children emptied, once | 200.8 µs |
| `world.placements` | 2000 placements resolved, median of 3 | 41.01 ms |
| `world.placements` | 8000 placements resolved, median of 3 | 219.15 ms |
| `world.sky` | `FrameBuilder::build`, median of 24 | 0.2 µs |
| `world.sky` | `FrameBuilder::build`, slowest of 24 | 12.6 µs |
| `world.sky` | frames that made the sky again, longer than 1 ms, of 24 | 0 |
| `loading.batch` | a load started, the manifest of 10000 assets, median of 5 | 29.4 µs |
| `loading.batch` | a load started, the manifest of 100000 assets, median of 5 | 19.4 µs |
| `loading.zone` | cooked zone opened | 118.9 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 1753.45 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 5 | 55.92 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 5 | 76.51 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 767.79 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 1155.19 ms |

## P5, RX 6900 XT

Commit `b55721c`, on 2026-10-20.

| Build | Measure | Value |
|---|---|---|
| `cargo build --workspace` | from an empty target directory | 34.6 s |
| `cargo test --workspace --no-run` | after it | 24.8 s |
| `cargo test --workspace --no-run` | libraries compiled again | 0 |
| target directory | after both | 8.19 GB |
| `cargo test --workspace` | its tests run, once built, doc tests included | 51.3 s |

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render`, median of 30 | 17.90 ms |
| `render.instances.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 18.53 ms |
| `render.instances.10k` | frame, until the GPU finished it, median of 30 | 20.37 ms |
| `render.instances.10k` | frame, until the GPU finished it, 90th percentile of 30 | 21.33 ms |
| `render.instances.10k` | scene pass on the GPU, median of what 30 frames reported | 934.2 µs |
| `render.instances.10k` | draw calls: scene, shadow cascades | 10000, 1715 |
| `render.instances.100k` | CPU of `Renderer::render`, median of 8 | 131.20 ms |
| `render.instances.100k` | CPU of `Renderer::render`, 90th percentile of 8 | 134.26 ms |
| `render.instances.100k` | frame, until the GPU finished it, median of 8 | 165.99 ms |
| `render.instances.100k` | frame, until the GPU finished it, 90th percentile of 8 | 168.63 ms |
| `render.instances.100k` | scene pass on the GPU, median of what 8 frames reported | 27.43 ms |
| `render.instances.100k` | draw calls: scene, shadow cascades | 100000, 1331 |
| `render.shaders` | pipelines made again, shaders unchanged, median of 5 | 4.79 ms |
| `render.shaders` | pipelines made again after an edit of the scene's shader, median of 5 | 5.56 ms |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 20.05 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 20.67 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 3.63 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 3.75 ms |
| `world.children` | a parent of 10000 children emptied, once | 30.36 ms |
| `world.children` | a parent of 20000 children emptied, once | 124.35 ms |
| `world.placements` | 2000 placements resolved, median of 3 | 37.82 ms |
| `world.placements` | 8000 placements resolved, median of 3 | 257.25 ms |
| `world.sky` | `FrameBuilder::build`, median of 24 | 28.18 ms |
| `world.sky` | `FrameBuilder::build`, slowest of 24 | 32.47 ms |
| `world.sky` | frames that made the sky again, longer than 1 ms, of 24 | 14 |
| `loading.batch` | a load started, the manifest of 10000 assets, median of 5 | 4.02 ms |
| `loading.batch` | a load started, the manifest of 100000 assets, median of 5 | 51.95 ms |
| `loading.zone` | cooked zone opened | 664.3 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 220.03 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 92 | 956.5 µs |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 92 | 2.39 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 639.2 µs |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 1.38 ms |

## P4, RX 6900 XT

Commit `5b7b05d`, on 2026-10-20.

| Build | Measure | Value |
|---|---|---|
| `cargo build --workspace` | from an empty target directory | 34.0 s |
| `cargo test --workspace --no-run` | after it | 24.3 s |
| `cargo test --workspace --no-run` | libraries compiled again | 0 |
| target directory | after both | 8.20 GB |
| `cargo test --workspace` | its tests run, once built, doc tests included | 50.4 s |

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render`, median of 30 | 8.76 ms |
| `render.instances.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 9.83 ms |
| `render.instances.10k` | frame, until the GPU finished it, median of 30 | 9.47 ms |
| `render.instances.10k` | frame, until the GPU finished it, 90th percentile of 30 | 10.50 ms |
| `render.instances.10k` | scene pass on the GPU, median of what 30 frames reported | 151.6 µs |
| `render.instances.10k` | draw calls: scene, shadow cascades | 10000, 1715 |
| `render.unseen.10k` | CPU of `Renderer::render`, median of 30 | 8.76 ms |
| `render.unseen.10k` | CPU of `Renderer::render`, 90th percentile of 30 | 9.40 ms |
| `render.unseen.10k` | frame, until the GPU finished it, median of 30 | 9.25 ms |
| `render.unseen.10k` | frame, until the GPU finished it, 90th percentile of 30 | 9.79 ms |
| `render.unseen.10k` | scene pass on the GPU, median of what 30 frames reported | 107.6 µs |
| `render.unseen.10k` | draw calls: scene, shadow cascades | 10000, 2447 |
| `render.instances.100k` | CPU of `Renderer::render`, median of 8 | 74.27 ms |
| `render.instances.100k` | CPU of `Renderer::render`, 90th percentile of 8 | 74.75 ms |
| `render.instances.100k` | frame, until the GPU finished it, median of 8 | 77.86 ms |
| `render.instances.100k` | frame, until the GPU finished it, 90th percentile of 8 | 78.52 ms |
| `render.instances.100k` | scene pass on the GPU, median of what 8 frames reported | 1.20 ms |
| `render.instances.100k` | draw calls: scene, shadow cascades | 100000, 1331 |
| `render.shaders` | pipelines made again, shaders unchanged, median of 5 | 4.20 ms |
| `render.shaders` | pipelines made again after an edit of the scene's shader, median of 5 | 4.19 ms |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 11.72 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 13.04 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 3.72 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 3.84 ms |
| `world.children` | a parent of 10000 children emptied, once | 91.9 µs |
| `world.children` | a parent of 20000 children emptied, once | 188.8 µs |
| `world.placements` | 2000 placements resolved, median of 3 | 31.97 ms |
| `world.placements` | 8000 placements resolved, median of 3 | 161.18 ms |
| `world.sky` | `FrameBuilder::build`, median of 24 | 0.1 µs |
| `world.sky` | `FrameBuilder::build`, slowest of 24 | 4.0 µs |
| `world.sky` | frames that made the sky again, longer than 1 ms, of 24 | 0 |
| `loading.batch` | a load started, the manifest of 10000 assets, median of 5 | 18.5 µs |
| `loading.batch` | a load started, the manifest of 100000 assets, median of 5 | 17.8 µs |
| `loading.zone` | cooked zone opened | 384.0 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 161.17 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 83 | 774.5 µs |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 83 | 2.24 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 538.9 µs |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 1.41 ms |

## M6a.1, before, RX 6900 XT

Commit `2ecb5f3`, on 2026-10-20: the renderer before frustum culling and instancing, its
benchmarks at the hardware tiers' resolutions. The build is not measured in this section, nor in
the three that follow: the machine was installing a game, which kept about one logical CPU and the
disk busy. These figures vary from one run to the next: a second run gave, for
`render.instances.10k`, 8.88, 11.16 and 13.72 ms of CPU at the three sizes, for
`render.unseen.10k` 16.46, 14.49 and 15.18 ms, and for `render.instances.100k` 73.62, 74.24 and
73.19 ms.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 10.05 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 18.41 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 10.80 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 18.66 ms |
| `render.instances.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 153.3 µs |
| `render.instances.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 267.2 µs |
| `render.instances.10k` | draw calls at 1280 × 800: scene, shadow cascades | 10000, 1484 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 17.04 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 18.98 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 17.24 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 19.19 ms |
| `render.instances.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 177.2 µs |
| `render.instances.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 349.0 µs |
| `render.instances.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 10000, 1715 |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 17.33 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 18.46 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 17.52 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 18.65 ms |
| `render.instances.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 188.4 µs |
| `render.instances.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 442.6 µs |
| `render.instances.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 10000, 1715 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 20.62 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 24.29 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 20.83 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 25.11 ms |
| `render.unseen.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 169.1 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 286.1 µs |
| `render.unseen.10k` | draw calls at 1280 × 800: scene, shadow cascades | 10000, 2150 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 23.42 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 30.53 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 24.11 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 30.96 ms |
| `render.unseen.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 174.3 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 356.5 µs |
| `render.unseen.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 10000, 2447 |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 19.02 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 23.30 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 19.38 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 23.89 ms |
| `render.unseen.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 168.8 µs |
| `render.unseen.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 423.8 µs |
| `render.unseen.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 10000, 2447 |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 84.46 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 94.69 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 88.63 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 94.91 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 1.84 ms |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 1.97 ms |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 100000, 1154 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 79.94 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 84.60 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 80.89 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 84.94 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 2.01 ms |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 2.22 ms |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 100000, 1331 |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 92.63 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 8 | 93.79 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 92.87 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 8 | 94.68 ms |
| `render.instances.100k` | scene pass on the GPU at 2560 × 1440, median of what 8 frames reported | 1.94 ms |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 2.25 ms |
| `render.instances.100k` | draw calls at 2560 × 1440: scene, shadow cascades | 100000, 1331 |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 13.10 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 13.53 ms |
| `world.frame.100k` | instances in a frame | 100000 |

## M6a.1, RX 6900 XT

Commit `5e2267d`, on 2026-10-20, measured as the section above. An earlier run, of the code before
the last changes of its review, gave, for `render.instances.10k`, 2.16, 2.27 and 2.48 ms of CPU at
the three sizes, for `render.unseen.10k` 1.34, 1.39 and 1.35 ms, and for `render.instances.100k`
17.36, 19.54 and 21.15 ms; a second one, 2.23, 2.58 and 2.10 ms, 1.43, 1.39 and 1.36 ms, and 18.97,
19.77 and 19.71 ms.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 2.04 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 2.41 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 2.40 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 3.22 ms |
| `render.instances.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 39.0 µs |
| `render.instances.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 150.2 µs |
| `render.instances.10k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1280 × 800 | 9343 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 2.19 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 2.66 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 2.51 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 2.85 ms |
| `render.instances.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 52.4 µs |
| `render.instances.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 219.0 µs |
| `render.instances.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1920 × 1080 | 9517 |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 2.04 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 2.28 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 2.58 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 2.70 ms |
| `render.instances.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 73.0 µs |
| `render.instances.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 320.3 µs |
| `render.instances.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 2560 × 1440 | 9517 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 1.34 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 1.61 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 1.53 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 1.79 ms |
| `render.unseen.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 2.3 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 112.8 µs |
| `render.unseen.10k` | draw calls at 1280 × 800: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1280 × 800 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 1.43 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 1.67 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 1.61 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 1.86 ms |
| `render.unseen.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 2.4 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 167.0 µs |
| `render.unseen.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1920 × 1080 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 1.38 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 1.42 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 1.73 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 1.77 ms |
| `render.unseen.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 2.4 µs |
| `render.unseen.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 245.9 µs |
| `render.unseen.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 2560 × 1440 | 0 |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 19.25 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 19.60 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 20.44 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 20.59 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 143.3 µs |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 266.4 µs |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1280 × 800 | 93539 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 18.17 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 19.90 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 19.35 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 20.40 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 164.0 µs |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 360.0 µs |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1920 × 1080 | 95310 |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 19.09 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 8 | 19.25 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 20.28 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 8 | 20.49 ms |
| `render.instances.100k` | scene pass on the GPU at 2560 × 1440, median of what 8 frames reported | 193.6 µs |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 495.4 µs |
| `render.instances.100k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 2560 × 1440 | 95310 |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 13.26 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 13.60 ms |
| `world.frame.100k` | instances in a frame | 100000 |

The budgets of [ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md), scaled to this GPU: the
GPU takes at most about 85 % of a frame, times the tier's ratio to the RX 6900 XT, a tenth for the
handheld tier, a half for the modest one, one for the high one; the main thread, whose work holds
`Renderer::render`'s, at most about 70 % of a frame, which ADR-0114 does not scale.

| Tier, size | GPU budget, a realistic game / a competitive shooter | Passes on the GPU, 10 000 / 100 000 cubes | Main thread's budget, 60 / 144 frames a second | CPU of `Renderer::render`, 10 000 / 100 000 cubes |
|---|---|---|---|---|
| Handheld, 1280 × 800 | 2.8 ms at 30 / 1.4 ms at 60 frames a second | 0.15 / 0.27 ms | 23.3 ms at 30 / 11.7 ms at 60 | 2.0 / 19.3 ms |
| Modest, 1920 × 1080 | 7.1 ms at 60 / 3.0 ms at 144 | 0.22 / 0.36 ms | 11.7 / 4.9 ms | 2.2 / 18.2 ms |
| High, 2560 × 1440 | 14.2 ms at 60 / 5.9 ms at 144 | 0.32 / 0.50 ms | 11.7 / 4.9 ms | 2.0 / 19.1 ms |

The cubes' GPU work is within every budget, a fifth of the smallest at most, that of the handheld
tier's shooter. The CPU of 10 000 cubes is within the main thread's budget at 144 frames a second,
less than half of it; that of 100 000 is beyond the budget at 60 by a half to two thirds, and within
it only at the handheld tier's 30 frames a second, on this machine's CPU: what each instance costs
on the CPU at each frame, which the known debt in [`debt.md`](debt.md) says. `FrameBuilder::build` over
100 000 entities (`world.frame.100k`) still costs less than drawing them, so that
[ADR-0111](adr/0111-the-frame-contract.md)'s condition for building the frame from what changed
does not hold yet.

## M6a.1, before, lavapipe

Commit `2ecb5f3`, on 2026-10-20, measured as the RX 6900 XT's section before.
`render.instances.100k` is not run: lavapipe (Mesa 26.2.4) crashed executing a frame of 100 000
draws.

16 logical CPUs, linux on x86_64, GPU `llvmpipe (LLVM 21.1.8, 256 bits)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 223.30 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 237.38 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 232.55 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 247.32 ms |
| `render.instances.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 129.16 ms |
| `render.instances.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 184.67 ms |
| `render.instances.10k` | draw calls at 1280 × 800: scene, shadow cascades | 10000, 1484 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 255.05 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 290.12 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 272.13 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 310.11 ms |
| `render.instances.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 141.23 ms |
| `render.instances.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 219.54 ms |
| `render.instances.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 10000, 1715 |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 346.43 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 621.52 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 384.21 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 698.13 ms |
| `render.instances.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 185.49 ms |
| `render.instances.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 320.49 ms |
| `render.instances.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 10000, 1715 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 200.84 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 228.57 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 210.27 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 275.12 ms |
| `render.unseen.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 86.68 ms |
| `render.unseen.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 157.12 ms |
| `render.unseen.10k` | draw calls at 1280 × 800: scene, shadow cascades | 10000, 2150 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 233.65 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 262.69 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 252.20 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 290.01 ms |
| `render.unseen.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 91.41 ms |
| `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 195.36 ms |
| `render.unseen.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 10000, 2447 |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 268.00 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 312.99 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 305.18 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 357.00 ms |
| `render.unseen.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 99.25 ms |
| `render.unseen.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 240.57 ms |
| `render.unseen.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 10000, 2447 |

## M6a.1, lavapipe

Commit `5e2267d`, on 2026-10-20, measured as the section above. Lavapipe runs
`render.instances.100k` now, its frame drawing the cubes with 10 draws. An earlier run, of the code
before the last changes of its review, gave, for `render.instances.10k`, 72.93, 125.13 and
159.51 ms of CPU at the three sizes, for `render.unseen.10k` 38.17, 73.54 and 96.02 ms, and for
`render.instances.100k` 389.76, 374.10 and 419.95 ms.

16 logical CPUs, linux on x86_64, GPU `llvmpipe (LLVM 21.1.8, 256 bits)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 65.28 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 68.04 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 73.89 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 77.05 ms |
| `render.instances.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 39.63 ms |
| `render.instances.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 70.10 ms |
| `render.instances.10k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1280 × 800 | 9343 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 88.73 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 90.62 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 103.80 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 106.58 ms |
| `render.instances.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 50.02 ms |
| `render.instances.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 99.61 ms |
| `render.instances.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1920 × 1080 | 9517 |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 126.15 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 135.85 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 155.57 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 166.14 ms |
| `render.instances.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 68.45 ms |
| `render.instances.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 151.54 ms |
| `render.instances.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 2560 × 1440 | 9517 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 33.42 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 37.38 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 42.86 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 46.85 ms |
| `render.unseen.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 3.97 ms |
| `render.unseen.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 39.57 ms |
| `render.unseen.10k` | draw calls at 1280 × 800: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1280 × 800 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 53.91 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 57.03 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 71.03 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 74.96 ms |
| `render.unseen.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 8.63 ms |
| `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 67.62 ms |
| `render.unseen.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1920 × 1080 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, median of 30 | 72.64 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 30 | 76.08 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, median of 30 | 102.14 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 30 | 104.96 ms |
| `render.unseen.10k` | scene pass on the GPU at 2560 × 1440, median of what 30 frames reported | 14.70 ms |
| `render.unseen.10k` | passes on the GPU, summed at 2560 × 1440, median of what 30 frames reported | 98.34 ms |
| `render.unseen.10k` | draw calls at 2560 × 1440: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 2560 × 1440 | 0 |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 325.68 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 330.51 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 334.91 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 339.35 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 282.87 ms |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 312.79 ms |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1280 × 800 | 93539 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 358.73 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 366.48 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 374.04 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 382.35 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 301.16 ms |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 351.00 ms |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1920 × 1080 | 95310 |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 394.55 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 8 | 400.71 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 423.06 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 8 | 430.06 ms |
| `render.instances.100k` | scene pass on the GPU at 2560 × 1440, median of what 8 frames reported | 320.31 ms |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 399.58 ms |
| `render.instances.100k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 2560 × 1440 | 95310 |


## M6a.2, before, RX 6900 XT

Commit `b191845`, on 2026-10-21: the loads before the engine's task pool and the uploader, with the
benchmark of textures of 4096² and the warm-up frame that M6a.2 added first. The build is not
measured in this section, nor in the next. A second run gave, for `loading.textures`, its meshes
whole after 259.85 ms, the longest frame 26.17 ms, the render CPU at the 90th percentile 766.3 µs
while they load; for `loading.zone`, 77.33 ms, 6.25 ms and 1.76 ms. Runs earlier the same day, on
a machine that ran other programs, gave longest frames of 29.78 and 31.27 ms for the textures.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `loading.textures` | cooked data opened | 37.9 µs |
| `loading.textures` | meshes placed | 16 |
| `loading.textures` | first frame that draws them whole, from the opening | 277.00 ms |
| `loading.textures` | CPU of `Renderer::render` while they load, median of 234 | 375.7 µs |
| `loading.textures` | CPU of `Renderer::render` while they load, 90th percentile of 234 | 648.7 µs |
| `loading.textures` | frame while they load, built, drawn and waited for on the GPU, longest of 234 | 23.89 ms |
| `loading.textures` | CPU of `Renderer::render` once they are loaded, median of 5 | 502.6 µs |
| `loading.textures` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 2.13 ms |
| `loading.zone` | cooked zone opened | 63.6 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 70.24 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 51 | 747.3 µs |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 51 | 1.37 ms |
| `loading.zone` | frame while they load, built, drawn and waited for on the GPU, longest of 51 | 6.32 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 492.6 µs |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 891.5 µs |

## M6a.2, RX 6900 XT

Commit `b5cb3fa`, on 2026-10-21, measured as the section above. A second run gave, for
`loading.textures`, its meshes whole after 207.77 ms, the longest frame 10.60 ms, the render CPU
at the 90th percentile 557.1 µs while they load; for `loading.zone`, 43.46 ms, 1.32 ms and
753.2 µs. Every frame is within the 16.7 ms of a frame at 60 frames a second
([ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md)), and the render CPU while the meshes
load is near what it is once they are loaded. Loaded without a frame drawn, by a benchmark written
for the occasion and not kept, the zone's meshes came whole after 49.0 and 55.3 ms, where they
took 72.0 and 78.4 ms at `b191845`, and the textures' after 204.1 and 209.2 ms, where they took
223.7 and 236.9 ms. Starting a load, `loading.batch`, takes 0.7 to 1.1 µs on the calling thread,
where it took 11.8 to 18.0 µs at `b191845`; the sample's sky's environment, computed by frame
tasks, 17.7 ms at the median of 11, where it took 19.5 ms on a thread per core
(`measure_the_precomputation` in `crates/slime-render/src/environment.rs`).
[ADR-0118](adr/0118-the-task-pool-and-the-copies-to-the-gpu.md) gives the runs that chose how many
of the loads' tasks run at once and the budget of copies per frame.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `loading.textures` | cooked data opened | 23.6 µs |
| `loading.textures` | meshes placed | 16 |
| `loading.textures` | first frame that draws them whole, from the opening | 215.03 ms |
| `loading.textures` | CPU of `Renderer::render` while they load, median of 342 | 338.2 µs |
| `loading.textures` | CPU of `Renderer::render` while they load, 90th percentile of 342 | 455.2 µs |
| `loading.textures` | frame while they load, built, drawn and waited for on the GPU, longest of 342 | 7.61 ms |
| `loading.textures` | CPU of `Renderer::render` once they are loaded, median of 5 | 342.3 µs |
| `loading.textures` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 706.9 µs |
| `loading.zone` | cooked zone opened | 59.8 µs |
| `loading.zone` | meshes placed | 73 |
| `loading.zone` | first frame that draws them whole, from the opening | 45.85 ms |
| `loading.zone` | CPU of `Renderer::render` while they load, median of 56 | 544.7 µs |
| `loading.zone` | CPU of `Renderer::render` while they load, 90th percentile of 56 | 869.0 µs |
| `loading.zone` | frame while they load, built, drawn and waited for on the GPU, longest of 56 | 4.32 ms |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, median of 5 | 407.3 µs |
| `loading.zone` | CPU of `Renderer::render` once they are loaded, 90th percentile of 5 | 810.6 µs |

## M6a.3, before, RX 6900 XT

Commit `09af9de`, on 2026-10-21: the world before it stamps its changes, with `world.changes.100k`,
whose reader compares every light with a copy, as a reader does without change detection. The
build is not measured in this section, nor in the next. A second run gave `FrameBuilder::build`
11.39 ms at the median, `World::update_transforms` 3.58 ms, the 1 000 lights changed in 10.0 µs and
found by the reader in 3.38 ms.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 11.43 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 11.46 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 3.57 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 3.59 ms |
| `world.changes.100k` | 1 000 lights changed through `World::get_mut`, median of 20 | 10.7 µs |
| `world.changes.100k` | 1 000 lights changed through `World::get_mut`, 90th percentile of 20 | 22.5 µs |
| `world.changes.100k` | a reader that compares each light with its copy, the 1 000 found, median of 20 | 3.41 ms |
| `world.changes.100k` | a reader that compares each light with its copy, the 1 000 found, 90th percentile of 20 | 3.72 ms |

## M6a.3, RX 6900 XT

Commit `ad246f0`, on 2026-10-21, measured as the section above. A second run gave
`FrameBuilder::build` 10.03 ms at the median, `World::update_transforms` 3.45 ms, the 1 000 lights
changed in 8.7 µs, found by the reader that compares them with a copy in 3.29 ms and by the one
that asks the world in 17.4 µs, and side by side in 4.1 µs. A frame of 100 000 entities is built
faster: `World::is_hidden` reads a flag where it walked each entity's ancestors.
[ADR-0119](adr/0119-the-worlds-ticks-blocks-and-log.md) gives the runs, on variants of the code,
that chose the size of a block and the width of a tick.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 10.37 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 10.60 ms |
| `world.frame.100k` | instances in a frame | 100000 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 3.44 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, 90th percentile of 20 | 3.46 ms |
| `world.changes.100k` | 1 000 lights changed through `World::get_mut`, median of 40 | 8.6 µs |
| `world.changes.100k` | 1 000 lights changed through `World::get_mut`, 90th percentile of 40 | 9.4 µs |
| `world.changes.100k` | a reader that compares each light with its copy, the 1 000 found, median of 20 | 3.39 ms |
| `world.changes.100k` | a reader that compares each light with its copy, the 1 000 found, 90th percentile of 20 | 3.40 ms |
| `world.changes.100k` | a reader that asks for the lights changed since it last read, the 1 000 found, median of 20 | 18.2 µs |
| `world.changes.100k` | a reader that asks for the lights changed since it last read, the 1 000 found, 90th percentile of 20 | 18.6 µs |
| `world.changes.100k` | the same, the 1 000 side by side, median of 20 | 4.2 µs |
| `world.changes.100k` | the same, the 1 000 side by side, 90th percentile of 20 | 4.2 µs |

## M6a.4, before, RX 6900 XT

Commit `e0bb1c9`, on 2026-10-21: the frame that borrows what it draws, the device already opened
with the adapter's limits, `world.frame.100k` changed as M6a.4 changes it, so that the frame's drop
is counted. The build is not measured in this section, nor in the next. The runs of this section
and the next were made one after the other, before, after, before, after. A second run gave
`FrameBuilder::build` 11.93 ms at the median, and the CPU of `Renderer::render` 20.00, 20.83 and
19.73 ms at 1280 × 800, 1920 × 1080 and 2560 × 1440.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 19.94 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 20.04 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 20.72 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 20.78 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 142.8 µs |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 265.6 µs |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1280 × 800 | 93539 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 20.19 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 21.81 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 20.93 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 22.58 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 162.8 µs |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 357.8 µs |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1920 × 1080 | 95310 |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 20.45 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 8 | 20.59 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 21.67 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 8 | 21.80 ms |
| `render.instances.100k` | scene pass on the GPU at 2560 × 1440, median of what 8 frames reported | 192.2 µs |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 492.1 µs |
| `render.instances.100k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 2560 × 1440 | 95310 |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 11.73 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 11.80 ms |
| `world.frame.100k` | instances in a frame | 100000 |

## M6a.4, RX 6900 XT

Commit `62cb93b`, on 2026-10-21, measured as the section above. A second run gave
`FrameBuilder::build` 13.28 ms at the median, and the CPU of `Renderer::render` 21.24, 20.19 and
20.12 ms. Building a frame of 100 000 instances, and dropping it, costs 1.3 to 2.7 ms more: each
instance counts a reference to its mesh and one to its material, and gives them back when the frame
is dropped ([ADR-0120](adr/0120-a-frame-that-owns-what-it-draws.md)). Drawing it costs the same,
within the runs' spread; so do the passes on the GPU.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 19.84 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 22.44 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 21.11 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 22.52 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 142.6 µs |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 265.4 µs |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1280 × 800 | 93539 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 21.83 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 21.97 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 22.63 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 22.75 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 163.0 µs |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 358.0 µs |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1920 × 1080 | 95310 |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 20.31 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, 90th percentile of 8 | 21.01 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 21.58 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, 90th percentile of 8 | 22.24 ms |
| `render.instances.100k` | scene pass on the GPU at 2560 × 1440, median of what 8 frames reported | 193.1 µs |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 495.4 µs |
| `render.instances.100k` | draw calls at 2560 × 1440: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 2560 × 1440 | 95310 |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 14.41 ms |
| `world.frame.100k` | `FrameBuilder::build`, 90th percentile of 20 | 14.61 ms |
| `world.frame.100k` | instances in a frame | 100000 |

## M6a.7b, before, RX 6900 XT

Commit `09adade`, on 2026-10-21: the save that compares the world with a start world that the game
makes again, with `world.save.100k`. The build is not measured in this section, nor in the next. A
second run gave the save 655.03 ms at the median, its load 8.62 ms, its size 62 kB.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `world.save.100k` | save of 100000 entities, 1000 moved, the level spawned again to compare with, as a game makes its start, median of 5 | 690.68 ms |
| `world.save.100k` | its load, median of 5 | 9.33 ms |
| `world.save.100k` | its size | 62 kB |

## M6a.7b, RX 6900 XT

Commit `7dffb22`, on 2026-10-21, measured as the section above: the level settled, the save
without a start world ([ADR-0125](adr/0125-saves-per-scene.md)). A second run gave the save
7.08 ms at the median, its load 9.80 ms. The save costs what changed: the values changed, read
from the copies that the world kept of them, and one walk of the world's entities without their
components; its size is the same, and so is its load, which applies what changed.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `world.save.100k` | save of 100000 entities, 1000 moved, median of 5 | 6.82 ms |
| `world.save.100k` | its load, median of 5 | 9.77 ms |
| `world.save.100k` | its size | 62 kB |

## M6a.8a, RX 6900 XT

Commit `1dbe75c`, on 2026-10-22: views apart from the renderer
([ADR-0126](adr/0126-views-apart-from-the-renderer.md)). The GPU memory is what wgpu's allocator
counts (`Gpu::memory_in_use`), without what the driver keeps for itself, printed by the test
`four_views_take_one_cascades_atlas_where_four_renderers_took_four` of `slime-render`'s
`tests/views.rs`: four views of 1280 × 720 drawing a floor and two cubes under a sun that casts
shadows, with the bloom, with one renderer, against four renderers drawing a view each; the
outputs, created before, are not counted. On lavapipe the same test gave 279.7 MiB and 471.7 MiB.
The benchmark `render.instances.100k`, which draws through one view, costs what it cost at M6a.4,
in its section above; the build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a debug build of the
test and a release build of the benchmark.

| Benchmark or test | Measure | Value |
|---|---|---|
| `tests/views.rs` | GPU memory of four views of 1280 × 720 with the sun, one renderer | 296.4 MiB |
| `tests/views.rs` | GPU memory of four renderers with a view each | 491.9 MiB |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 19.33 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 19.57 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 20.25 ms |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 264.7 µs |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 19.60 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 20.61 ms |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 355.0 µs |
| `render.instances.100k` | CPU of `Renderer::render` at 2560 × 1440, median of 8 | 20.91 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 2560 × 1440, median of 8 | 21.88 ms |
| `render.instances.100k` | passes on the GPU, summed at 2560 × 1440, median of what 8 frames reported | 493.3 µs |

## M6b.1a, RX 6900 XT

Commit `643302a`, on 2026-10-22: the world's commands, which give back what undoes them
([ADR-0134](adr/0134-the-editors-core.md)). The benchmark `world.undo.1k` is new: a subtree of
1 000 entities, each with a name, a transform and a light, in a level of 100 000, deleted by the
world's command, then restored by the command that deleting gave back, twenty times. The audit of
0.4 estimated 10 to 15 ms for the two ([ADR-0109](adr/0109-stable-references-and-undo.md)). The
build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `world.undo.1k` | 1000 entities deleted, in a level of 100000, median and 90th percentile of 20 | 1.37 ms / 1.82 ms |
| `world.undo.1k` | restored, median and 90th percentile of 20 | 1.83 ms / 2.15 ms |
| `world.undo.1k` | deleted then restored, median and 90th percentile of 20 | 3.24 ms / 4.00 ms |

## M6b.2, RX 6900 XT

Commit `97a0815`, on 2026-10-23: the interface's text ([ADR-0136](adr/0136-the-interfaces-text.md)).
The benchmarks `ui.text.labels.1k`, `ui.text.paragraphs` and `ui.text.raster` are new, and measure
what the study of the UI framework measured on this machine
([ADR-0132](adr/0132-the-engines-ui-framework.md)), with the fonts of slime-ui's tests named in
their stacks where the study let fontconfig's fallback find most of them. The milestone asks that
they stay within 20 % of the study's figures. They do, or are under them: 1 000 labels take 7.45 ms
against the study's 7.0 ms; every paragraph that the study measured takes less than it did, the
study counting the system's fallback, Arabic most of all; glyphs rasterize within the study's
figures. One figure is above: a paragraph's lines broken again in another width, 71.4 µs against the
study's 20 to 45 µs, because `TextLayout::set_bounds` also gathers the glyphs again for drawing,
which the study did not. Timed once inside it, in a build instrumented for that and not kept,
breaking the lines took 21 µs, aligning them 70 ns and gathering the glyphs 48 µs. The build is not
measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `ui.text.labels.1k` | 1 000 labels laid out, median of 15 | 7.45 ms |
| `ui.text.labels.1k` | 1 000 labels laid out, 90th percentile of 15 | 7.53 ms |
| `ui.text.paragraphs` | a paragraph of 2123 characters of english laid out, median of 15 | 357.9 µs |
| `ui.text.paragraphs` | a paragraph of 2025 characters of arabic laid out, median of 15 | 810.0 µs |
| `ui.text.paragraphs` | a paragraph of 2102 characters of hindi laid out, median of 15 | 868.9 µs |
| `ui.text.paragraphs` | a paragraph of 2028 characters of thai laid out, median of 15 | 576.6 µs |
| `ui.text.paragraphs` | a paragraph of 2026 characters of japanese laid out, median of 15 | 1.16 ms |
| `ui.text.paragraphs` | a paragraph of 2003 characters of chinese laid out, median of 15 | 490.1 µs |
| `ui.text.paragraphs` | a paragraph of 2069 characters of emoji laid out, median of 15 | 621.9 µs |
| `ui.text.paragraphs` | the English paragraph's lines broken again in another width, median of 15 | 71.4 µs |
| `ui.text.raster` | a Latin letter rasterized at 14 pixels, median of 15 | 1.2 µs |
| `ui.text.raster` | a Latin letter rasterized at 32 pixels, median of 15 | 1.9 µs |
| `ui.text.raster` | a Latin letter rasterized at 64 pixels, median of 15 | 3.1 µs |
| `ui.text.raster` | a Chinese character rasterized at 14 pixels, median of 15 | 4.0 µs |
| `ui.text.raster` | a Chinese character rasterized at 32 pixels, median of 15 | 6.7 µs |
| `ui.text.raster` | a Chinese character rasterized at 64 pixels, median of 15 | 10.9 µs |
| `ui.text.raster` | an emoji rasterized at 14 pixels, median of 15 | 201.6 µs |
| `ui.text.raster` | an emoji rasterized at 32 pixels, median of 15 | 262.9 µs |
| `ui.text.raster` | an emoji rasterized at 64 pixels, median of 15 | 377.2 µs |

The memory that a laid-out text holds, which `TextLayout::memory` estimates for `TextCache`'s
budget, was measured with an allocator that counts the bytes it hands out, in a program outside the
repository, since the engine's code holds no `unsafe`: 100 layouts kept of each text, of 20
characters and of some 2 000, laid out 400 pixels wide, none cut. The estimate is fitted to these
figures: 3 KiB, 50 bytes per byte of text, 16 per glyph and some 400 per run.

| Text | Bytes of text | Glyphs | Runs | Measured per layout | Estimated | Estimate against measure |
|---|---|---|---|---|---|---|
| English, 20 characters | 20 | 20 | 1 | 5 000 B | 4 830 B | −3 % |
| English, 2 123 characters | 2 127 | 2 119 | 37 | 150 291 B | 159 532 B | +6 % |
| Arabic, 20 characters | 37 | 26 | 1 | 5 840 B | 5 776 B | −1 % |
| Arabic, 2 025 characters | 3 443 | 2 534 | 156 | 302 834 B | 280 126 B | −7 % |
| Hindi, 20 characters | 54 | 20 | 1 | 6 677 B | 6 530 B | −2 % |
| Hindi, 2 102 characters | 5 396 | 1 916 | 28 | 315 475 B | 315 792 B | 0 % |
| Thai, 20 characters | 60 | 21 | 1 | 6 965 B | 6 846 B | −2 % |
| Thai, 2 028 characters | 6 034 | 2 044 | 33 | 345 195 B | 351 930 B | +2 % |
| Japanese, 20 characters | 60 | 20 | 7 | 8 359 B | 9 266 B | +11 % |
| Japanese, 2 026 characters | 6 078 | 2 026 | 894 | 710 761 B | 704 688 B | −1 % |
| Chinese, 20 characters | 60 | 20 | 1 | 6 970 B | 6 830 B | −2 % |
| Chinese, 2 003 characters | 6 009 | 2 003 | 72 | 355 495 B | 367 106 B | +3 % |
| English with emoji, 20 characters | 22 | 20 | 3 | 5 201 B | 5 742 B | +10 % |
| English with emoji, 2 069 characters | 2 873 | 1 913 | 349 | 362 388 B | 320 208 B | −12 % |

## M6b.3a, RX 6900 XT

Commit `6fc0c78`, on 2026-10-23: the interface's canvas ([ADR-0137](adr/0137-the-canvas.md)), and
the high tier at 3840 × 2160 ([ADR-0138](adr/0138-the-high-tier-at-3840-2160.md)). The render
benchmarks measure the high tier at 3840 × 2160, where the sections before measured 2560 × 1440;
`render.canvas` is new. ADR-0137 bounds the interface's GPU time on each tier: the game's menu holds
it at every tier, and the editor's screen at the modest and high tiers, with room to spare. Writing
the canvas's items costs the CPU about a third of a microsecond each. The machine was otherwise
idle. The build is not measured.

How the canvas came to its figures, measured during the milestone on the working tree, each pair of
runs one right after the other, the versions before not kept. The GPU also draws the owner's
desktop, whose work moved the figures by a fifth over the afternoon: only the figures of one row
compare. The editor's screen, its colors mixed linearly unless a row says otherwise:

| Change | Measure | Before | After |
|---|---|---|---|
| The item read again by the fragment shader, rather than handed on as values of the vertices | GPU at 1280 × 800 | 101.2 µs | 76.3 µs |
| An experiment, not kept: the fragment shader returning the item's color alone, what writing the canvas's pixels costs | GPU at 1280 × 800 | 76.3 µs | 40.7 µs |
| Raph Levien's shadows and the items cut to their clip, rather than shadows integrated over four rows | GPU at 1280 × 800, 1920 × 1080 and 2560 × 1440 | 62.7, 110.3 and 192.2 µs | 44.3, 75.7 and 128.9 µs |
| Colors mixed as sRGB values, encoded once per item on the CPU, against not encoded, in turn three times | GPU at 1280 × 800 | 53.9, 53.2 and 53.0 µs | 50.3, 53.4 and 54.0 µs |

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 2.28 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 3.04 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 2.65 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 3.59 ms |
| `render.instances.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 39.8 µs |
| `render.instances.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 151.6 µs |
| `render.instances.10k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1280 × 800 | 9343 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 2.23 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 2.54 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 2.62 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 2.82 ms |
| `render.instances.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 53.2 µs |
| `render.instances.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 220.5 µs |
| `render.instances.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 1920 × 1080 | 9517 |
| `render.instances.10k` | CPU of `Renderer::render` at 3840 × 2160, median of 30 | 2.40 ms |
| `render.instances.10k` | CPU of `Renderer::render` at 3840 × 2160, 90th percentile of 30 | 2.57 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 3840 × 2160, median of 30 | 3.23 ms |
| `render.instances.10k` | frame, until the GPU finished it, at 3840 × 2160, 90th percentile of 30 | 3.44 ms |
| `render.instances.10k` | scene pass on the GPU at 3840 × 2160, median of what 30 frames reported | 129.3 µs |
| `render.instances.10k` | passes on the GPU, summed at 3840 × 2160, median of what 30 frames reported | 637.0 µs |
| `render.instances.10k` | draw calls at 3840 × 2160: scene, shadow cascades | 8, 3 |
| `render.instances.10k` | instances that the scene pass drew at 3840 × 2160 | 9517 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 1.65 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 30 | 2.12 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, median of 30 | 1.80 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 30 | 2.33 ms |
| `render.unseen.10k` | scene pass on the GPU at 1280 × 800, median of what 30 frames reported | 2.3 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1280 × 800, median of what 30 frames reported | 113.5 µs |
| `render.unseen.10k` | draw calls at 1280 × 800: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1280 × 800 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 1.34 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 30 | 1.40 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, median of 30 | 1.51 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 30 | 1.58 ms |
| `render.unseen.10k` | scene pass on the GPU at 1920 × 1080, median of what 30 frames reported | 2.4 µs |
| `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080, median of what 30 frames reported | 168.3 µs |
| `render.unseen.10k` | draw calls at 1920 × 1080: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 1920 × 1080 | 0 |
| `render.unseen.10k` | CPU of `Renderer::render` at 3840 × 2160, median of 30 | 1.42 ms |
| `render.unseen.10k` | CPU of `Renderer::render` at 3840 × 2160, 90th percentile of 30 | 1.48 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 3840 × 2160, median of 30 | 2.06 ms |
| `render.unseen.10k` | frame, until the GPU finished it, at 3840 × 2160, 90th percentile of 30 | 2.12 ms |
| `render.unseen.10k` | scene pass on the GPU at 3840 × 2160, median of what 30 frames reported | 2.8 µs |
| `render.unseen.10k` | passes on the GPU, summed at 3840 × 2160, median of what 30 frames reported | 480.3 µs |
| `render.unseen.10k` | draw calls at 3840 × 2160: scene, shadow cascades | 0, 4 |
| `render.unseen.10k` | instances that the scene pass drew at 3840 × 2160 | 0 |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 19.14 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, 90th percentile of 8 | 19.60 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, median of 8 | 19.85 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800, 90th percentile of 8 | 20.79 ms |
| `render.instances.100k` | scene pass on the GPU at 1280 × 800, median of what 8 frames reported | 146.3 µs |
| `render.instances.100k` | passes on the GPU, summed at 1280 × 800, median of what 8 frames reported | 268.3 µs |
| `render.instances.100k` | draw calls at 1280 × 800: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1280 × 800 | 93539 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 21.34 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, 90th percentile of 8 | 21.60 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, median of 8 | 22.09 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080, 90th percentile of 8 | 22.35 ms |
| `render.instances.100k` | scene pass on the GPU at 1920 × 1080, median of what 8 frames reported | 167.9 µs |
| `render.instances.100k` | passes on the GPU, summed at 1920 × 1080, median of what 8 frames reported | 359.3 µs |
| `render.instances.100k` | draw calls at 1920 × 1080: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 1920 × 1080 | 95310 |
| `render.instances.100k` | CPU of `Renderer::render` at 3840 × 2160, median of 8 | 21.42 ms |
| `render.instances.100k` | CPU of `Renderer::render` at 3840 × 2160, 90th percentile of 8 | 21.72 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 3840 × 2160, median of 8 | 23.30 ms |
| `render.instances.100k` | frame, until the GPU finished it, at 3840 × 2160, 90th percentile of 8 | 23.72 ms |
| `render.instances.100k` | scene pass on the GPU at 3840 × 2160, median of what 8 frames reported | 289.5 µs |
| `render.instances.100k` | passes on the GPU, summed at 3840 × 2160, median of what 8 frames reported | 941.7 µs |
| `render.instances.100k` | draw calls at 3840 × 2160: scene, shadow cascades | 8, 2 |
| `render.instances.100k` | instances that the scene pass drew at 3840 × 2160 | 95310 |
| `render.shaders` | pipelines made again, shaders unchanged, median of 5 | 11.92 ms |
| `render.shaders` | pipelines made again after an edit of the scene's shader, median of 5 | 11.67 ms |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1280 × 800, median of 30 | 659.6 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1280 × 800, 90th percentile of 30 | 704.1 µs |
| `render.canvas` | canvas on the GPU, the editor's screen at 1280 × 800, median of what 30 frames reported | 44.5 µs |
| `render.canvas` | items and draws, the editor's screen at 1280 × 800 | 19475, 17 |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1280 × 800, median of 30 | 207.5 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1280 × 800, 90th percentile of 30 | 214.3 µs |
| `render.canvas` | canvas on the GPU, the game's menu at 1280 × 800, median of what 30 frames reported | 30.7 µs |
| `render.canvas` | items and draws, the game's menu at 1280 × 800 | 4155, 3 |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1920 × 1080, median of 30 | 646.8 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1920 × 1080, 90th percentile of 30 | 654.9 µs |
| `render.canvas` | canvas on the GPU, the editor's screen at 1920 × 1080, median of what 30 frames reported | 76.0 µs |
| `render.canvas` | items and draws, the editor's screen at 1920 × 1080 | 19377, 17 |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1920 × 1080, median of 30 | 198.8 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1920 × 1080, 90th percentile of 30 | 203.8 µs |
| `render.canvas` | canvas on the GPU, the game's menu at 1920 × 1080, median of what 30 frames reported | 60.1 µs |
| `render.canvas` | items and draws, the game's menu at 1920 × 1080 | 4155, 3 |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 3840 × 2160, median of 30 | 647.5 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 3840 × 2160, 90th percentile of 30 | 664.3 µs |
| `render.canvas` | canvas on the GPU, the editor's screen at 3840 × 2160, median of what 30 frames reported | 274.7 µs |
| `render.canvas` | items and draws, the editor's screen at 3840 × 2160 | 19377, 17 |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 3840 × 2160, median of 30 | 204.0 µs |
| `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 3840 × 2160, 90th percentile of 30 | 214.1 µs |
| `render.canvas` | canvas on the GPU, the game's menu at 3840 × 2160, median of what 30 frames reported | 223.7 µs |
| `render.canvas` | items and draws, the game's menu at 3840 × 2160 | 4155, 3 |

## M6b.3b, RX 6900 XT

Commit `30fcdad`, on 2026-10-24: the interface's text drawn from a display list through
`slime-ui-render` ([ADR-0139](adr/0139-text-drawn-and-the-display-list.md)). The benchmark
`ui.draw.menu` is new: a game's menu of real text, some 2 400 glyphs, drawn through the bridge at
the hardware tiers' resolutions. Its canvas holds the interface's budget at every tier, as
[ADR-0137](adr/0137-the-canvas.md) sets it; its first draw, which rasterizes some 250 glyphs into
the atlas, takes a little over 2 ms, then the bridge takes some 0.36 ms of the CPU a frame. The
machine was otherwise idle. The build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `ui.draw.menu` | the first draw at 1280 × 800, its 254 glyphs rasterized into the atlas | 2.35 ms |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 1280 × 800, median of 30 | 362.5 µs |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 1280 × 800, 90th percentile of 30 | 370.5 µs |
| `ui.draw.menu` | canvas on the GPU at 1280 × 800, median of what 30 frames reported | 27.7 µs |
| `ui.draw.menu` | glyphs drawn, items, and the atlas's memory at 1280 × 800 | 2440, 2645, 1 MiB |
| `ui.draw.menu` | the first draw at 1920 × 1080, its 258 glyphs rasterized into the atlas | 2.10 ms |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 1920 × 1080, median of 30 | 359.2 µs |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 1920 × 1080, 90th percentile of 30 | 366.6 µs |
| `ui.draw.menu` | canvas on the GPU at 1920 × 1080, median of what 30 frames reported | 53.6 µs |
| `ui.draw.menu` | glyphs drawn, items, and the atlas's memory at 1920 × 1080 | 2440, 2645, 1 MiB |
| `ui.draw.menu` | the first draw at 3840 × 2160, its 256 glyphs rasterized into the atlas | 2.22 ms |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 3840 × 2160, median of 30 | 358.9 µs |
| `ui.draw.menu` | CPU of `UiRenderer::draw` at 3840 × 2160, 90th percentile of 30 | 366.2 µs |
| `ui.draw.menu` | canvas on the GPU at 3840 × 2160, median of what 30 frames reported | 199.8 µs |
| `ui.draw.menu` | glyphs drawn, items, and the atlas's memory at 3840 × 2160 | 2440, 2645, 1 MiB |

## M6b.4a, RX 6900 XT

The interface's tree of elements, before its style sheets and themes
([ADR-0140](adr/0140-the-tree-of-elements.md)), on 2026-10-24. The benchmarks `ui.tree.editor` and
`ui.tree.list.100k` are new; they use the CPU alone, an AMD Ryzen 7 5800X. A frame of the list of
100 000 rows holds the budget that ADR-0140 sets, 0.25 ms at its 90th percentile, scrolled or
standing still: the frames that build new rows, one in three, are those of that percentile. A tree
of the editor's size takes 2.4 ms after one value of its inspector changed, its panel built again,
and 0.28 ms with nothing changed, which gathers the display list from what its elements drew before.
The machine was otherwise idle. The build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `ui.tree.editor` | elements | 12487 |
| `ui.tree.editor` | items of the display list | 9180 |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn, median of 15 | 133.98 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn, 90th percentile of 15 | 143.64 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed, median of 15 | 2.36 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed, 90th percentile of 15 | 2.40 ms |
| `ui.tree.editor` | a frame with nothing changed, median of 15 | 280.0 µs |
| `ui.tree.editor` | a frame with nothing changed, 90th percentile of 15 | 303.8 µs |
| `ui.tree.list.100k` | elements | 164 |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, median of 15 | 58.8 µs |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, 90th percentile of 15 | 142.9 µs |
| `ui.tree.list.100k` | a frame standing still, median of 15 | 3.1 µs |
| `ui.tree.list.100k` | a frame standing still, 90th percentile of 15 | 3.2 µs |

## M6b.4b, RX 6900 XT

Style sheets and themes ([ADR-0141](adr/0141-style-sheets-and-themes.md)), on 2026-10-25, on the
CPU alone, an AMD Ryzen 7 5800X. `ui.tree.editor` now styles its tree with a style sheet and a
theme, and measures a frame after the theme changed, which styles every element again, draws it
again, and gathers the display list: 16 ms. Made each time through reflection, the styles took
228 ms in that frame, and the first frame 358 ms; kept for the rules that select an element and its
own style, and shared, they take what this table says, the first frame as long as before styles
came. The buttons and panels that the style sheet fills add 1 533 items to the display list. The
machine was otherwise idle. The table was taken before a read-only review's fixes, which add a
comparison to each element styled again; taken again after them, while another program held three
quarters of a core, its frames took 4 to 17 % longer. The build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `ui.tree.editor` | elements | 12487 |
| `ui.tree.editor` | items of the display list | 10713 |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn, median of 15 | 131.38 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn, 90th percentile of 15 | 141.03 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed, median of 15 | 2.45 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed, 90th percentile of 15 | 2.48 ms |
| `ui.tree.editor` | a frame with nothing changed, median of 15 | 291.7 µs |
| `ui.tree.editor` | a frame with nothing changed, 90th percentile of 15 | 298.2 µs |
| `ui.tree.editor` | a frame after the theme changed, every element styled again, median of 15 | 15.70 ms |
| `ui.tree.editor` | a frame after the theme changed, every element styled again, 90th percentile of 15 | 15.95 ms |
| `ui.tree.list.100k` | elements | 164 |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, median of 15 | 55.3 µs |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, 90th percentile of 15 | 140.8 µs |
| `ui.tree.list.100k` | a frame standing still, median of 15 | 3.1 µs |
| `ui.tree.list.100k` | a frame standing still, 90th percentile of 15 | 3.2 µs |

## M6b.8, RX 6900 XT

The dev overlay's world panel on the engine's interface
([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)), on 2026-10-27, on the CPU
alone, an AMD Ryzen 7 5800X, before the programs move onto it. egui's world panel cost 125 to
145 ms a frame over 100 000 entities (G46); this one, standing still, scrolled, or after the entity
selected changed, costs what one over a few entities does: its list builds only the rows that show,
and it builds the entity selected again only once it changed. A frame after an entity was renamed,
or spawned or despawned, makes the list of entities again, every name read and filtered: 7 ms at
100 000 entities, as egui's panel did too. The machine was not quite idle: `ui.tree.list.100k`,
run beside it, took 1.2 times its figure of M6b.4b while scrolled, and 1.5 times standing still.
The build is not measured.

16 logical CPUs, linux on x86_64, GPU `AMD Radeon RX 6900 XT (RADV NAVI21)`, a release build.

| Benchmark | Measure | Value |
|---|---|---|
| `ui.tree.list.100k` | elements | 164 |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, median of 15 | 66.2 µs |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels, 90th percentile of 15 | 182.7 µs |
| `ui.tree.list.100k` | a frame standing still, median of 15 | 4.5 µs |
| `ui.tree.list.100k` | a frame standing still, 90th percentile of 15 | 4.6 µs |
| `devui.world_panel.100k` | elements | 61 |
| `devui.world_panel.100k` | a frame standing still, median of 15 | 4.3 µs |
| `devui.world_panel.100k` | a frame standing still, 90th percentile of 15 | 5.3 µs |
| `devui.world_panel.100k` | a frame whose world changed, median of 15 | 98.0 µs |
| `devui.world_panel.100k` | a frame whose world changed, 90th percentile of 15 | 113.7 µs |
| `devui.world_panel.100k` | a frame scrolled by a row, median of 15 | 29.8 µs |
| `devui.world_panel.100k` | a frame scrolled by a row, 90th percentile of 15 | 35.3 µs |
| `devui.world_panel.100k` | a frame after an entity was renamed, median of 15 | 6.93 ms |
| `devui.world_panel.100k` | a frame after an entity was renamed, 90th percentile of 15 | 7.62 ms |

## M6b.8b, Ryzen 7 5800X

Commit `616e799`, on 2026-10-27: what *Hunna Wood*'s development build adds to its build for
shipping, now that the dev overlay is in the first alone
([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md)), a release build on an AMD Ryzen
7 5800X, 16 logical CPUs, after the build for shipping, its dependencies built. Building the game
alone again takes 6.0 s; the development build, after the build for shipping, takes 17.0 s, as it
builds the development channel, the overlay, the canvas's bridge, the editor's look and the crates
whose features change, and the game. The overlay on egui was estimated to cost about 10 s of the
game's release build, which the build for shipping paid then. The benchmarks are not measured.

| Build | Measure | Value |
|---|---|---|
| `cargo build --release -p hunnawood --no-default-features` | the game alone built again | 6.0 s |
| `cargo build --release -p hunnawood` | after the build for shipping | 17.0 s |

## M6c.0, Ryzen 7 5800X

Commits `b5adc5a` and `9771c5c`, on 2026-10-27: the development channel's round trip, and the
agent's session that drives *Hunna Wood* in the checks, on an AMD Ryzen 7 5800X with lavapipe. Each
message of the channel went out in four writes, on sockets that held a write until the one before was
acknowledged, which the receiver delays: a request waited for that delay whatever the game's frame
rate. Written in one write, but for a payload, which follows in a second, and with Nagle's
algorithm off at both ends, it waits for nothing; no delayed acknowledgement remains in the round
trip. The round trip is the median of 21 requests that a
thread answers at once, on the loopback, as `slime-channel`'s test
`a_request_is_answered_in_well_under_the_delay_of_an_acknowledgement` measures it, the fix undone
for the first figure.

The session (`slime-mcp`'s test `drive`) waits for a frame of the game at each request, and a frame
of the zone with its shadows took about 13 s on four of the machine's cores (`taskset -c 0-3`, as
CI's runners have four), about 25 s on CI's runners, where the session reached its limit of 15
minutes. It now draws the view without shadows, without anti-aliasing and at half its size, set
through the MCP server once the game is paused; the game's own runs in the checks still draw the
zone whole. The benchmarks are not measured.

| Measure | Before | After |
|---|---|---|
| a request of the development channel, answered at once, median of 21 | 82 ms | 0.14 ms |
| the session `drive`, on four cores, lavapipe | 426 s | 21 s |

## M6c.2a, RX 6900 XT

On 2026-10-28, before the commits of M6c.2a: what `PASSES_PER_SUBMISSION`
(`crates/slime-render/src/graph.rs`) and the bloom cost the CPU of `Renderer::render` while the
desktop fills the GPU's memory that the CPU maps, where an editor's viewport draws
([ADR-0155](adr/0155-the-editors-design.md), [ADR-0158](adr/0158-the-viewport.md)). On an AMD Ryzen
7 5800X and an RX 6900 XT through RADV (Mesa 26.2.4), whose memory that the CPU maps is a window of
256 MiB without resizable BAR, which the owner's desktop and its programs held whole at each run
(`mem_info_vis_vram_used` at 268 435 456 bytes before each). A release build, the benchmark
`render.instances.10k` (`benches/README.md`), its scene's bloom at its strength of 0.04 or at 0,
`PASSES_PER_SUBMISSION` changed for each run and given back after. Medians of 30 frames, in
milliseconds of CPU, at 1280 × 800, 1920 × 1080 and 3840 × 2160; the GPU's passes, summed, took
0.18, 0.26 and 0.69 ms whatever the passes per submission. A second run of 4, 8 and 16 with the
bloom gave the 90th percentiles of the last table, and medians within 0.2 ms of the first's.

| Passes per submission | Bloom | 1280 × 800 | 1920 × 1080 | 3840 × 2160 |
|---|---|---|---|---|
| 1 | on | 8.26 | 8.88 | 9.72 |
| 2 | on | 5.30 | 6.13 | 6.64 |
| 4, today's | on | 4.23 | 4.68 | 5.30 |
| 8 | on | 3.77 | 4.43 | 4.82 |
| 16, a whole frame | on | 3.51 | 4.12 | 4.65 |
| 1 | off | 3.67 | 3.62 | 3.57 |
| 2 | off | 2.94 | 2.97 | 2.97 |
| 4, today's | off | 2.92 | 2.96 | 2.87 |
| 8 | off | 2.67 | 2.61 | 2.59 |
| 16, a whole frame | off | 2.63 | 2.53 | 2.51 |

| Passes per submission, bloom on | 1280 × 800, 90th percentile | 1920 × 1080 | 3840 × 2160 |
|---|---|---|---|
| 4, today's | 4.59 | 5.18 | 5.44 |
| 8 | 3.90 | 4.52 | 5.05 |
| 16, a whole frame | 3.68 | 4.32 | 4.91 |

What it says: in the stall, a frame's CPU grows with its submissions, the bloom's many small passes
the most of them; a whole frame in one submission costs least, and its 90th percentile shows none of
the occasional 8 ms that [ADR-0041](adr/0041-render-graph.md) measured for it at M3b.8, so that the
reason to keep 4 holds no longer on this machine. The owner chose 16 on 2026-10-28
([ADR-0158](adr/0158-the-viewport.md)), which the benchmarks measure from M6c.2a's commits on. The
viewport draws only when what it shows changes, which hides most of it: flying draws it at every
frame, at some 4 to 5 ms of CPU here.

## M6c.4d, RX 6900 XT

On 2026-10-28, from the commits of M6c.4d: Play's time to control, from the request to play to the
first state of the game whose time it no longer holds, which Play measures and the editor's log
says, as `cargo run [--release] -p slime-benches -- play.zone play.level.100k` reads it from an
editor run without its window (`benches/README.md`): five runs after a first, which builds the game
and fills the system's caches. Of each time, the editor took a part writing the level, before Play's
thread starts, and cargo a part finding nothing to build. *Hunna Wood*'s zone is played in a window
on the owner's compositor, drawn by the RX 6900 XT; the level of 100 000 entities by the `world`
example, without a window. Release builds the editor and the game in release, debug in the default
profile. Two runs of the benchmarks, on the owner's desktop, gave medians apart by up to 0.4 s on
the level of 100 000 entities in release and 1.4 s in debug; the table holds the last of each.

| Measure | Release | Debug |
|---|---|---|
| Play on the zone, to control, median of 5 | 0.60 s | 1.15 s |
| Play on the zone, to control, 90th percentile of 5 | 0.94 s | 1.26 s |
| of it, the editor writing the zone, median of 5 | 0.004 s | 0.018 s |
| of it, cargo finding nothing to build, median of 5 | 0.16 s | 0.14 s |
| Play on a level of 100 000 entities, to control, median of 5 | 1.95 s | 7.61 s |
| Play on a level of 100 000 entities, to control, 90th percentile of 5 | 2.22 s | 9.35 s |
| of it, the editor writing the level, median of 5 | 0.60 s | 2.68 s |
| of it, cargo finding nothing to build, median of 5 | 0.20 s | 0.24 s |

What it says: on the game's largest level, the zone, Play gives control well within the budget of
[ADR-0110](adr/0110-how-the-editor-runs-a-games-code.md), in either build, so that the game stays a
process of its own. The level of 100 000 entities is within it in release, and far over it in
debug: the editor writing the level takes a third of the time, and the game's start, reading the
level and spawning it without optimizations, most of the rest. That level is the examples' yard with
100 000 entities more, a name for each of their 1 000 parents and a parent for each of the others,
none drawn: entities with a transform each would not fit one scene file, which holds at most
`slime_serialize::MAX_VALUES` values. In a headless Weston, the machine's Vulkan driver refuses the
window's surface, and the game draws with llvmpipe: Play on the zone took 8.6 s there, which
measures the CPU's drawing, not Play.

## M6c.5a, Ryzen 7 5800X

On 2026-10-29, from the commits of M6c.5a, on the CPU alone, in a release build, as
`cargo run --release -p slime-benches -- editor devui` measures them: the editor's hierarchy over
100 000 named entities, 1 000 roots of 99 children each, every root unfolded
([ADR-0167](adr/0167-the-hierarchy.md)), and the dev overlay's world panel, whose list now reads
again the names that changed at a rename rather than listing the world again, which M6b.8 measured
at 6.93 ms.

| Benchmark | Measure | Value |
|---|---|---|
| `editor.hierarchy.100k` | elements | 184 |
| `editor.hierarchy.100k` | a frame standing still, median of 15 | 4.4 µs |
| `editor.hierarchy.100k` | a frame standing still, 90th percentile of 15 | 4.6 µs |
| `editor.hierarchy.100k` | a frame scrolled by a row, median of 15 | 145.5 µs |
| `editor.hierarchy.100k` | a frame after an entity was renamed, median of 15 | 56.7 µs |
| `editor.hierarchy.100k` | a frame that runs a search, once the typing paused, median of 15 | 5.43 ms |
| `editor.hierarchy.100k` | a frame that runs a search, once the typing paused, 90th percentile of 15 | 6.08 ms |
| `editor.hierarchy.100k` | a frame after an entity was spawned, the rows made again, median of 15 | 1.02 ms |
| `devui.world_panel.100k` | a frame after an entity was renamed, median of 15 | 602.8 µs |
| `devui.world_panel.100k` | a frame after an entity was renamed, 90th percentile of 15 | 1.09 ms |

What it says: standing still, scrolled and after a rename, the hierarchy stays within the budget of
a list's frame of [ADR-0140](adr/0140-the-tree-of-elements.md), whatever the world's size, building
the rows in sight alone. A change of the world's structure makes the rows of the whole tree again,
about a millisecond at 100 000 entities, which a frame that spawns or reparents pays once. The
search reads every name, some 5 ms, once the typing paused: a frame that it runs in passes a list's
budget, and stays within one of a display at 60 Hz; it took 9 ms before it compared names without
copying them. The world panel's frame after a rename takes a tenth of what it did.

## M6c.5b, Ryzen 7 5800X

On 2026-10-29, on the CPU alone, in a release build, as
`cargo run --release -p slime-benches -- world.deep` measures them: a hierarchy 10 000 deep, each
entity the child of the one before (`benches/README.md`), before and after G32's walks of every
entity's ancestors were made linear ([ADR-0168](adr/0168-rearranging-the-hierarchy.md)). Before is
the world of `c2288c8` measured by the same benchmark.

| Measure | Before | After |
|---|---|---|
| 10 000 entities spawned, each the child of the one before, once | 122.95 ms | 5.62 ms |
| `World::save`, each moved, median of 5 | 337.16 ms | 60.33 ms |
| `World::interpolated_transform` of each, carried by its root, median of 20 | 160.81 ms | 432.2 µs |

What it says: each of the three walks cost the square of the hierarchy's depth, and costs it no
longer. What the save still takes is that of 10 000 entities changed, whatever their depth: a flat
world of as many, each moved, takes as long, and twice as many take some 2.3 times as long.

## M6c.5e, Ryzen 7 5800X, NVMe

On 2026-11-05, in a release build: a file of 1.6 KB, the size of the editor's layout file, written
whole as `slime_cook::write` writes it, a temporary file synced to the disk then renamed over the
file, 50 times in the user's home, on ext4 over an NVMe drive
([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).

| Measure | Value |
|---|---|
| One write, median | 0.65 ms |
| One write, 90th percentile | 0.74 ms |
| One write, slowest | 0.96 ms |

What it says: a write costs a large part of a frame's budget at 240 Hz, so the editor writes its
layout once it has stood still for half a second, not at each change. Not measured on Windows.

## M6c.5e, CI's runners

GitHub's hosted runners, on 2026-11-04 and 2026-11-05. Each job's limit is 20 minutes
([ADR-0175](adr/0175-the-quality-bar.md)).

| Commit | Job | Time |
|---|---|---|
| `9edb2f8` | `check (headless)`, the longest Linux job | 16 min 52 s |
| `9edb2f8` | `windows` | 19 min 18 s |
| five runs of 2026-11-04 and 2026-11-05 | `windows` | from 13 min 44 s to 19 min 18 s, its tests' step varying most |

## M6c.Q1, CI's runners

GitHub's hosted runners, on 2026-11-05, commit `23d4027`, its run green.

| Job | Time |
|---|---|
| `windows` | 17 min 57 s |
| `check (headless)` | 11 min 44 s |
| `windows-release` | 10 min 53 s |
| `check (windowed)` | 5 min 15 s |
| `check (game)` | 4 min 35 s |

## M6c.N, CI's runners

GitHub's hosted runners, on 2026-11-05, commit `0a858f8`, its run green. The rename changed
comments in the cooker's sources, which the cooked zone's key holds: `check (game)` and `windows`
cooked the zone again, `windows`'s step taking 4 min 15 s in place of about 1 min, and `windows`
passed the limit of 20 minutes.

| Job | Time |
|---|---|
| `windows` | 21 min 43 s, its tests 14 min 11 s |
| `windows-release` | 16 min 44 s |
| `check (headless)` | 13 min 36 s |
| `check (game)` | 9 min 37 s |
| `check (windowed)` | 5 min 10 s |

## M6c.Q2a, CI's runners

GitHub's hosted runners, on 2026-11-05, commit `4164455`, its run green. The cooked zone came from
the cache: the cooker's packages did not change. The checks of rest
([ADR-0185](adr/0185-rest-checked-in-ci.md)) watch the editor in `check (windowed)`, in place of
the old check's 11 seconds, and Hunna Wood paused in `check (game)`, whose `drive` test took 54 s;
their own test runs in `check (headless)`.

| Job | Time |
|---|---|
| `windows` | 18 min 37 s, its tests 13 min 51 s |
| `check (headless)` | 14 min 18 s |
| `windows-release` | 14 min 11 s |
| `check (game)` | 7 min 10 s |
| `check (windowed)` | 5 min 23 s |

At rest, on the Ryzen 7 5800X in a headless Weston with lavapipe, before the milestone: the editor's
53 threads, 52 still and `blocking-1` switching 21 times in 10 s; Hunna Wood paused, its 16 threads
of lavapipe each switching about 500 times in 10 s. After it: no thread of either switches, runs,
starts or ends in 10 s.

## M6c.Q2b, Ryzen 7 5800X and RX 6900 XT

On 2026-11-05, from commit `f70f42a`, in a release build, the machine at rest, its desktop and
nothing else running. The editor's whole interface
([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)) as
`cargo run --release -p slime-benches -- editor.window` and `-- editor.window.zone` measure it, at
3840 × 2160, on the RX 6900 XT through RADV, offscreen, without resizable BAR: each frame whole,
the core's part, the interface built, styled, laid out and gathered, then drawn through the
canvas; and its part building the interface. Of 15 frames, the two levels' frames in turn.

| Benchmark | Frame | Whole, median | Whole, 90th percentile | Built, median | Built, 90th percentile |
|---|---|---|---|---|---|
| `editor.window.zone` | standing still | 161.8 µs | 172.7 µs | 18.3 µs | 19.1 µs |
| `editor.window.zone` | after the selection changed | 183.3 µs | 193.4 µs | 38.8 µs | 47.7 µs |
| `editor.window.zone` | after a step | 471.6 µs | 667.7 µs | 323.9 µs | 393.8 µs |
| `editor.window.entities`, 10 000 | standing still | 198.6 µs | 277.1 µs | 26.9 µs | 33.6 µs |
| `editor.window.entities`, 10 000 | after the selection changed | 227.6 µs | 237.1 µs | 56.5 µs | 59.0 µs |
| `editor.window.entities`, 10 000 | after a step | 603.2 µs | 626.6 µs | 413.5 µs | 445.4 µs |
| `editor.window.entities`, 100 000 | standing still | 196.6 µs | 207.9 µs | 25.5 µs | 33.1 µs |
| `editor.window.entities`, 100 000 | after the selection changed | 229.7 µs | 259.1 µs | 56.0 µs | 57.1 µs |
| `editor.window.entities`, 100 000 | after a step | 598.7 µs | 664.9 µs | 411.5 µs | 469.4 µs |

The ratio of the interface built at 100 000 entities to at 10 000: 0.95, 0.99 and 1.00, standing
still, after the selection changed and after a step. `ui.draw.menu`'s `UiRenderer::draw` took
0.37 ms a frame at 1920 × 1080 and 3840 × 2160, as in [M6b.3b](#m6b3b-rx-6900-xt).

What it says: every frame stays within the budget of the editor's interface, 1.5 ms, the dearest,
after a step, under 0.7 ms at its 90th percentile; it does not grow from 10 000 entities to
100 000. A step builds the history, the status bar and the world panel again, two thirds of its
frame.

The same day, with other programs running, a load average of 5 to 11, the canvas's draw met
[ADR-0041](adr/0041-render-graph.md)'s stall: `ui.draw.menu` took 0.86 to 2.76 ms, and the
editor's frames 0.55 to 2.4 ms whole, a frame after a step passing the budget. Memory that the CPU
maps on this GPU is a window of 256 MiB, which other programs fill; uploads then stall
([ADR-0155](adr/0155-the-editors-design.md)). On lavapipe, in a release build, the zone's frames
took 0.56 ms whole standing still and 1.54 ms after a step.

In a debug build on lavapipe, pinned to 4 cores as CI's runners have, three runs of
`--counters editor.window.entities` gave ratios of 0.98 to 1.09, against the bound of 1.5. The
counters of every benchmark that counts, the zone's apart, took 61 to 65 s there, the same each
time, and the same as a release build's.

The CPU benchmarks on every core, and pinned to 4 cores (`taskset -c 0-3`, four cores without
their second threads), the proxy of the handheld tier ([ADR-0175](adr/0175-the-quality-bar.md)),
one run after the other, the machine at rest; medians:

| Benchmark | Measure | 16 logical CPUs | 4 cores |
|---|---|---|---|
| `ui.tree.editor` | a frame after one value of the inspector changed | 3.74 ms | 3.68 ms |
| `ui.tree.editor` | a frame with nothing changed | 529.3 µs | 496.1 µs |
| `ui.tree.list.100k` | a frame scrolled by 7 pixels | 68.7 µs | 67.9 µs |
| `devui.world_panel.100k` | a frame after an entity was renamed | 1.66 ms | 1.63 ms |
| `editor.hierarchy.100k` | a frame scrolled by a row | 278.7 µs | 279.7 µs |
| `editor.hierarchy.100k` | a frame that runs a search, once the typing paused | 5.54 ms | 5.76 ms |
| `editor.hierarchy.100k` | a frame after an entity was spawned, the rows made again | 1.16 ms | 1.22 ms |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved | 3.97 ms | 3.61 ms |
| `world.save.100k` | save of 100 000 entities, 1 000 moved | 7.01 ms | 7.25 ms |
| `world.undo.1k` | deleted then restored | 2.78 ms | 2.88 ms |
| `ui.text.labels.1k` | 1 000 labels laid out | 7.87 ms | 7.84 ms |

What it says: these paths run on one thread, and lose nothing on 4 cores. The proxy pins cores of
the Ryzen 7 5800X, faster than the handheld's, at its clock: it shows what needs more than 4
cores, not the handheld's times. The hierarchy's figures are those of M6c.5a, within some 15 %;
its search still passes a list's budget (M6c.Q3).

## M6c.Q2b, CI's runners

GitHub's hosted runners, on 2026-11-05, commit `7535915`, its run green. The cooked zone came from
the cache. `check (game)` now runs the benchmarks' counters
([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)): 1 min 42 s, their build included, of which
1 min 37 s for every benchmark that counts, the zone's apart, and 2 s for the zone's.

| Job | Time |
|---|---|
| `check (headless)` | 17 min 12 s |
| `windows` | 16 min 47 s, its tests 12 min 36 s |
| `windows-release` | 10 min 59 s |
| `check (game)` | 8 min 45 s |
| `check (windowed)` | 5 min 12 s |

## M6c.Q2c, Ryzen 7 5800X

On 2026-11-05, in headless Westons 16 with lavapipe, the desktop running, a load average of 0.6
to 2.8. A hidden window rests ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).

Rest of a hidden game, as the `drive` test checks it: *Hunna Wood* minimized through
`minimize_game`, its game time running, in a debug build. With the old pacing, it was never still
for a second within 60 s: in its last second, each of its 16 threads of lavapipe switched 564 to
678 times, and its main thread 13 times. With the new one, none of its threads switches, runs,
starts or ends in 10 s. The `window` example minimized: its 38 threads switch not once in 10 s.

The frames' pacing while the window shows: the `window` example in a release build, 600 frames,
the first 10 left out, through `SLIME_TRACE` and `scripts/frame-pacing.py`, in a headless Weston
whose output refreshes at each rate (`--refresh-rate`). Intervals between the starts of frames:

| Display | Pacing | Frames a second | Mean | Standard deviation | 99th percentile | Longest |
|---|---|---|---|---|---|---|
| 50 Hz | old | 60.00 | 16.667 ms | 0.011 ms | 16.694 ms | 16.716 ms |
| 50 Hz | new | 50.00 | 20.000 ms | 0.036 ms | 20.110 ms | 20.203 ms |
| 60 Hz | old | 60.00 | 16.667 ms | 0.011 ms | 16.696 ms | 16.710 ms |
| 60 Hz | new | 60.00 | 16.667 ms | 0.009 ms | 16.693 ms | 16.773 ms |
| 144 Hz | old | 60.00 | 16.667 ms | 0.012 ms | 16.701 ms | 16.723 ms |
| 144 Hz | new | 60.00 | 16.667 ms | 0.071 ms | 16.694 ms | 17.879 ms |
| 240 Hz | old | 60.00 | 16.667 ms | 0.033 ms | 16.696 ms | 17.072 ms |
| 240 Hz | new | 60.00 | 16.667 ms | 0.014 ms | 16.697 ms | 16.778 ms |

What it says: where the display refreshes at least as often as the schedule asks, 60 times a
second by default, the frames keep [ADR-0021](adr/0021-frame-pacing.md)'s pacing, the compositor's
signal coming before the next frame is due. On a slower display, they follow it: 50 a second at
50 Hz, every image shown, where the old pacing drew 60, ten of which were never shown. A
compositor's signal that comes late shows as one longer interval, 17.9 ms once at 144 Hz.

On the owner's desktop the same day, its compositor and display, the RX 6900 XT through RADV, the
`window` example in a release build, 1 200 frames: 60.00 frames a second, intervals of a mean of
16.667 ms, a standard deviation of 0.010 ms, a 99th percentile of 16.694 ms and a longest of
16.713 ms, ADR-0021's pacing. *Hunna Wood* hidden there, in a release build: its threads switched
not once in 10 s, read from `/proc`: the compositor sends no signal to a hidden window.

## M6c.Q2c, CI's runners

GitHub's hosted runners, on 2026-11-05, commit `5002bf1`, its run green. The cooked zone came from
the cache. `check (game)`'s `drive` test watches the game minimized too
([ADR-0187](adr/0187-a-hidden-window-at-rest.md)): it took 68 s, against 54 s at M6c.Q2a.
`check (windowed)` starts one more headless Weston, at 240 Hz, for the windowed lifecycle test.

| Job | Time |
|---|---|
| `windows-release` | 13 min 57 s |
| `windows` | 11 min 49 s, its tests 9 min 8 s |
| `check (headless)` | 11 min 27 s |
| `check (game)` | 9 min 0 s |
| `check (windowed)` | 6 min 32 s |

## M6c.Q2d, Ryzen 7 5800X and RX 6900 XT

On 2026-11-06, the engine at commit `36f92bc`, in release builds, the machine at rest, its desktop
running ([ADR-0189](adr/0189-first-measures-of-time.md)); input to present with
`scripts/input-to-present.sh` as it stands after `07dd6c6`
([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).

Warm starts, as `scripts/start-times.sh --gpu` measures them, in a headless Weston 16 through its
GL renderer, the RX 6900 XT through RADV, 20 runs each after 3 that warm the system's caches. The
log's times count from the engine's start, medians; `hyperfine`'s, from the process's launch,
means; a start is the log's time to the first image plus the launch:

| Program | Launch, `--help` | First image, log | Start | Level or zone drawn whole, log | Run of `--frames 1` whole |
|---|---|---|---|---|---|
| The editor, on the yard | 1.6 ms | 176.8 ms | 178.4 ms | 173.6 ms | 190.8 ms ± 3.8 ms |
| *Hunna Wood*'s editor, on its zone | 1.6 ms | 187.6 ms | 189.1 ms | 466.0 ms, from 419.0 to 499.6 ms | 218.2 ms ± 6.7 ms |
| *Hunna Wood*, to its zone drawn | 1.7 ms | 201.1 ms | 202.8 ms | 341.9 ms, from 259.5 to 418.5 ms | 368.2 ms ± 41.2 ms |

Where the editor's start goes, from one run's trace (`SLIME_TRACE`): the window made at 3 ms; the
GPU opened, 50 ms; the system's fonts read (`system_fonts`), 23 ms; the renderer's pipelines made,
45 ms; the first frame's interface built, styled and laid out, 31 ms, and drawn, 15 ms; presented
at 176 ms.

What it says: the editor's start passes its budget of 150 ms by some 30 ms, its steps run one after
the other; the zone opened in the editor passes its budget of 300 ms; *Hunna Wood* gives control
well within its second. The yard's few meshes load within the first frame. On lavapipe the same
day, the machine not at rest, the editor's first image came 440 to 490 ms after the engine's start,
over four series.

Input to present, as `scripts/input-to-present.sh --gpu` measures it, in a headless sway 1.12
whose output refreshes at 240 Hz, through its GL renderer: `wlrctl` gives a person's input, each
program run twice, once with 200 inputs apart, 100 ms from each other, pointer moves, clicks, the
wheel and keys in turn, once with 1 000 moves of the pointer in a row, about 180 a second. Two
runs of the script, the second while another program's fuzzing started on the machine; the
intervals from an input to the end of the present of the image after it:

| Program | Inputs | Images after an input | Median | 99th percentile | Longest | Budget |
|---|---|---|---|---|---|---|
| The editor, on the yard | apart | 148, 150 | 1.87 ms, 2.07 ms | 14.07 ms, 13.53 ms | 14.10 ms, 13.64 ms | 1 frame, 4.17 ms |
| The editor, on the yard | in a row | 554, 482 | 10.12 ms, 12.66 ms | 19.24 ms, 17.54 ms | 25.83 ms, 31.16 ms | 1 frame, 4.17 ms |
| *Hunna Wood* | apart | 99, 78 | 11.10 ms, 12.36 ms | 19.35 ms, 16.74 ms | the same | 2 frames, 33.3 ms |
| *Hunna Wood* | in a row | 220, 465 | 16.04 ms, 12.78 ms | 35.01 ms, 16.83 ms | 37.32 ms, 17.09 ms | 2 frames, 33.3 ms |

What it says: the editor answers an input apart within about 2 ms at the median, but its 99th
percentile, apart and in motion, passes one frame of 4.17 ms by three to four: an input waits for
the next frame of a schedule of 60 a second, 16.7 ms ([`debt.md`](debt.md)). *Hunna Wood*'s inputs
wait for its frames at 60 a second, within its two frames but in one run in motion, where a frame
of 131 ms took its 99th percentile to 35.0 ms; it is to be measured again on a machine at rest.
Fewer than 100 images give their longest as the 99th percentile.

Variable refresh rates, on the owner's desktop, the `window` example in a release build, 1 200
frames, read by `scripts/frame-pacing.py`:

| Display | Adaptive sync | Frames a second | Mean | Standard deviation | 99th percentile | Longest |
|---|---|---|---|---|---|---|
| DP-2, 3840 × 2160 at 240 Hz | not reported on | 60.00 | 16.667 ms | 0.029 ms | 16.710 ms | 16.959 ms |
| DP-3, 1920 × 1080 at 180 Hz | on | 60.00 | 16.667 ms | 0.024 ms | 16.700 ms | 16.954 ms |

What it says: with adaptive sync on, the frames keep [ADR-0021](adr/0021-frame-pacing.md)'s pacing
as [ADR-0187](adr/0187-a-hidden-window-at-rest.md) leaves it. At 60 frames a second, which divides
both refreshes, a display that did not follow the frames would pace them the same: whether it
follows them is judged at another rate (M6c.Q2f). What the display shows the engine does not see.

## M6c.Q2d, cold starts, RX 6900 XT

On 2026-11-06, the engine at commit `36f92bc`, `scripts/start-times.sh --gpu --cold --runs 5` run by
the owner, the machine at rest: the system's caches dropped before each run
([ADR-0192](adr/0192-the-budget-of-a-cold-start.md)). Medians of the logs, means of `hyperfine`:

| Program | Launch, `--help` | First image, log | Start | Level or zone drawn whole, log | Run of `--frames 1` whole |
|---|---|---|---|---|---|
| The editor, on the yard | 16.3 ms | 395.5 ms | 411.8 ms | 396.3 ms | 447.7 ms ± 5.5 ms |
| *Hunna Wood*'s editor, on its zone | 15.5 ms | 419.7 ms | 435.2 ms | 733.3 ms | 486.7 ms ± 6.4 ms |
| *Hunna Wood*, to its zone drawn | 16.3 ms | 387.0 ms | 403.3 ms | 667.6 ms | 724.9 ms ± 17.0 ms |

What it says: a cold start costs some 230 ms more than a warm one, the program, its libraries, the
drivers and the data read from the disk again; the editor's is within its 500 ms.

## M6c.Q2d, CI's runners

GitHub's hosted runners, on 2026-11-06, commit `649467c`, its run green. The cooked zone came from
the cache. `check (windowed)` runs the editor once to its first image and once to its level drawn
whole ([ADR-0189](adr/0189-first-measures-of-time.md)).

| Job | Time |
|---|---|
| `windows` | 17 min 48 s, its tests 13 min 21 s |
| `windows-release` | 14 min 38 s |
| `check (headless)` | 12 min 14 s |
| `check (game)` | 7 min 12 s |
| `check (windowed)` | 5 min 38 s |

## M6c.Q2e, Ryzen 7 5800X and RX 6900 XT

On 2026-11-06, in release builds, [ADR-0193](adr/0193-first-measures-of-resources.md)'s measure:
`scripts/resources.sh --gpu`, a headless Weston 16 at 3840 × 2160, scale 3, through its GL renderer,
the RX 6900 XT through RADV; `hunnawood-editor` on a copy of the zone, its window 3840 × 2400,
driven through the MCP server. Memory at commit `06ddcce`, the machine busy with a virtual machine;
power from a run an hour before, the desktop at rest, its measure the same but for its reading of
the driver's sizes, which gave the same figures.

Memory and video memory, read at rest, from one run; video memory asked of the driver, of it
resident, and the system's memory that the GPU maps:

| When | Resident | Anonymous | Files | Video memory asked | Of it resident | Mapped from the system's |
|---|---|---|---|---|---|---|
| The editor on the zone | 172.9 MiB | 106.7 MiB | 62.6 MiB | 986.0 MiB | 858.0 MiB | 209.7 MiB |
| After a step and 300 undos and redos | 187.2 MiB | 108.2 MiB | 62.6 MiB | 986.1 MiB | 858.1 MiB | 223.2 MiB |
| After 100 undos and redos more | 187.2 MiB | 108.2 MiB | 62.6 MiB | 986.1 MiB | 858.1 MiB | 223.2 MiB |
| After a Play, which built the game | 187.0 MiB | 108.3 MiB | 62.3 MiB | 986.1 MiB | 858.1 MiB | 223.2 MiB |
| After 10 Plays more | 187.8 MiB | 109.2 MiB | 62.3 MiB | 986.1 MiB | 858.1 MiB | 223.2 MiB |
| *Hunna Wood* on its zone, running at 60 frames a second | 158.0 MiB | 98.3 MiB | 56.1 MiB | 1 236.5 MiB | 1 108.5 MiB | 218.8 MiB |

Over five runs, the editor on the zone at rest was 123.6 to 172.9 MiB resident, its anonymous
memory alone changing, and *Hunna Wood* 144.7 to 158.0 MiB. The editor's video memory asked was
986 MiB, but 858 MiB in one run after its undos, 128 MiB fewer, as much less mapped: most likely a
block of the GPU's memory given back once the uploads ended, which was not traced.

The editor's heap, from `scripts/resources.sh --gpu --heaptrack`, at the end of each phase:

| Run | At rest | After the step and 300 undos and redos | After the undos and redos measured | After a Play | After the Plays measured |
|---|---|---|---|---|---|
| 100 undos and redos, 10 Plays | 21.3 MiB | 28.7 MiB | 28.8 MiB | 28.8 MiB | 29.1 MiB |
| `--undos 1000 --plays 40` | 21.3 MiB | 26.1 MiB | 28.8 MiB | 28.7 MiB | 29.3 MiB |
| `--plays 100` | 25.4 MiB | 32.8 MiB | 32.8 MiB | 32.8 MiB | 33.3 MiB |

Its peak, as the zone loads, 46.2 MiB. Over the 100 Plays, the heap rose by 0.4 to 0.7 MiB within
the first ten, then moved between 33.2 and 33.6 MiB to the last.

The GPU's power, amdgpu's sensor, 120 readings over 30 s each:

| What runs | Mean | Lowest | Highest |
|---|---|---|---|
| Nothing but the desktop and Weston, before | 34.0 W | 33.0 W | 41.0 W |
| The editor at rest on the zone | 34.6 W | 33.0 W | 35.0 W |
| *Hunna Wood* at 60 frames a second, 1 804 frames in the 30 s | 71.6 W | 69.0 W | 75.0 W |
| Nothing but the desktop and Weston, after | 34.1 W | 33.0 W | 35.0 W |

What it says:

- The editor's memory, at most 173 MiB, within its budget of 256 MiB; a third of it, the program
  and its libraries mapped from their files. Its heap at rest is some 23 MiB, at its peak 46 MiB:
  much of the rest of its anonymous memory is the allocator's, which keeps in part, more or less
  from one run to the next, what the threads that load the zone freed.
- Its video memory, 986 MiB asked, within its 1.5 GiB.
- Neither undos and redos nor Play grow the heap. The first few hundred undos and redos fill some
  7 MiB once: wgpu's pool of Vulkan command buffers, which `radv_create_cmd_buffer` allocates for
  each pass that the viewport submits (`slime-gfx`'s `pass.rs`), grows as the frames that they
  draw follow each other fast, and is never shrunk. The first ten Plays fill under 1 MiB once.
- The editor at rest adds no power that the sensor sees: 34.6 W against 34.0 W before and 34.1 W
  after, within its watt; at another run the same day, 34.4 W against 34.5 W.
- *Hunna Wood* at 60 frames a second at 3840 × 2160 adds 37.6 W to the desktop's, within its
  budget of 50 W; the power counts Weston's composition of each image. Runs on the busy machine
  gave 37 to 39 W.
- The game's memory, at most 158 MiB, and its video memory, 1.2 GiB, are far within the high
  tier's 24 GB and 12 GB, and the handheld tier's 8 GB and 4 GB; a tier's own machine is not
  measured.

## M6c.Q2e, CI's runners

GitHub's hosted runners, on 2026-11-06, commit `5d9ee34`, its run green. The cooked zone came from
the cache. `heaptrack` entered the development shell: each Linux job fetched it in about 5 s more,
32 s against 27 s for `check (headless)`. That job's other steps, which the milestone did not
change, ran 24 to 49 % slower than on `649467c`: a slower runner.

| Job | Time |
|---|---|
| `windows` | 18 min 17 s |
| `check (headless)` | 16 min 40 s |
| `windows-release` | 14 min 9 s |
| `check (game)` | 9 min 2 s |
| `check (windowed)` | 4 min 45 s |

## M6d.0a, the renderer against the canvas, and a program on uwui

What [ADR-0180](adr/0180-one-canvas-and-the-frameworks-foundations.md) asks to be measured first,
on 2026-11-06, the tree of `aac4607` with the milestone's scripts: an AMD Ryzen 7 5800X, 16
threads, 32 GB, an RX 6900 XT on RADV, Linux 7.3, Rust 1.99.0. Memory in MiB, as elsewhere in this
file; a binary's size also in MB of 10⁶ bytes, the unit of uwui's budget.

### What the renderer costs an application that draws only interfaces

[`scripts/canvas-cost.sh`](../scripts/canvas-cost.sh) `--gpu`, 20 runs a part, each in a process
of its own, after the device and a target of 1280 × 800 are made. The median, and the range.

| | The device alone | The canvas alone | The renderer, its canvas in it |
|---|---|---|---|
| Built, and a first canvas drawn | 0.2 ms (0.1–0.2) | 7.5 ms (7.2–9.1) | 37.8 ms (36.6–42.7) |
| Resident memory added | 0.4 MiB (0.4–0.4) | 1.8 MiB (1.8–1.8) | 3.4 MiB (3.4–3.5) |
| GPU memory that wgpu allocates | 0 (0–0) | 9 KiB (9–9) | 117 KiB (117–117) |
| Video memory that the driver gives | 0 (0–0) | 2.6 MiB (2.6–2.6) | 2.7 MiB (2.7–2.7) |

The device itself, with the target, before either: opened in 42.7 ms (41.1–47.7), 51.5 MiB
resident, and 195.1 MiB of video memory, every run.

The times are those of a warm start. Each part's runs follow one that fills the system's caches,
the driver's cache of compiled shaders on disk among them: `slime-gfx` keeps no cache of pipelines
of its own, and a first start on a machine compiles every shader.

On lavapipe, which compiles the shaders on the CPU, without video memory: the device opened in
29.9 ms, with the target 59.0 MiB resident; the canvas built in 3.4 ms, with a first canvas drawn
in 12.1 ms, and 26.8 MiB; the renderer built in 133.7 ms, with a first canvas drawn in 142.1 ms,
and 66.4 MiB.

What it says:

- The renderer costs an application some 30 ms more than the canvas alone at its start, on the
  high tier's GPU, and 1.6 MiB more resident: its pipelines, layouts and the BRDF table, computed
  on the GPU. Its video memory is almost the canvas's.
- The device costs more than either: some 43 ms, 52 MiB resident, and 195 MiB of video memory.
  wgpu 30's default hint, `MemoryHints::Performance`, which `slime-gfx`'s `Gpu::new` keeps, makes
  the first allocations reserve a block of 128 MiB of the GPU's memory and one of 64 MiB of memory
  that the CPU sees (`wgpu-hal`'s `AllocationSizes`); a small application never fills them. The
  debt is in [`debt.md`](debt.md).
- On lavapipe, the canvas's and the renderer's memory is the CPU's: their shaders compiled by
  LLVM.

### What a program on uwui compiles

[`scripts/uwui-program.sh`](https://github.com/Slime-Corp/uwui/blob/33f09623b26a0ffe01495c9dc09fcc2d0e9ae4f5/scripts/uwui-program.sh): the `widgets` example, which draws the
editor's widgets with uwui through the renderer's canvas, built in a package of its own with the
workspace's lock and profiles, from an empty target directory, on 16 threads. With `slime-app`'s
features as the example has them, `development` and `accessibility`, and with none, as a program
shipped without the development channel.

| | `development`, `accessibility` | No feature |
|---|---|---|
| Crates compiled, the engine's among them | 271, 15 | 207, 14 |
| `slime-render`, `slime-world`, `slime-editor` | compiled, compiled, not | compiled, compiled, not |
| Debug build, from nothing / after a change of its code | 32.2 s / 1.2 s | 28.1 s / 1.0 s |
| Release build, from nothing / after a change of its code | 55.3 s / 2.5 s | 43.0 s / 2.2 s |
| Release binary / stripped | 32.0 MB / 24.7 MB | 25.3 MB / 19.7 MB |

What it says:

- A program on uwui compiles the renderer and the world today, which ADR-0180 wants it to leave
  out: `uwui-render` draws through a `Renderer`, and `slime-app` depends on `slime-world`.
- Its binary, stripped and without the development channel, is within uwui's budget of 20 MB by
  0.3 MB; with the channel, over it.

### CI's runners

GitHub's hosted runners, on 2026-11-06, commit `0a1ba51`, its run green.

| Job | Time |
|---|---|
| `windows` | 15 min 4 s |
| `windows-release` | 14 min 4 s |
| `check (headless)` | 10 min 55 s |
| `check (game)` | 9 min 1 s |
| `check (windowed)` | 6 min 51 s |
| `links` | 18 s |

## M6d.0b, a program on uwui's start and rest, measured from outside

What [ADR-0180](adr/0180-one-canvas-and-the-frameworks-foundations.md) asks that M6d.0a left: an
application's start to its first useful frame, and its rest under Wayland and under Xwayland. The
`widgets` example in a release build, the tree of `5390db2`, measured from outside by uwui's
[`scripts/measure.py`](https://github.com/Slime-Corp/uwui/blob/main/scripts/measure.py)
([ADR-0200](adr/0200-applications-measured-from-outside.md)), on 2026-11-06: an AMD Ryzen 7 5800X,
an RX 6900 XT on RADV, Linux 7.3; sway 1.12 without a screen, one output of 3840 × 2160 at 240 Hz,
scale 1.5, the window alone on it, drawn on the GPU. 10 starts after one not counted, the median
and the range. Memory in MB of 10⁶ bytes, as uwui's figures. The command, inside the development
shell, from the repository's root, with uwui's repository at `<uwui>`:

```sh
env -u VK_LOADER_DRIVERS_SELECT -u VK_LOADER_DRIVERS_DISABLE -u VK_DRIVER_FILES \
    python3 -I <uwui>/scripts/measure.py --xwayland --power \
    --steps <uwui>/scripts/hello-world.steps target/widgets -- target/release/examples/widgets
```

Its steps wait for a still frame that never comes, 60 s, before the memory and the rest.

| | `widgets` |
|---|---|
| Launch to the first frame shown | 109.1 ms (108.0–111.3) |
| Memory some 63 s after the launch: resident / proportional / video | 75.3 / 44.7 / 345.4 MB |
| 60 s without input, Wayland: frames, the processor, the compositor | 3,600, 3.0 % of a core, 1.9 % |
| The same, Xwayland | 3,600, 3.5 % of a core, 1.9 % |
| The same: wake-ups, Wayland / Xwayland | 7,414 / 37,023 |

What it says:

- The first frame comes within the editor's budget of 150 ms, and 9 ms over uwui's 100 ms for a
  typical application ([uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/quality-bar.md#budgets)).
- The example is never at rest: its two progress bars, "cooking textures" and "indexing", move
  without end, and it draws 60 frames a second, its schedule's rate. No still frame follows to
  compare its frames with: whether its first frame is its first useful one is not checked. Its
  rest is to be measured on an application that rests; the `window` example's is checked in CI
  ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
- Under Xwayland it wakes five times as often for the same frames.

## M6d.1b2, the bench on the control

The bench's figures, the control's, are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#the-control-on-m6d1bs-bench-2026-11-06).
Here, CI's times for the change kept on `main`, the benchmarks' allocator counting bytes.

### CI's runners

GitHub's hosted runners, on 2026-11-06, commit `db1821e`, its run green.

| Job | Time |
|---|---|
| `windows` | 19 min 21 s |
| `windows-release` | 14 min 20 s |
| `check (headless)` | 13 min 45 s |
| `check (windowed)` | 6 min 44 s |
| `check (game)` | 5 min 57 s |

`windows` came within 39 s of the limit of 20 minutes, 4 min 17 s longer than at M6d.0a's
`0a1ba51`; why is not established. Its lack of room is known debt
([`debt.md`](debt.md)).

## M6d.1b3a, three models on the bench

The bench's figures, the four models', are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#three-models-beside-the-control-on-m6d1bs-bench-2026-11-07).
The milestone kept only documents on `main`, which run CI's job of documents alone: no code
changed there, so the jobs of code did not run.

GitHub's hosted runners, each run green:

| Commit | Job | Time |
|---|---|---|
| `2db2af2`, ADR-0203, on 2026-11-06 | `docs` | 24 s |
| `30312b7`, the milestone marked done, on 2026-11-07 | `docs` | 23 s |
| uwui's `732286f`, its pilots replaced, on 2026-11-06 | uwui's `ci` | 28 s |
| uwui's `66e6d8c`, the figures, on 2026-11-07 | uwui's `ci` | 25 s |

## M6d.1c1, signals named across a reload

The prototype's figures are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#signals-named-across-a-reload-2026-11-07).
The prototype lives on the branch `m6d1c-bench`, which runs no CI; `main` kept only documents,
which run CI's job of documents alone.

GitHub's hosted runners, on 2026-11-07, each run green:

| Commit | Job | Time |
|---|---|---|
| `8ee62fe`, ADR-0210 and the milestone marked done | `docs` | 18 s |
| uwui's `47ad601`, the figures | uwui's `ci` | 21 s |

## M6d.1c2, the interface's executor and other threads

The prototype's figures are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#the-interfaces-executor-and-other-threads-2026-11-07).
The prototype lives on the branch `m6d1c-bench`, which runs no CI. `main` took ADR-0211 and the
milestone marked done, pushed with the new logo, whose README ran CI whole.

GitHub's hosted runners, on 2026-11-07, each run green:

| Commit | Job | Time |
|---|---|---|
| `fde479c`, the logo, over `a78ffce`, ADR-0211 | `check (headless)` | 13 min 32 s |
| | `check (windowed)` | 5 min 11 s |
| | `check (game)` | 8 min 1 s |
| | `windows` | 15 min 57 s |
| | `windows-release` | 13 min 19 s |
| | Docs' `links` | 17 s |
| uwui's `689b62a`, the figures | uwui's `check` | 19 s |

## M6d.1c3a, a function's body reloaded through subsecond

The prototype's figures are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#a-functions-body-reloaded-through-subsecond-2026-11-07).
The prototype lives on the branch `m6d1c-bench`, which runs no CI. `main` took ADR-0212 and the
milestone marked done, documents alone, which run the `docs` job.

GitHub's hosted runners, on 2026-11-07, each run green:

| Commit | Job | Time |
|---|---|---|
| `89aa5b5`, ADR-0212 and the milestone marked done | Docs' `links` | 22 s |
| uwui's `7e84e62`, the figures | uwui's `check` | 20 s |

## Compiling, Ryzen 7 5800X

Commit `c6ce9dd`, on 2026-11-07: the times of compiling, against the budgets of
[ADR-0215](adr/0215-the-engine-measured-against-the-market.md), whose figures
[the quality bar](quality-bar.md#budgets) holds. An AMD Ryzen 7 5800X, 16 logical CPUs, inside
`nix develop -c`, from an empty target directory, each row after the one above it, debug builds
unless the row says otherwise. Each change of code was made on a copy of the repository in `/tmp`:
rustc reuses its work when only a file's date changes, so a run with `touch` alone, 3.5 s, does not
stand for a real change. The benchmarks are not measured.

| Build | Time | Crates compiled |
|---|---|---|
| `cargo build --workspace`, from nothing | 53.9 s (56.8 s on a second run) | 268 |
| then `cargo build -p hunnawood` | 31.3 s | 79 |
| then `cargo build --example editor` | 36.9 s | 130 |
| a function's body changed in the game, `-p hunnawood` | 1.93 s | 1 |
| a function's body changed in `slime-world`, `--example editor` | 3.05 s | 7 |
| the same change, `-p hunnawood` | 2.61 s | 5 |
| a public function added to `slime-world`, `--example editor` | 2.90 s | 7 |
| a public function added to `slime-input`, `--example editor` | 3.16 s | 8 |
| `cargo build --release -p hunnawood` | 70 s | 204 |

What it says:

- A change of a game's code to the game running again, in a debug build: over its budget. The
  game builds again, then Play gives control in the time that [M6c.4d](#m6c4d-rx-6900-xt)
  measured, about 3.1 s in all ([`debt.md`](debt.md)).
- The game and the editor compile crates again after the workspace's build, as their features
  differ from the workspace's: each engine crate is compiled once per set of features, and a change
  in `slime-world` is compiled for the editor and for the game apart.
- The editor built again after a change of an engine crate: within its budget.
- The whole engine from nothing, in a debug build: within its budget.
- A game's build for shipping: not measured, as there is no profile for shipping; the game's release
  build above is not one.
- A game's code reloaded hot, its state kept: not measured, as it does not exist yet (Stage 8).
- Unreal, Unity and Godot's times are not measured yet: the lead over them waits for Stage 6e
  ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).

## M6d.1c3b, the rivals' reloads timed

The rivals' figures are uwui's: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#the-rivals-reloads-2026-11-07).
`main` took the milestone marked done, a document alone, which runs the `docs` job.

GitHub's hosted runners, on 2026-11-07, each run green:

| Commit | Job | Time |
|---|---|---|
| `8c75a4b`, the milestone marked done | Docs' `links` | 18 s |
| uwui's `ab4c7df`, its roadmap in line with ADR-0213 to ADR-0220 | uwui's `check` | 20 s |
| uwui's `290bdd9`, the step `save` and the figures, pushed with `cdfab94` | uwui's `check` | 21 s |

## C1, before, Ryzen 7 5800X

Measured with [`scripts/compile-times.sh`](../scripts/compile-times.sh) on a clone of the commit
before C1, its Play building the examples' `world` as it then did, with `-p slime-examples`. The
processors were idle and no other build ran; the load average before the run was what remained of
an earlier build. "Packages compiled" counts the packages that cargo printed as compiled, the
library and the program of one package counted once.

Commit `4b164dd`, on 2026-11-08: AMD Ryzen 7 5800X 8-Core Processor,
16 logical CPUs, rustc 1.99.0, no flags of rustc set;
runs: 7 of each change, 3 of the workspace and 1 for shipping from nothing;
load average 0.90 1.64 3.45 before, 10.86 6.80 5.29 after.

| Step | Median | Range | Packages compiled |
|---|---|---|---|
| the workspace from nothing, `--workspace` | 35.43 s | 34.63 to 36.23 s | 268 |
| then the game's editor, `-p hunnawood-editor` | 23.69 s | one run | 90 |
| then the game as Play builds it, `-p hunnawood --bin hunnawood` | 2.00 s | one run | 1 |
| then the examples' editor, `--example editor` | 24.08 s | one run | 129 |
| then its game as Play builds it, `-p slime-examples --example world` | 20.72 s | one run | 42 |
| a function's body changed in the game, `-p hunnawood --bin hunnawood` | 1.42 s | 1.25 to 1.52 s | 1 |
| a function's body changed in `slime-world`, `-p hunnawood-editor` | 2.34 s | 2.03 to 4.09 s | 8 |
| then the game as Play builds it | 1.01 s | 0.99 to 1.07 s | 1 |
| a function's body changed in `slime-world`, `--example editor` | 2.31 s | 2.15 to 2.38 s | 7 |
| then its game as Play builds it | 2.37 s | 2.24 to 3.15 s | 7 |
| a public function added to `slime-input`, `-p hunnawood-editor` | 2.43 s | 2.22 to 2.49 s | 9 |
| the game in release from nothing, no profile for shipping, `--release -p hunnawood --no-default-features` | 38.73 s | one run | 198 |

Play's time to control on *Hunna Wood*'s zone, as `cargo run -p slime-benches -- play.zone`
measures it ([M6c.4d](#m6c4d-rx-6900-xt)), in a window on the owner's desktop drawn by the RX 6900
XT, in a debug build: 1.11 s, median of 5, 1.24 s at the 90th percentile; of it, cargo finding
nothing to build 0.14 s.

What it says:

- *Hunna Wood*'s editor and the game that its Play builds share every engine crate: only the game's
  program is built again.
- The examples' editor and the `world` example that its Play builds share none: each engine change
  is compiled twice.
- A function's body changed in the game: 1.42 s to build, then 0.97 s for Play to give control
  without cargo's own look, about 2.4 s, over the budget of 2 s.
- The same steps, measured once each on 2026-11-07 ([Compiling](#compiling-ryzen-7-5800x)), took
  53.9 s, 1.93 s and 70 s where these took 35.4 s, 1.42 s and 38.7 s, on the same code. The cause
  of the gap is not known: those runs were single, and their machine's load was not recorded.
  ADR-0220's 3.1 s rested on them.

## C1, after, Ryzen 7 5800X

Measured with [`scripts/compile-times.sh`](../scripts/compile-times.sh), after
[ADR-0221](adr/0221-compiling-within-its-budgets.md)'s changes, in the development shell, which links
with mold; [before](#c1-before-ryzen-7-5800x). The load average before the run was what remained of
the run before it.

Commit `4b164dd`, with the working tree's changes, on 2026-11-08: AMD Ryzen 7 5800X 8-Core Processor,
16 logical CPUs, rustc 1.99.0, Linux's `-C link-arg=-fuse-ld=mold`;
runs: 7 of each change, 3 of the workspace and 3 for shipping from nothing;
load average 4.19 5.61 4.98 before, 5.03 7.25 6.90 after.

| Step | Median | Range | Packages compiled |
|---|---|---|---|
| the workspace from nothing, `--workspace` | 61.96 s | 60.95 to 62.70 s | 268 |
| then the game's editor, `-p hunnawood-editor` | 36.44 s | one run | 90 |
| then the game as Play builds it, `-p hunnawood --bin hunnawood` | 1.83 s | one run | 1 |
| then the examples' editor, `--example editor` | 49.68 s | one run | 129 |
| then its game as Play builds it, `--workspace --example world` | 2.30 s | one run | 1 |
| a function's body changed in the game, `-p hunnawood --bin hunnawood` | 1.05 s | 0.98 to 1.25 s | 1 |
| a function's body changed in `slime-world`, `-p hunnawood-editor` | 1.71 s | 1.63 to 1.94 s | 8 |
| then the game as Play builds it | 0.73 s | 0.71 to 0.96 s | 1 |
| a function's body changed in `slime-world`, `--example editor` | 1.82 s | 1.77 to 3.12 s | 7 |
| then its game as Play builds it | 0.86 s | 0.84 to 0.98 s | 1 |
| a public function added to `slime-input`, `-p hunnawood-editor` | 1.96 s | 1.87 to 2.36 s | 9 |
| the game for shipping from nothing, `--profile shipping -p hunnawood --no-default-features` | 86.70 s | 85.67 to 87.00 s | 198 |

Play's time to control on the zone, measured as before, after these changes: 0.89 s, median of 5,
0.90 s at the 90th percentile; of it, cargo finding nothing to build 0.12 s.

Against the budgets of [ADR-0215](adr/0215-the-engine-measured-against-the-market.md):

| Budget | Before | After |
|---|---|---|
| A change of a game's code to the game running again, 2 s: the build, then Play's time to control without cargo's own look | 1.42 s and 0.97 s, about 2.4 s, over | 1.05 s and 0.77 s, about 1.8 s, within; 2.0 s with the slowest build of 7 |
| The editor built again after a change of an engine crate, 10 s | 2.34 s | 1.71 s |
| The whole engine from nothing, 3 min | 35.4 s | 62.0 s |
| A game's build for shipping, 10 min | no profile for shipping | 86.7 s |
| Reloaded hot, its state kept, under 1 s | does not exist (Stage 8) | does not exist (Stage 8) |
| Four times less waiting than Unreal, Unity and Godot | not measured (Stage 6e) | not measured (Stage 6e) |

What it says:

- The game's change runs again within its budget, as an estimate: the sum of two medians, not one
  interval timed end to end. With rustc's own lld, outside the shell, the trials below give about
  2.2 s, over.
- The examples' editor and the `world` that its Play builds now share every engine crate: Play
  builds one package after an engine change, in 0.86 s rather than 2.37 s.
- The workspace from nothing takes about 1.75 times as long, the dependencies optimised.
- The game built for shipping ran: 120 frames of its zone, its run saved to a file of its own.
- `scripts/uwui-program.sh`, run after these changes, its dependencies optimised and the engine's
  crates not: 271 crates, 15 of the engine's; 65.3 s from nothing in debug, 0.8 s after a change of
  its own code; 56.1 s from nothing in release; its release binary 31.9 MB, 24.1 MB stripped.

### The trials

The workspace from nothing, one run each, and Play's time to control on the zone, median of 5,
dependencies optimised at each level in debug builds, rustc's own lld:

| `opt-level` of the dependencies | The workspace from nothing | Play's time to control | 90th percentile |
|---|---|---|---|
| none | 33.1 s | 1.11 s | 1.24 s |
| 1 | 63.7 s | 0.90 s | 1.06 s |
| 2 | 75.2 s | 0.94 s | 0.96 s |
| 3 | 80.0 s | 0.95 s | 1.03 s |

The linkers, each on the whole of `scripts/compile-times.sh`, 7 runs of each change and 1 of the
workspace from nothing, dependencies at level 1, one run after the other; medians, with their range.
That version of the script let the examples' steps leak into the steps after them: only the steps
that they did not reach are given.

| Step | rustc's lld | mold 2.42.1 | wild 0.10.0 |
|---|---|---|---|
| a function's body changed in the game | 1.44 s, 1.21 to 1.97 s | 0.97 s, 0.94 to 1.46 s | 0.99 s, 0.94 to 1.09 s |
| a function's body changed in `slime-world`, the game's editor | 1.86 s | 1.63 s | 1.74 s |
| then the game as Play builds it | 0.90 s | 0.69 s | 0.72 s |
| the workspace from nothing | 58.8 s | 61.0 s | 62.3 s |
| the game in release from nothing | 38.3 s | 38.7 s | 38.6 s |

### CI's runners

GitHub's hosted runners, on 2026-11-08. On `fb2be2a`, `check (windowed)` failed: its `timeout`
of 120 s bounded the examples' build with their run, and the build, its dependencies optimised,
outlasted it; `8c3b9dc` builds them first. The other jobs of `fb2be2a` were green; every job of
`8c3b9dc` is.

| Job | `fb2be2a`, the changes | `8c3b9dc`, the checks' builds first |
|---|---|---|
| `check (headless)` | 15 min 55 s | 23 min 2 s |
| `check (windowed)` | failed after 3 min 29 s | 9 min 9 s |
| `check (game)` | 9 min 30 s | 9 min 50 s |
| `windows` | 19 min 52 s | 18 min 52 s |
| `windows-release` | 11 min 43 s | 16 min 0 s |
| Docs' `links` | 18 s | 17 s |

`check (headless)` ran the same code on both: on `8c3b9dc`, each of its steps took 1.4 to 1.6 times
as long, the runner slower, which took it over its limit of 20 minutes.

## M6d.1d1, themes and styles written in code

A style sheet's change seen is uwui's figure: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#a-style-sheets-change-seen-2026-11-09).
The prototype lives on the branch `m6d1c-bench`, which runs no CI. `main` took ADR-0222 to
ADR-0224, documents alone, and `rmcp` raised to 3.9.0, past RUSTSEC-2026-0457 and
RUSTSEC-2026-0462, which ran every job.

GitHub's hosted runners, on 2026-11-09, each run green, on `8ff4e59`:

| Job | Time |
|---|---|
| `check (headless)` | 23 min 23 s |
| `check (windowed)` | 11 min 19 s |
| `check (game)` | 9 min 20 s |
| `windows` | 23 min 0 s |
| `windows-release` | 16 min 1 s |
| Docs' `links` | 20 s |
| uwui's `check`, on its `e7cec78` | 18 s |

`check (headless)` and `windows` went past their limit of 20 minutes, the cooked zone taken from its
cache: the runners' speed alone, which [`debt.md`](debt.md) follows under "CI's jobs and their
limit of 20 minutes".

## M6d.1d2a, layouts, their notation and their reload

A layout's change seen, and the notations counted, are uwui's figures: its
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#a-layouts-change-seen-2026-11-09).
The prototype lives on the branch `m6d1c-bench`, which runs no CI. `main` took ADR-0225 and the
documents it changes alone, which run the Docs workflow and not CI's jobs; the engine's code is as
M6d.1d1 left it.

GitHub's hosted runners, on 2026-11-09, each run green:

| Job | Time |
|---|---|
| Docs' `links`, on `20444e7` | 19 s |
| uwui's `check`, on its `7e409e6` | 20 s |

## M6d.1d2b1, an application's start and its look

A milestone of decisions alone
([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)): nothing was
measured. `main` took ADR-0226 and the documents it changes alone, which run the Docs workflow and
not CI's jobs; the engine's code is as M6d.1d1 left it.

GitHub's hosted runners, on 2026-11-09, each run green:

| Job | Time |
|---|---|
| Docs' `links`, on `99191d2` | 17 s |
| uwui's `check`, on its `eb5e41e` | 16 s |

## M6d.1d2b2, the time that motion reads

A milestone of decisions alone ([ADR-0227](adr/0227-the-time-that-motion-reads.md)): nothing was
measured. `main` took ADR-0227 and the documents it changes, with a comment of `slime-app`'s
rustdoc, which ran every job; the engine's code is as M6d.1d1 left it.

GitHub's hosted runners, on 2026-11-10, each run green, on `3a8e42e`:

| Job | Time |
|---|---|
| `check (headless)` | 22 min 56 s |
| `check (windowed)` | 11 min 16 s |
| `check (game)` | 11 min 55 s |
| `windows` | 23 min 25 s |
| `windows-release` | 15 min 52 s |
| Docs' `links` | 21 s |
| uwui's `check`, on its `058e39e` | 22 s |

`check (headless)` and `windows` went past their limit of 20 minutes again, as at M6d.1d1: the
runners' speed alone, which [`debt.md`](debt.md) follows under "CI's jobs and their limit of 20
minutes", waiting for the owner's decision.

## CI split again, 2026-11-10

The jobs of [ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md), tried on the
branch `ci-split` before `main`, on GitHub's hosted runners, each run green, on `8ed166e`:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 34 s |
| `check (headless)` | 13 min 54 s |
| `check (windowed)` | 9 min 21 s |
| `check (game)` | 11 min 12 s |
| `windows (tests)` | 9 min 16 s |
| `windows (render)` | 6 min 52 s |
| `windows (game)` | 7 min 49 s |
| `windows-release` | 11 min 34 s |

The runners were faster than on `3a8e42e` the same night: `windows-release` took 11 min 34 s
against 15 min 52 s, the same code. `check (headless)` scaled by the slowest speed seen would take
about 19 minutes.

The same jobs on `main`, on `b7fbdd7`, each run green, the runners slower than on the branch:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 57 s |
| `check (headless)` | 16 min 20 s |
| `check (windowed)` | 12 min 7 s |
| `check (game)` | 9 min 12 s |
| `windows (tests)` | 11 min 51 s |
| `windows (render)` | 5 min 46 s |
| `windows (game)` | 6 min 23 s |
| `windows-release` | 15 min 33 s |

## M6d.2a, the typed cascade

The cascade of styles as typed declarations
([ADR-0229](adr/0229-styles-typed-as-declarations.md)), on 2026-11-10, on the CPU alone, an AMD
Ryzen 7 5800X, 16 logical CPUs, Linux, release builds. *Before* is the reflected cascade, `9c2ea38`,
given `7d822db`'s `crates/uwui/look/editor.style`, trimmed of its rules' unread fields, and
`b3f4761`'s `benches/src/ui.rs`, so that both sides read the same documents and time the same
frames; *after* is the typed cascade, `b3f4761`. The two
binaries ran in turn, twice each, no build running during any run, the load average between 1.5
and 1.9.

| Benchmark | Measure, median of 15 | Before | After |
|---|---|---|---|
| `ui.tree.look` | a frame after the look's colours changed, every element styled again | 65.27, 64.82 ms | 47.19, 47.24 ms |
| `ui.tree.look` | the frames of the transition that it starts, together | 617.91, 610.11 ms | 606.67, 615.00 ms |
| `ui.tree.editor` | a frame after the theme changed, every element styled again | 19.14, 19.36 ms | 18.55, 18.36 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn | 158.22, 163.53 ms | 160.11, 156.07 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed | 3.51, 3.43 ms | 3.37, 3.62 ms |
| `ui.tree.editor` | a frame with nothing changed | 478.9, 484.2 µs | 480.0, 493.4 µs |
| `editor.hierarchy.100k` | a frame scrolled by a row | 273.2, 269.9 µs | 271.2, 274.3 µs |
| `editor.hierarchy.100k` | a frame that runs a search, once the typing paused | 5.37, 5.39 ms | 5.59, 5.55 ms |

`ui.tree.look`'s counters, in a debug build, as CI counts them:

| Counter | Before | After |
|---|---|---|
| allocations of reading the look's documents | 112 705 | 120 211 |
| allocations of the frame of the change | 422 651 | 393 682 |
| bytes allocated by the frame of the change | 38 057 261 | 37 007 450 |
| frames of 240 Hz of the transition | 29 | 29 |

What it says:

- Under the editor's look, the frame that styles every element again takes 27 % less time; under
  `ui.tree.editor`'s sheet of four rules, 4 %. `editor.hierarchy.100k`'s frame that runs a search
  took 3.5 % longer in both runs, outside both spreads; the cascade does not run in it, its rows
  styled before it, and the cause was not looked for. The other frames do not change beyond the
  runs' spread.
- The frame of the change allocates 7 % less, of which one allocation an element for the list of
  the rules that select it, kept from one element to the next. With less motion asked
  (`Ui::set_reduced_motion`), in a run of the typed cascade before that list was kept, the same
  frame made 243 662 allocations of 25.7 MB, against 406 156 with its transitions: these take some
  13 allocations an element, the cascade, the meaning and the drawing the rest
  ([`debt.md`](debt.md)).
- The figure of ADR-0229's context and of `43b1cb0`'s message, 537 523 allocations of 53.7 MB,
  counted the reading of the look's documents with the frame; the frame alone made 422 651.
- Reading the look's documents allocates 7 % more: each rule's part is laid over the default
  style and turned into declarations, until M6d.3 reads them with `serde`.
- The other benchmarks' counters are unchanged.

The times of compiling, measured with [`scripts/compile-times.sh`](../scripts/compile-times.sh) on
`7d822db` with the working tree's documents, on 2026-11-10, on the same machine, in the
development shell, which links with mold; runs: 7 of each change, 3 of the workspace and 1 for
shipping from nothing; load average 0.68 1.66 2.55 before, 5.54 8.43 6.35 after. Beside them,
[C1's after](#c1-after-ryzen-7-5800x), on 2026-11-08:

| Step | Median | Range | Packages compiled | C1, after |
|---|---|---|---|---|
| the workspace from nothing, `--workspace` | 63.96 s | 62.19 to 69.35 s | 276 | 61.96 s, 268 |
| then the game's editor, `-p hunnawood-editor` | 40.42 s | one run | 91 | 36.44 s, 90 |
| then the game as Play builds it, `-p hunnawood --bin hunnawood` | 2.17 s | one run | 1 | 1.83 s |
| then the examples' editor, `--example editor` | 53.55 s | one run | 130 | 49.68 s, 129 |
| then its game as Play builds it, `--workspace --example world` | 3.28 s | one run | 1 | 2.30 s |
| a function's body changed in the game, `-p hunnawood --bin hunnawood` | 1.24 s | 0.99 to 1.60 s | 1 | 1.05 s |
| a function's body changed in `slime-world`, `-p hunnawood-editor` | 1.73 s | 1.64 to 2.11 s | 8 | 1.71 s |
| then the game as Play builds it | 0.77 s | 0.76 to 1.32 s | 1 | 0.73 s |
| a function's body changed in `slime-world`, `--example editor` | 1.88 s | 1.83 to 3.49 s | 7 | 1.82 s |
| then its game as Play builds it | 0.90 s | 0.86 to 0.94 s | 1 | 0.86 s |
| a public function added to `slime-input`, `-p hunnawood-editor` | 2.20 s | 1.88 to 4.04 s | 9 | 1.96 s |
| the game for shipping from nothing, `--profile shipping -p hunnawood --no-default-features` | 81.38 s | one run | 199 | 86.70 s, 198 |

`uwui-macros` is one more package wherever `uwui` is built, the game for shipping among them, which
links it through `slime-app`. The budgets of [ADR-0215](adr/0215-the-engine-measured-against-the-market.md)
that these steps measure stay met: the editor built again after a change of an engine crate in
1.73 s, against 10 s; the whole engine from nothing in 64 s, against 3 min; a game's build for
shipping in 81 s, against 10 min; a change of a game's code, 1.24 s to build. The changes' medians
moved within their ranges; the builds from nothing took 2 to 4 s more, the workspace holding eight
packages more than at C1, `uwui-macros` one of them.

GitHub's hosted runners, on 2026-11-10, each run green, on `dc51187`:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 21 s |
| `check (headless)` | 17 min 8 s |
| `check (windowed)` | 11 min 17 s |
| `check (game)` | 11 min 29 s |
| `windows (tests)` | 14 min 6 s |
| `windows (render)` | 5 min 53 s |
| `windows (game)` | 7 min 37 s |
| `windows-release` | 11 min 37 s |
| Docs' `links` | 17 s |
| uwui's `check`, on its `93a8c02` | 17 s |

`check (headless)` took 17 min 8 s, against 13 min 54 s and 16 min 20 s at ADR-0228's split: within
its limit of 20 minutes, with the least margin of the jobs. This milestone adds to it the counters of
`ui.tree.look`, about 15 s in a debug build on the owner's machine, and its tests. `windows (tests)`
ran both fixtures of styles on Windows.

## M6d.2b1, the roles and each kind's defaults

The core's roles and each kind's defaults taken from them
([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)), on 2026-11-10, on the owner's
machine, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds. *Before* is `48b2f02`, the
typed cascade of M6d.2a; *after* is the milestone's working tree. The two binaries ran in turn,
twice each, no build running; the load average fell from 6.6 to 3.6 over the runs, another
program, a session's own, taking more than a core throughout. Every frame below took about a fifth
longer than at [M6d.2a](#m6d2a-the-typed-cascade) on both sides: the comparison holds between the
two sides, not with M6d.2a's figures.

| Benchmark | Measure, median of 15 | Before | After |
|---|---|---|---|
| `ui.tree.look` | a frame after the look's colours changed, every element styled again | 57.35, 55.67 ms | 56.21, 56.44 ms |
| `ui.tree.look` | the frames of the transition that it starts, together | 809.15, 805.17 ms | 793.36, 792.41 ms |
| `ui.tree.editor` | a frame after the theme changed, every element styled again | 24.04, 25.35 ms | 24.83, 26.02 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn | 199.53, 189.17 ms | 188.58, 189.27 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed | 4.96, 4.33 ms | 4.84, 4.54 ms |
| `ui.tree.editor` | a frame with nothing changed | 573.5, 557.9 µs | 548.2, 554.0 µs |
| `editor.hierarchy.100k` | a frame scrolled by a row | 314.3, 309.2 µs | 318.9, 311.2 µs |
| `editor.hierarchy.100k` | a frame that runs a search, once the typing paused | 6.48, 6.23 ms | 6.58, 6.34 ms |

`ui.tree.look`'s counters, in a debug build, as CI counts them:

| Counter | Before | After |
|---|---|---|
| allocations of reading the look's documents | 120 211 | 125 017 |
| allocations of the frame of the change | 393 682 | 393 682 |
| bytes allocated by the frame of the change | 37 007 450 | 37 007 738 |
| frames of 240 Hz of the transition | 29 | 29 |

What it says:

- No frame changes beyond the runs' spread: each kind's base is made when the themes are taken,
  and an element is styled from it as it was from the one default style.
- Reading the look's documents allocates 4 % more: the five roles that the base theme names after
  the colours' themes are each read by parsing their theme again, as every value is until M6d.3.
- The frame of the change allocates 288 bytes more, its allocations unchanged: each style kept
  for the elements that share it holds the place of its base, 8 bytes more each.
- The other benchmarks' counters are unchanged.
- The fixtures of the styles changed for 1 195 of their 1 315 elements, on colours that the
  element's kind does not draw alone, compared leaf by leaf with each kind's table; the images are
  unchanged.

GitHub's hosted runners, on 2026-11-10, each run green, on `ded2bc7`:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 57 s |
| `check (headless)` | 13 min 53 s |
| `check (windowed)` | 8 min 1 s |
| `check (game)` | 9 min 3 s |
| `windows (tests)` | 12 min 34 s |
| `windows (render)` | 7 min 19 s |
| `windows (game)` | 7 min 18 s |
| `windows-release` | 12 min 45 s |
| Docs' `links` | 16 s |
| uwui's `check`, on its `7c5ce7a` | 17 s |

Every job stays within its limit of 20 minutes. `check (headless)` took 13 min 53 s, 3 min less than
at M6d.2a: the runners' speed varies by minutes from run to run, and this milestone adds to it only
the roles' tests, a second or so. `windows (tests)` ran both fixtures of styles on Windows.

The times of compiling were not measured: the milestone adds no crate and no dependency, and the
machine was busy throughout, a game and other sessions' builds running.

## M6d.2b2a, an element's own style written in code

An element's own style written in code, with its states, in the mask order
([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)), on 2026-11-10, on the owner's
machine, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds. *Before* is `8408b1e`, the
code of M6d.2b1, with this milestone's new counter added to its benchmark; *after* is `a3695b4`. The
two binaries ran in turn, twice each, no build running; the load average rose from 2.3 to 4.9 over
the runs, a program of the owner's taking more than half a core throughout, and a session's build
started right after them. The runs of one binary differ by up to a quarter: no frame below differs
between the sides beyond that spread.

| Benchmark | Measure, median of 15 | Before | After |
|---|---|---|---|
| `ui.tree.look` | a frame after the look's colours changed, every element styled again | 56.72, 53.49 ms | 56.67, 52.89 ms |
| `ui.tree.look` | the frames of the transition that it starts, together | 909.23, 733.18 ms | 743.92, 849.35 ms |
| `ui.tree.editor` | a frame after the theme changed, every element styled again | 28.05, 28.56 ms | 27.79, 23.15 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn | 191.32, 193.53 ms | 181.53, 169.36 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed | 4.78, 5.10 ms | 7.56, 4.68 ms |
| `ui.tree.editor` | a frame with nothing changed | 526.1, 528.3 µs | 643.8, 545.9 µs |

The counters, in a debug build, as CI counts them:

| Benchmark | Counter | Before | After |
|---|---|---|---|
| `ui.tree.editor` | allocations of a frame after one value of the inspector changed | 28 714 | 32 163 |
| `ui.tree.editor` | bytes allocated by a frame after one value of the inspector changed | 6 384 534 | 7 157 318 |
| `ui.tree.look` | allocations of reading the look's documents | 125 017 | 127 736 |
| `ui.tree.look` | allocations of the frame of the change | 393 682 | 393 706 |
| `ui.tree.look` | bytes allocated by the frame of the change | 37 007 738 | 36 988 023 |
| `ui.tree.look` | frames of 240 Hz of the transition | 29 | 29 |

What it says:

- A frame that builds again allocates 12 % more, in allocations and in bytes: each element whose
  code writes a style holds its declarations in a list of its own, where it held a whole `Style`
  in place. The builder's list is taken whole by the element, not copied: copying it cost another
  10 %.
- Reading the look's documents allocates 188 more for the arrays, each now one declaration for
  each element, and 2 531 more for the four rules that show the keyboard's focus.
- The frame after a change of colours allocates 24 more and 20 kB less: each style kept for the
  elements that share it holds their own style's declarations, not a whole `Style`.
- The other benchmarks' counters are unchanged; the fixtures of the styles and the images too.
- The times of compiling were not measured: the machine was busy with other sessions' builds
  before and after the runs.

GitHub's hosted runners, on 2026-11-10, each run green, on `b749c3e`:

| Job | Time |
|---|---|
| `check (lint)` | 6 min 39 s |
| `check (headless)` | 12 min 28 s |
| `check (windowed)` | 11 min 17 s |
| `check (game)` | 9 min 31 s |
| `windows (tests)` | 10 min 1 s |
| `windows (render)` | 6 min 46 s |
| `windows (game)` | 7 min 37 s |
| `windows-release` | 15 min 13 s |
| Docs' `links` | 20 s |
| uwui's `check`, on its `d92475c` | 21 s |

Every job stays within its limit of 20 minutes. `windows (tests)` ran both fixtures of styles on
Windows, and the tests of the own style, the place of a call among them.

## M6d.3a, uwui's reader of KDL

uwui's reader of KDL 2.0, `uwui-kdl`
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)), on 2026-11-11, on
the CPU alone, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds. `ui.kdl.read` reads two
documents of rules and themes' values in ADR-0241's notation, run twice:

| Measure, median of 30 | Run 1 | Run 2 |
|---|---|---|
| a document of the editor's look's size, 29 206 bytes, read | 279.7 µs | 262.4 µs |
| a document of 4 194 497 bytes, read | 46.33 ms | 47.24 ms |

Its counters, the same in a debug build, as CI counts them:

| Counter | Value |
|---|---|
| allocations of reading the look document | 28 |
| bytes taken reading the look document | 401 136 |
| bytes that the look document holds | 188 416 |
| allocations of reading the large document | 49 |
| bytes taken reading the large document | 51 379 952 |
| bytes that the large document holds | 24 117 248 |
| allocations of reading the most nodes document, 2^20 nodes `a;` | 20 |
| bytes taken reading the most nodes document | 150 994 752 |
| bytes that the most nodes document holds | 50 331 648 |

What it says:

- The reader reads some 90 to 110 MB a second, its time growing with the text: 143 times the text
  takes 170 times as long.
- A document of rules and values holds some six bytes for each byte of its text once read, in a
  few dozen allocations whose number grows with the logarithm of the text's size; as its arrays
  grow, reading allocates about twice what the document holds in all, the old arrays given back.
  The most nodes that the default limits allow, 2^20 in 2 MiB, hold 50 MB, 48 bytes a node, and
  reading them allocates 151 MB in all: the bound of memory that the limits set, which the
  reader's rustdoc states. Its time was not taken.
- Reading the look's documents through reflection today takes 127 736 allocations, but holds
  more: the typed declarations, which M6d.3b reads from this tree.

The frames of `ui.tree.look` and `ui.tree.editor` had not been timed since M6d.2b2b1. *Before* is
`13ba018`, the code of M6d.2b2a; *after* is `185ed10`, whose uwui is M6d.2b2b3's. The two binaries
ran in turn, twice each, on lavapipe's settings; another session's `cargo` ran during some runs,
the load average between 2.2 and 2.6:

| Benchmark | Measure, median of 15 | Before | After |
|---|---|---|---|
| `ui.tree.look` | a frame after the look's colours changed, every element styled again | 53.34, 52.49 ms | 46.42, 44.33 ms |
| `ui.tree.look` | the frames of the transition that it starts, together | 800.35, 765.11 ms | 571.76, 499.99 ms |
| `ui.tree.look` | a frame after the size of text changed, every text laid out again | not measured | 155.73, 154.05 ms |
| `ui.tree.editor` | a frame after the theme changed, every element styled again | 22.20, 22.54 ms | 20.10, 16.97 ms |
| `ui.tree.editor` | the first frame: built, its texts and its tree laid out, drawn | 160.32, 164.77 ms | 149.95, 145.90 ms |
| `ui.tree.editor` | a frame after one value of the inspector changed | 3.94, 4.18 ms | 3.89, 3.36 ms |
| `ui.tree.editor` | a frame with nothing changed | 517.6, 549.1 µs | 522.3, 498.7 µs |

- The frames of a transition after a change of colours take 30 % less time, which the styles
  shared by elements that move alike give (M6d.2b2b1); the frame of the change 14 % less.
- The other frames change within the runs' spread, which the load widens.
- The times of compiling `uwui` and `uwui-kdl` were not measured: the machine was not at rest.

GitHub's hosted runners, on 2026-11-11, each run green, on `0e675a0`:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 18 s |
| `check (headless)` | 16 min 48 s |
| `check (windowed)` | 9 min 11 s |
| `check (game)` | 9 min 46 s |
| `windows (tests)` | 14 min 13 s |
| `windows (render)` | 7 min 41 s |
| `windows (game)` | 5 min 55 s |
| `windows-release` | 14 min 37 s |
| Docs' `links` | 19 s |

Every job stays within its limit of 20 minutes. `check (headless)` took as long as on `2ef0262`,
its margin 3 min 12 s; `windows-release` 1 min 51 s less, its margin 5 min 23 s. The new crate
and its 338 tests of KDL add some seconds to the jobs that test the workspace.

## M6d.3c2, docks' layouts in KDL

The editor's default layout read in KDL by `uwui::dock`'s own reader, in place of the engine's
reflection reading TOML ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)),
on 2026-11-12. `ui.tree.look` reads it strictly beside the look's documents and the tables of
shortcuts, as the editor does at its start.

Reading the editor's default layout allocates 50 times in a debug build, as CI counts it; every
other counter is unchanged. Before, the editor read its default in TOML through reflection: a test
not kept in the repository, which read that file through `slime_serialize::read_as` and fitted its
panels under an allocator that counts, counted 1 872 allocations in a release build, 1 873 in a
debug one; the same test counted 76 for reading the KDL and fitting it.

Their times were not measured: other sessions' builds and the desktop's indexing kept the load
average between 2 and 9 throughout ([`debt.md`](debt.md)). Nor was the cooker's time of compiling
again, which M6d.3c1 left; the milestone did not change the cooker.

Every finite `f32`, 4 278 190 080 values, was written by Rust's `Display` and read back by
`str::parse::<f32>` to the same bits, each text a decimal of KDL; read through an `f64`, two values,
±7.038531e-26, rounded twice to the next `f32`. A sweep of 156 s on 12 threads, run once; the tests
of `uwui-kdl` check a sample and these two values (`write_f32`, `Number::to_f32`).

GitHub's hosted runners, on 2026-11-12, each run green, on `0ccb4fa`; `Compositors` did not run, its
paths untouched:

| Job | Time |
|---|---|
| `check (lint)` | 6 min 39 s |
| `check (headless)` | 11 min 55 s |
| `check (windowed)` | 11 min 3 s |
| `check (game)` | 15 min 12 s |
| `windows (tests)` | 15 min 45 s |
| `windows (render)` | 7 min 6 s |
| `windows (game)` | 8 min 40 s |
| `windows-release` | 16 min 12 s |
| Docs' `links` | 17 s |

Every job stays within its limit of 20 minutes; the closest, `windows-release`, has 3 min 48 s to
spare.

## M6d.4b1a, the canvas moved into uwui-render

The canvas moved out of `slime-render` into `uwui-render`, still on `slime-gfx`'s handles, and
drawn through `slime-app`'s `InterfaceRenderer`
([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).

### `render.canvas` and `ui.draw.menu` before and after

At 3840 × 2160 on the RX 6900 XT (RADV, Mesa 26.2.6), the GPU's clock fixed at `high`, offscreen,
release builds, three runs each, on 2026-11-12: before on `fbbfdf8`, after on `58199e1`, the
change rebased since without a change of code. Each figure is a median of 30 frames; the range
is that of the three runs. The GPU time is the canvas's pass, as `render.canvas` has always
measured it
([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md) keeps it for
M6d.4b1).

| Screen | GPU before | GPU after | CPU before | CPU after |
|---|---|---|---|---|
| `render.canvas`, the editor's screen | 291.8–292.1 µs | 291.2–291.3 µs | 624.7–730.4 µs | 555.3–568.1 µs |
| `render.canvas`, the game's menu | 233.9–234.1 µs | 233.6 µs | 198.9–216.4 µs | 189.6–195.6 µs |
| `ui.draw.menu` | 207.7–208.0 µs | 207.6–207.9 µs | 365.2–396.5 µs | 339.3–372.5 µs |
| `ui.draw.menu`, the first draw | — | — | 2.13–2.83 ms | 2.00–2.09 ms |

What they say:

- The GPU's work did not change: the same items, draws and bytes, the same pass.
- The CPU did not grow: the bridge's conversion of the images and the check of their indices are
  lost in the runs' spread, and the machine was quieter for the runs after.
- Every screen keeps the interface's 0.5 ms. The CPU's rows are named after the call that they
  time: `InterfaceRenderer::draw_canvas` and `InterfaceRenderer::draw`, where they named
  `Renderer::draw_canvas` and `UiRenderer::draw`.
- The counters of CI are unchanged: items and draws are the same, and `counters.txt` did not
  change. M6d.4b1a touched no phase of uwui's that it counts, so it adds no counter.

### What a program on uwui compiles now

[`scripts/uwui-program.sh`](https://github.com/Slime-Corp/uwui/blob/33f09623b26a0ffe01495c9dc09fcc2d0e9ae4f5/scripts/uwui-program.sh), as in
[M6d.0a](#what-a-program-on-uwui-compiles): the `widgets` example in a package of its own, its
dependencies listed anew, since it no longer names `slime-render` nor `uwui-render`. Times on a
machine that other sessions loaded during the runs, from 1.5 to 16: only the counts and the sizes
compare.

| | `development`, `accessibility` | No feature |
|---|---|---|
| Crates compiled, the engine's among them | 271, 15 | 207, 14 |
| `slime-render`, `slime-world`, `slime-editor` | not, compiled, not | not, compiled, not |
| Debug build, from nothing / after a change of its code | 68.0 s / 0.9 s | 49.0 s / 0.8 s |
| Release build, from nothing / after a change of its code | 56.0 s / 2.2 s | 41.6 s / 2.1 s |
| Release binary / stripped | 31.4 MB / 23.8 MB | 24.6 MB / 18.8 MB |

A program on uwui no longer compiles the renderer, which ADR-0180 asked for; it still compiles
the world, through `slime-app`, which M6d.5 and M6d.7 follow. Stripped and without the development
channel, its binary is 1.2 MB within uwui's budget of 20 MB.

### The canvas's cost, against the renderer's

`scripts/canvas-cost.sh --runs 1` ran on lavapipe, from its new home, `benches/tests/canvas_cost.rs`:
the canvas built in 4.0 ms and drawn first in 13.2 ms, the renderer beside it in 135.2 ms and
146.0 ms. One run on the CPU's driver checks the probe; its figures on the GPU wait for the next
series that needs them. The dev overlay now builds its canvas at the first frame that shows a
panel, where the view's renderer built it before: those 4 ms on lavapipe move there.

### CI

GitHub's hosted runners, on 2026-11-12, each run green, on `68af09b`; `Compositors` ran, since
`slime-app` changed:

| Job | Time |
|---|---|
| `check (lint)` | 6 min 45 s |
| `check (headless)` | 11 min 57 s |
| `check (windowed)` | 7 min 58 s |
| `check (game)` | 12 min 26 s |
| `windows (tests)` | 14 min 50 s |
| `windows (render)` | 7 min 4 s |
| `windows (game)` | 7 min 52 s |
| `windows-release` | 9 min 53 s |
| `compositors`, the longest, KWin | 14 min 6 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes; the closest, `windows (tests)`, has 5 min 10 s to
spare.

## M6d.4b1b, the canvas on wgpu

`uwui-render` draws with a wgpu device, its queue and its host's encoder, lent through
`slime-gfx`'s guarded door by `slime-app`'s bridge
([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).

### `render.canvas` and `ui.draw.menu` before and after

At 3840 × 2160 on the RX 6900 XT (RADV, Mesa 26.2.6), the GPU's clock fixed at `high`, offscreen,
release builds, on 2026-11-12: three runs of each, before on `bb0adb5`, M6d.4b1a's code, and after
on `37b17fb`, in turn, run after run, in the same minute, the load average under 1.5 at their
start. Each figure is a median of 30 frames; the range is that of the three runs. The GPU time is
the canvas's pass, as M6d.4b1a measured it
([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md) keeps it for
M6d.4b1).

| Screen | GPU before | GPU after | CPU before | CPU after |
|---|---|---|---|---|
| `render.canvas`, the editor's screen | 291.9 µs | 291.7–291.8 µs | 648.6–969.9 µs | 364.1–407.7 µs |
| `render.canvas`, the game's menu | 233.8–234.0 µs | 234.1 µs | 219.1–254.3 µs | 145.5–168.8 µs |
| `ui.draw.menu` | 207.7–207.8 µs | 207.7–208.0 µs | 364.6–375.1 µs | 330.2–396.7 µs |
| `ui.draw.menu`, the first draw | — | — | 2.41–2.55 ms | 2.10–2.19 ms |

What they say:

- The GPU's work did not change: the same items, draws and pass. The canvas's images are the same,
  byte for byte, in the `interface` example's five images, dark and light, mirrored, at twice the
  scale and with its dialog, drawn on lavapipe before and after.
- The CPU of drawing a canvas fell by some 40 %. Its first form on wgpu cost more than M6d.4b1a,
  the editor's screen 697–791 µs against 545–704 µs in five runs in turn: timed inside the draw,
  the door, its scopes and its probe took about 65 µs, and writing the 19 377 items' bytes
  381 µs before and 513 µs after, from the same source. The writer appended each item's 36 values
  one by one to a growing vector, as fast as the compiler inlined that growth, which the crates'
  new shape changed. Each item is now laid out in place, then appended at once.
- `ui.draw.menu` keeps its CPU within the runs' spread: its 2 645 items weigh less beside its
  text's work. Every screen keeps the interface's 0.5 ms.
- The counters of CI are unchanged: items and draws are the same, and `counters.txt` did not
  change. M6d.4b1b touched no phase of uwui's that it counts, so it adds no counter.

### CI

GitHub's hosted runners, on 2026-11-12, each run green, on `37b17fb`; `Compositors` ran, since
`slime-app` changed:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 59 s |
| `check (headless)` | 13 min 54 s |
| `check (windowed)` | 11 min 11 s |
| `check (game)` | 7 min 49 s |
| `windows (tests)` | 13 min 46 s |
| `windows (render)` | 6 min 26 s |
| `windows (game)` | 6 min 9 s |
| `windows-release` | 15 min 45 s |
| `compositors`, the longest, sway | 15 min 31 s |
| Docs' `links` | 18 s |

Every job stays within its limit of 20 minutes; the closest, `windows-release`, has 4 min 15 s to
spare. `check (lint)` and `check (headless)` took 3 and 2 minutes more than at M6d.4b1a, all their
jobs starting together: the door's check adds a `cargo tree` and a `git grep`, seconds.

## M6d.4b2, the canvas's layout chosen

The canvas reads its items by their index, each field when its kind needs it, from a storage
buffer or from a texture as the device allows
([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)), and is
tested on Mesa's OpenGL ES
([ADR-0247](adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)).

### `render.canvas` and `ui.draw.menu` before and after

At 3840 × 2160 on the RX 6900 XT (RADV, Mesa 26.2.6), the GPU's clock fixed at `high`, offscreen,
release builds, on 2026-11-12: three runs of each, before on `38bc80b`, M6d.4b1b's code, and after
on `5291eb1`, in turn, run after run, in the same minute, the load average under 1.5 at their
start. Each figure is a median of 30 frames; the range is that of the three runs. The GPU's figure
is the canvas's pass alone, its GPU idle before it, as M6d.4b1b measured it. The device has
storage buffers: the canvas reads from one.

| Screen | GPU before | GPU after | CPU before | CPU after |
|---|---|---|---|---|
| `render.canvas`, the editor's screen | 291.2–291.4 µs | 258.6–258.8 µs | 368.7–408.9 µs | 345.2–378.3 µs |
| `render.canvas`, the game's menu | 233.6–233.8 µs | 221.4 µs | 155.9–163.9 µs | 137.6–160.9 µs |
| `ui.draw.menu` | 207.7–207.8 µs | 198.6–198.8 µs | 329.9–331.3 µs | 332.2–383.4 µs |

What the interface adds to a frame over a view, the examples' sky with its bloom and tone mapping,
as [ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md) counts the
budget, the same runs, the median of 30 pairs of frames; its passes within that frame beside it,
one pass, which is its own span:

| Screen | Added to the frame | Its passes within the frame |
|---|---|---|
| `render.canvas`, the editor's screen | 260.2–260.6 µs | 258.8–258.9 µs |
| `render.canvas`, the game's menu | 221.9–222.6 µs | 221.3–221.4 µs |
| `ui.draw.menu` | 199.0–199.8 µs | 199.0 µs |

At the smaller tiers, what the interface adds, in the same runs: the editor's screen 44.6–44.7 µs
at 1280 × 800 and 76.3–76.5 µs at 1920 × 1080; the game's menu 31.0–31.1 µs and 60.0–60.3 µs;
`ui.draw.menu` 28.2–28.3 µs and 53.9–54.2 µs.

What they say:

- Reading each field when its kind needs it takes 11 % off the editor's screen on the GPU, 5 % off
  the game's menu and 4 % off `ui.draw.menu`: a fragment no longer loads the item's nine words
  whole. Its images are the same: the `interface`
  example's five images, dark and light, mirrored, at twice the scale and with its dialog, identical
  byte for byte on lavapipe before and after.
- The CPU stays within the runs' spread: the items' bytes are written as before, 32 bytes of
  transforms after them.
- What the interface adds to a frame is its passes' time and 1 to 2 µs: one boundary between
  the view's last pass and the canvas's, the GPU's wait there. Every screen keeps the interface's
  0.5 ms, counted so, at 3840 × 2160; at 1280 × 800 the editor's screen adds 44.6 µs, within the
  handheld tier's 50 µs with one pass.
- The texture's store was not timed on the RX 6900 XT, which has storage buffers; M6d.4a's
  prototype measured it 13 to 20 % slower than S2. On lavapipe, at WebGL2's limits, it draws the
  bytes of the buffer, and on Mesa's OpenGL ES 3.0 those of lavapipe within 1/255 on 106 channels
  of 65,536.
- The counters of CI gain `passes of the interface`, 1 on each screen and tier.

### CI

GitHub's hosted runners, on 2026-11-12, each run green, on `5291eb1`; `Compositors` ran, since
`flake.nix` changed:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 10 s |
| `check (headless)` | 11 min 1 s |
| `check (windowed)` | 7 min 20 s |
| `check (game)` | 12 min 58 s |
| `check (gles)` | 3 min 17 s |
| `windows (tests)` | 15 min 38 s |
| `windows (render)` | 7 min 16 s |
| `windows (game)` | 5 min 30 s |
| `windows-release` | 15 min 43 s |
| `compositors`, the longest, Mutter | 14 min 24 s |
| Docs' `links` | 19 s |

Every job stays within its limit of 20 minutes; the closest, `windows-release` and
`windows (tests)`, have some 4 minutes 20 s to spare. The new job, `check (gles)`, builds
`uwui-render`'s tree alone with wgpu's GL backend and runs its tests twice, in 3 min 17 s.
`check (game)` took 5 min 9 s more than at M6d.4b1b. Its steps whose code did not change took 1.5
to 2 times as long, the zone cooked and its tests 5 min 5 s against 3 min 22 s, the game in
Weston 4 min 1 s against 2 min 3 s: the runner was slower, as the runners' speed varies from one
day to the next ([`debt.md`](debt.md)). The counters' step took 2 min 18 s against 1 min 2 s, which
also counts the frames that `render.canvas` and `ui.draw.menu` now draw over a view.

## M6d.3c3, reflection out of uwui

uwui without `slime-reflect` and `slime-serialize`, and `LinearColor` described by `slime-reflect`
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)), on 2026-11-12, an
AMD Ryzen 7 5800X, 16 logical CPUs, Linux, the machine at rest: the load average under 0.8 and no
other `cargo` or `rustc` at the start of each series.

The time of compiling `uwui` and `slime-cook` again, in debug, after a public function is added to
the crate's root, `cargo build -p <crate>`, five runs each, before and after in turn. *Before* is
`38bc80b`, in a worktree with a target directory of its own; *after* is `4c57a59`. A first series
of the cooker, whose first run built its dependencies again with other features, was set aside:

| Crate | Before, median and range | After, median and range |
|---|---|---|
| `uwui` | 0.93 s, 0.81 to 1.05 | 0.85 s, 0.82 to 0.93 |
| `slime-cook` | 0.57 s, 0.56 to 0.58 | 0.57 s, 0.57 to 0.68 |

- `uwui` compiles again some 9 % faster without its derives of reflection; the cooker, which the
  milestone did not change, as fast.

At `10b86bb`, the machine at rest, the times that M6d.3a and M6d.3b2 left unmeasured at rest: in
debug, `uwui-kdl` again after the same change, five runs, and `uwui-kdl` and `uwui` from nothing,
`cargo build -p <crate>` into an empty target directory, the dependencies downloaded, three runs;
the load average rose to 7.9 with the builds of `uwui`'s own dependencies:

| Build | Median | Range |
|---|---|---|
| `uwui-kdl` again | 0.16 s | 0.15 to 0.18 |
| `uwui-kdl` from nothing | 0.34 s | 0.34 to 0.34 |
| `uwui` from nothing, its dependencies with it | 19.89 s | 19.51 to 21.03 |

The time of reading the editor's default layout and fitting it to the editor's panels, left by
M6d.3c2: through reflection reading its TOML at `8a1d064`, and through `uwui::dock`'s reader of
its KDL at `38bc80b`, whose reader `4c57a59` keeps unchanged. A test not kept in the repository
read it 1 000 times, seven times, after 200 reads to warm up, in release builds, three runs each,
in turn:

| Measure, median of seven batches | Before, TOML through reflection | After, KDL |
|---|---|---|
| the editor's default layout read and fitted | 75.9, 76.2, 77.7 µs | 9.4, 9.9, 9.4 µs |

- Reading the editor's default layout takes some 88 % less time, as its allocations fell from
  1 872 to 76 ([M6d.3c2](#m6d3c2-docks-layouts-in-kdl)).

The fixtures of verdicts compare a colour's numbers within 1e-5: on GitHub's Windows runner, the
largest difference was 3.84e-7 in the themes' fixture and 3e-8 in the sheets', on `5d45d2d`; on
Linux, none.

GitHub's hosted runners, on 2026-11-12, each run green, on `5d45d2d`; `Compositors` and Docs did
not run, their paths untouched:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 51 s |
| `check (headless)` | 17 min 10 s |
| `check (windowed)` | 8 min 58 s |
| `check (game)` | 10 min 21 s |
| `windows (tests)` | 15 min 24 s |
| `windows (render)` | 6 min 32 s |
| `windows (game)` | 7 min 7 s |
| `windows-release` | 12 min 7 s |

Every job stays within its limit of 20 minutes; the closest, `check (headless)`, has 2 min 50 s to
spare. It took 3 min 16 s more than at M6d.4b1b: each of its phases ran some 25 % slower, the
build 6 min 28 s from 5 min 2 s, the tests 6 min 41 s from 5 min 33 s, a check of a few seconds as
slow, the runner slower rather than the milestone heavier; on `061fd88`, its first run after
`Cargo.lock` changed, 17 min 19 s.

## M6d.3c1, shortcuts in KDL

The editor's tables of shortcuts read in KDL by uwui's own reader, in place of the engine's
reflection ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)), on
2026-11-12. `ui.tree.look` reads them, its own and Blender's way laid over it, beside the look's
documents, as the editor does at its start.

Reading the editor's two tables allocates 324 times, from 1 117, in a debug build, as CI counts
them; reading the look's documents is unchanged, 3 376, and so is every other counter. Of the 324,
the table that finds two chords of the same keys, on each platform, takes some 120: it keeps the
reading linear in the table, where comparing each chord with every other took 205 allocations and
time that grew with the square of a scope's size.

On 2026-11-12, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds on lavapipe's settings.
*Before* is `96bd624`, its tables in TOML read through reflection, the benchmark's reading of them
added alone; *after* is the milestone's code before its closing review, which then made the search
for chords given twice linear: these times were not taken again, the machine busy. The two binaries ran in turn, twice each, the load
average 0.92 at the start and 3.48 at the end, another session's build starting during the second
round:

| Measure, median of 15 | Before | After |
|---|---|---|
| the editor's tables of shortcuts read, its own and Blender's way, by `Ui::set_shortcuts` | 94.4, 97.8 µs | 44.8, 46.2 µs |
| the look's documents read, its sheet and its themes, by `Ui::set_style` | 685.2, 824.5 µs | 694.8, 756.9 µs |

- Reading the tables took half the time: what reflection allocated for each chord, its path and its
  value, is gone.
- The editor's documents read at its start, the look and the tables, take some 0.75 ms; the look's
  reading changes within the runs' spread.

The cooker's time of compiling again was not measured: other sessions' benchmarks kept the machine
busy ([`debt.md`](debt.md)). Its dependencies did not change; it no longer encodes a table of
shortcuts into the binary form.

GitHub's hosted runners, on 2026-11-12, each run green, on `44bf0f8`; `Compositors` did not run, its
paths untouched:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 51 s |
| `check (headless)` | 11 min 42 s |
| `check (windowed)` | 11 min 47 s |
| `check (game)` | 15 min 2 s |
| `windows (tests)` | 14 min 39 s |
| `windows (render)` | 7 min 42 s |
| `windows (game)` | 10 min 50 s |
| `windows-release` | 15 min 48 s |
| Docs' `links` | 17 s |

Every job stays within its limit of 20 minutes; the closest, `windows-release`, has 4 min 12 s to
spare.

## M6d.3b2, style sheets in KDL

The look's style sheet read in KDL by the code that `uwui-macros` derives, as its themes are
([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)), on 2026-11-11.

Reading the look's documents allocates 3 376 times, from 95 970, in a debug build, as CI counts
them; every other counter is unchanged. What reflection allocated for each value of each rule is
gone: a rule's name is borrowed from the text, its declarations made as they are read.

On 2026-11-12, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds on lavapipe's settings.
*Before* is `cb45105`, its sheet read through reflection; *after* is `cbc1390`. The two binaries ran
in turn, twice each, the load average 0.88 at the start:

| Measure, median of 15 | Before | After |
|---|---|---|
| the look's documents read, its sheet and its themes, by `Ui::set_style` | 4.87, 5.05 ms | 0.82, 0.79 ms |
| a frame after the look's colours changed, every element styled again | 47.91, 48.66 ms | 47.90, 48.39 ms |
| the frames of the transition that it starts, together | 536.26, 532.16 ms | 555.12, 531.92 ms |
| a frame after the size of text changed, every text laid out again | 142.26, 155.31 ms | 149.90, 159.77 ms |

- Reading the look's documents takes 84 % less time: 0.8 ms, from 8.2 ms before M6d.3b1.
- The frames change within the runs' spread.

The time of compiling `uwui-kdl` and `uwui` again, in debug, after a public function is added to
each crate's root, `cargo build -p <crate>`, five runs each, before and after in turn; the load
average rose from 1.8 to 4.3 as they ran, the figures indicative:

| Crate | Before, median and range | After, median and range |
|---|---|---|
| `uwui-kdl` | 0.18 s, 0.17 to 0.18 | 0.19 s, 0.18 to 0.20 |
| `uwui` | 0.89 s, 0.85 to 0.93 | 0.95 s, 0.94 to 0.98 |

- `uwui` compiles again 7 % slower, the readers that its derives generate added; both stay under a
  second.

GitHub's hosted runners, on 2026-11-12, each run green, on `cbc1390`, the first run after the
toolchain gained the web's target, which the caches' keys hold:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 28 s |
| `check (headless)` | 13 min 50 s |
| `check (windowed)` | 11 min 23 s |
| `check (game)` | 10 min 50 s |
| `windows (tests)` | 15 min 11 s |
| `windows (render)` | 7 min 30 s |
| `windows (game)` | 11 min 27 s |
| `windows-release` | 15 min 56 s |
| `compositors (sway)` | 11 min 56 s |
| `compositors (weston)` | 13 min 37 s |
| `compositors (x11)` | 14 min 30 s |
| `compositors (mutter)` | 16 min 18 s |
| `compositors (kwin)` | 16 min 58 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes; the closest, `compositors (kwin)`, has 3 min 2 s to
spare, and `check (headless)` 6 min 10 s, 3 min 46 s faster than on `58082b9`.

uwui's weight in a build for the web, by a probe outside the repository that lays out and draws a
label and a button, its variant *read* reading a sheet and a theme that the host gives as text:
built with the project's toolchain, 1.99.0, for `wasm32-unknown-unknown` in release, its size
optimised (`opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, stripped), not passed
through `wasm-opt`, and compressed by brotli 1.2.0 at its quality 11. *Before* is `cb45105`, the
sheet read through reflection; *after* is `8f045a2`:

| Module | Raw | Brotli |
|---|---|---|
| before, nothing read | 4 540 078 B | 2 371 459 B |
| before, the documents read | 4 826 665 B | 2 455 315 B |
| after, nothing read | 4 428 749 B | 2 349 389 B |
| after, the documents read | 4 560 599 B | 2 382 996 B |
| after, `parley` without `complex-scripts`, nothing read | 1 374 559 B | 417 564 B |
| after, `parley` without `complex-scripts`, the documents read | 1 509 043 B | 454 679 B |

- Reading the documents weighs 33 607 B compressed, from 83 856 B: 37 115 B in a module without
  `parley`'s dictionaries, which compress less well beside it. uwui's core is 22 kB lighter, its
  interface keeping no registry of reflection.
- uwui's core weighs 2.35 MB compressed, against the provisional budget of 1 MB
  ([ADR-0181](adr/0181-uwuis-scope.md)); 1.93 MB of it are ICU4X's dictionaries of the words of
  Chinese and Japanese, Burmese, Khmer, Lao and Thai, which `parley`'s feature `complex-scripts`
  brings; without them, 0.42 MB. The owner kept it as debt ([`debt.md`](debt.md)).

## M6d.3b1, themes in KDL

The look's themes read in KDL by uwui's own reader, the look's style sheet still through
reflection ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)), on
2026-11-11, an AMD Ryzen 7 5800X, 16 logical CPUs, Linux, release builds on lavapipe's settings.
*Before* is `2f4dbcb`, its themes read through reflection, built with `ui.tree.look`'s new series;
*after* is `58082b9`. The two binaries ran in turn, twice each, the load average below 1:

| Measure, median of 15 | Before | After |
|---|---|---|
| the look's documents read, its sheet and its themes, by `Ui::set_style` | 8.22, 8.18 ms | 4.30, 4.36 ms |
| a frame after the look's colours changed, every element styled again | 44.13, 42.91 ms | 40.63, 41.52 ms |
| the frames of the transition that it starts, together | 474.76, 440.54 ms | 434.15, 438.17 ms |
| a frame after the size of text changed, every text laid out again | 135.78, 132.22 ms | 130.61, 128.73 ms |

Reading the look's documents allocates 95 970 times, from 127 736, in a debug build, as CI counts
them; every other counter is unchanged.

- Reading the look's documents takes 47 % less time and allocates 25 % less: a theme is read once,
  where reflection parsed it again for each value. What remains is the sheet's, read through
  reflection until M6d.3b2.
- The frames change within the runs' spread.
- The times of compiling `uwui` and `uwui-kdl` were not measured: another session's `cargo` ran,
  the load average between 3.3 and 3.8.

GitHub's hosted runners, on 2026-11-11, each run green, on `58082b9`, `windows-release` run again
after GitHub refused its artefact five times:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 40 s |
| `check (headless)` | 17 min 36 s |
| `check (windowed)` | 11 min 38 s |
| `check (game)` | 15 min 23 s |
| `windows (tests)` | 12 min 27 s |
| `windows (render)` | 7 min 54 s |
| `windows (game)` | 8 min 15 s |
| `windows-release` | 14 min 56 s |
| Docs' `links` | 21 s |

Every job stays within its limit of 20 minutes. `check (headless)` took 48 s more than on `0e675a0`,
its margin 2 min 24 s; on `32b3f0b`, before the review's changes, it took 17 min 30 s.

## M6d.4a, the canvas's prototype

The canvas's *layouts*, the ways it hands its items to its shaders, drawn by the prototype of
[ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md), at
[`744dce3`](https://github.com/Slime-Corp/SlimeEngine/tree/744dce3373481e0ee054e665165a0fc5b4fc4faf/crates/canvas-prototype)
on a branch since deleted, on 2026-11-12. S is today's storage buffer, each fragment reading
its whole item; S2 the same buffer, fields read one by one; T a texture read by index, fields one
by one; I instances, one format for each kind. 30 frames of each layout after 10 of warm-up, the
layouts in turn frame by frame, each frame waited for; medians, in µs. The *passes* are the GPU
time of the frame's render passes, summed, as `render.canvas` times the canvas; the *span*, in
brackets, runs from the frame's first copy of its items to the end of its last pass, the gaps
between passes included. The bytes are those written each frame.

On the RX 6900 XT, its clocks held at their highest by the owner, the machine at a load of 1.5,
through radv for Vulkan and radeonsi for OpenGL ES 3.0, Mesa 26.2.6; the two screens of
`render.canvas`, on Vulkan:

| Screen, size | S | S2 | I | T |
|---|---|---|---|---|
| Editor, 1280 × 800 | 46.8 (58.3) | 44.1 (55.5) | 47.5 (57.1) | 50.0 (62.1) |
| Editor, 1920 × 1080 | 80.0 (91.4) | 75.7 (87.0) | 78.2 (87.8) | 87.5 (99.5) |
| Editor, 3840 × 2160 | 291.6 (303.1) | 258.6 (270.1) | 267.8 (277.4) | 307.9 (320.0) |
| Game's menu, 1280 × 800 | 31.9 (37.4) | 30.5 (36.0) | 101.9 (109.4) | 36.0 (42.7) |
| Game's menu, 1920 × 1080 | 62.6 (68.1) | 59.7 (65.2) | 128.3 (135.7) | 71.1 (77.9) |
| Game's menu, 3840 × 2160 | 233.6 (239.1) | 221.0 (226.4) | 277.7 (285.0) | 265.9 (272.8) |

The editor takes 17 draws and 2,790,304 bytes, I 20 draws and 977,736 bytes; the game's menu 3
draws and 598,336 bytes, I 287 draws, one at each change of kind, and 207,416 bytes. The CPU
records the menu in 19 to 32 µs with S, S2 and T, in 258 to 277 µs with I, and writes the items'
bytes in 128 to 150 µs for the menu, 529 to 562 µs for the editor, alike in every layout. On
OpenGL ES, which gives no GPU time, the CPU's submission and the frame's time to the end of the
wait:

| Screen, size | I, submit | I, frame | T, submit | T, frame |
|---|---|---|---|---|
| Editor, 1280 × 800 | 157 | 331 | 228 | 472 |
| Editor, 3840 × 2160 | 164 | 571 | 236 | 731 |
| Game's menu, 1280 × 800 | 398 | 548 | 114 | 258 |
| Game's menu, 3840 × 2160 | 409 | 739 | 120 | 487 |

The effects on the game's menu, on Vulkan; S2 did not run them:

| Effect | Size | S | I | T | Bytes, S and T; I |
|---|---|---|---|---|---|
| Each panel turned, one card scaled | 1280 × 800 | 35.9 (41.4) | 109.5 (117.1) | 41.9 (48.5) | 614,672; 329,844 |
| Each panel turned, one card scaled | 1920 × 1080 | 69.9 (75.4) | 136.4 (144.0) | 82.3 (89.0) | 614,672; 329,844 |
| Each panel turned, one card scaled | 3840 × 2160 | 255.8 (261.3) | 289.7 (297.4) | 303.5 (310.1) | 614,672; 329,844 |
| A panel drawn apart and faded | 1280 × 800 | 38.4 (47.4) | 110.8 (128.6) | 44.0 (55.8) | 598,624; 321,440 |
| A panel drawn apart and faded | 1920 × 1080 | 72.6 (81.7) | 138.6 (156.5) | 84.4 (104.0) | 598,624; 321,440 |
| A panel drawn apart and faded | 3840 × 2160 | 260.8 (274.2) | 294.6 (312.5) | 306.8 (322.9) | 598,624; 321,440 |
| The same, the panel's texture kept | 1280 × 800 | 31.4 (36.2) | 86.1 (94.5) | 36.4 (42.5) | 375,216; 202,972 |
| The same, the panel's texture kept | 1920 × 1080 | 61.6 (66.4) | 111.2 (119.6) | 72.3 (78.4) | 375,216; 202,972 |
| The same, the panel's texture kept | 3840 × 2160 | 232.3 (237.1) | 256.4 (264.8) | 275.0 (281.0) | 375,216; 202,972 |
| Four glass panels, one break of the pass | 1280 × 800 | 93.6 (163.8) | 164.8 (237.4) | 99.0 (176.9) | 1,152,560; 614,068 |
| Four glass panels, one break of the pass | 1920 × 1080 | 148.5 (220.5) | 211.7 (282.6) | 158.9 (235.8) | 1,155,440; 615,588 |
| Four glass panels, one break of the pass | 3840 × 2160 | 454.1 (545.5) | 473.7 (557.7) | 489.6 (585.7) | 1,155,440; 615,588 |
| Twenty paths of flattened curves | 1280 × 800 | 107.6 (111.8) | 83.5 (88.4) | 118.0 (122.8) | 22,336; 20,732 |
| Twenty paths of flattened curves | 1920 × 1080 | 190.2 (194.2) | 140.4 (145.2) | 205.5 (210.3) | 22,336; 20,732 |
| Twenty paths of flattened curves | 3840 × 2160 | 712.6 (716.8) | 508.8 (513.7) | 766.5 (771.4) | 22,336; 20,732 |

A glass panel's blur takes 9 to 13 µs at 1920 × 1080 and 13 to 20 µs at 3840 × 2160; drawing the
canvas's texture onto the window some 9.5 and 30 µs. With 100,000 items, the CPU makes them in
3.1 ms and writes their 14.4 MB in 2.9 ms; one box moved and written alone, 144 bytes, takes
1.2 µs; the passes then take, at 1280 × 800 and 3840 × 2160, 69.3 and 193.3 µs with S, 153.2 and
223.9 with I, 70.7 and 206.1 with T. On OpenGL ES at 1920 × 1080, T submits the 100,000 items
written whole in 1,031 µs, the box alone in 83 µs.

Every layout's images are within 2/255 of S's on Vulkan, except the turned panels on radeonsi's
OpenGL ES: up to 10/255; T's 16 pixels above 3/255 all lie in the images of colours drawn turned,
and some 200 more within 2/255.

On lavapipe, Mesa 26.2.4, on the AMD Ryzen 7 5800X, from a load of 2.0, which lavapipe's own
threads raise; the passes, in ms:

| Screen, size | S | S2 | I | T |
|---|---|---|---|---|
| Editor, 1280 × 800 | 21.5 | 17.2 | 11.8 | 17.3 |
| Editor, 1920 × 1080 | 34.8 | 27.6 | 15.9 | 28.5 |
| Editor, 3840 × 2160 | 107.3 | 84.4 | 36.4 | 87.0 |
| Game's menu, 1280 × 800 | 9.8 | 8.1 | 7.7 | 9.6 |
| Game's menu, 1920 × 1080 | 19.6 | 16.1 | 10.0 | 16.4 |
| Game's menu, 3840 × 2160 | 75.6 | 61.0 | 24.8 | 64.9 |

The effects at 1920 × 1080, in the same order, S, I and T: the turned panels 29.8, 14.4 and 20.0;
the panel drawn apart 28.6, 13.7 and 21.8; the glass 47.9, 25.3 and 34.1; the paths 26.3, 19.2 and
22.4. A CPU that draws spends its time in each fragment's reads, of which I has the fewest: it ranks
I first, against the GPU. The runs' whole output is not kept; the prototype's README says how
to run them again.

CI, at `37ac9b1`: the milestone changed documents alone, which run the `Docs` workflow alone:

| Job | Time |
|---|---|
| Docs' `links` | 21 s |

## M6d.6, the series of headless compositors

The editor and *Hunna Wood* in five headless compositors
([ADR-0240](adr/0240-the-series-input-its-table-and-its-jobs.md)), on 2026-11-11, at the
revision of nixpkgs that `flake.lock` pins. What each compositor gives, and what differs, is in
[`compositors.md`](compositors.md).

The `compositors` workflow's jobs on CI's runners, `ubuntu-24.04`, at `e59a3c0`, the code of this
milestone before its review's changes, each from its start to its end; the series' own step, and
the series' shell fetched beside the default one:

| Job | Whole | The series | The series' shell |
|---|---|---|---|
| `compositors (weston)` | 14 min 21 s | 13 min 12 s | 15 s |
| `compositors (sway)` | 15 min 8 s | 14 min 8 s | 11 s |
| `compositors (kwin)` | 14 min 5 s | 12 min 55 s | 12 s |
| `compositors (mutter)` | 9 min 27 s | 8 min 25 s | 9 s |
| `compositors (x11)` | 12 min 24 s | 11 min 15 s | 12 s |

Each job stays within its limit of 20 minutes; most of each is the build of the editor, the game
and the tests, which each job makes alone.

What the series' shell, `nix develop .#compositors`, adds to the store beyond the default shell,
unpacked, by `nix path-info --recursive` on the two shells and on each package:

| Package | Beyond the default shell |
|---|---|
| The whole shell | 712 MB |
| KWin 6.7.5 | 360 MB |
| Mutter 50.4 | 203 MB |
| Xvfb 21.1.24 | 3 MB |
| libei 1.6.0, xdotool, wayland-utils 1.3.0 | 0 MB |
| Development outputs that the shell's inputs bring (Vulkan's headers, GTK's and others) | 146 MB |

The intervals between the starts of the `window` example's frames, at most 240 a second, 590 of
them after the first 10, by `scripts/frame-pacing.py`, drawn with lavapipe. KWin's output refreshes
at 60 Hz alone; Xvfb gives no rate. In CI, at `e59a3c0`:

| Compositor | Frames a second | Mean | Standard deviation | 99th percentile | Longest |
|---|---|---|---|---|---|
| Weston | 240.00 | 4.167 ms | 0.020 ms | 4.219 ms | 4.243 ms |
| sway | 224.98 | 4.445 ms | 0.055 ms | 4.588 ms | 5.175 ms |
| KWin, at 60 Hz | 59.94 | 16.683 ms | 0.500 ms | 17.568 ms | 17.658 ms |
| Mutter | 233.17 | 4.289 ms | 0.944 ms | 5.957 ms | 24.884 ms |
| X11 | 238.48 | 4.193 ms | 0.392 ms | 5.430 ms | 10.125 ms |

On a Ryzen 7 5800X, in a debug build, no cargo nor rustc running as each run started, though the
machine's load was 2 to 6, the other track of the stage and the milestone's review working beside:

| Compositor | Frames a second | Mean | Standard deviation | 99th percentile | Longest |
|---|---|---|---|---|---|
| Weston | 240.00 | 4.167 ms | 0.016 ms | 4.217 ms | 4.227 ms |
| sway | 226.48 | 4.415 ms | 0.075 ms | 4.670 ms | 4.802 ms |
| KWin, at 60 Hz | 59.97 | 16.675 ms | 0.877 ms | 19.444 ms | 22.688 ms |
| Mutter | 237.95 | 4.203 ms | 0.867 ms | 4.256 ms | 25.200 ms |
| X11 | 240.00 | 4.167 ms | 0.073 ms | 4.244 ms | 5.316 ms |

What it says:

- Weston paces the frames on its signal within 0.02 ms; sway's frames fall a little behind 240 a
  second, about 4.4 ms each, steadily.
- Mutter's frames keep their median at the refresh, but some come up to 25 ms late, in CI and on
  the machine alike: the widest spread of the series. X11, which gives no refresh rate, follows the
  engine's own schedule.
- These times are the frames' starts, which the engine reads today; when a frame shows is M6d.7's,
  through each platform's presentation times
  ([ADR-0227](adr/0227-the-time-that-motion-reads.md)).

## M6d.2b2b3, tokens

Tokens named by own styles and read when the interface takes its themes
([ADR-0238](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md)), on 2026-11-11.
*Before* is `ba7c3e7`, the code of M6d.2b2b2; *after* is the milestone's working tree. The
counters, in a debug build, as CI counts them, on lavapipe:

| Benchmark | Counter | Before | After |
|---|---|---|---|
| `ui.tree.look` | elements styled by the frame of the change, own styles naming tokens | not counted | 12 487 |
| `ui.tree.look` | allocations of the frame of the change, own styles naming tokens | not counted | 109 804 |
| `ui.tree.look` | allocations of the frame of the change for each element styled, own styles naming tokens | not counted | 8.79, at most 20 |
| `ui.tree.look` | bytes allocated by the frame of the change | 24 487 625 | 24 488 489 |
| `ui.tree.look` | bytes allocated by the frame after the size of text changed | 91 044 670 | 91 045 534 |

What it says:

- A tree whose labels' and buttons' own styles name a role and a token of its own allocates, in
  the frame after its colours changed, 348 times more than the same tree whose labels and buttons
  have no own style, for 12 487 elements styled: 8.79 allocations for each element against 8.77,
  within ADR-0232's target of 20. The 348 count the own styles and the tokens together.
- Two frames allocate 864 bytes more, the same number of times, 0.0035 % of the frame after a
  change of colours and 0.0009 % of the frame after a change of the size of text: each own style
  kept in the styles made holds a list of its tokens, empty when it names none, 24 bytes. The owner
  accepted it. A declaration of an own style keeps the place of its token in the room that its
  state leaves, so that it takes no more room than before: holding the token itself, it took
  twice its 56 bytes, and the frame that builds the editor's inspector again allocated 1.5 %
  more bytes.
- Reading the look's documents allocates as before, 127 736 times: the tokens' values are read
  into the table of the read before, kept for its room.
- Every other counter of every benchmark is unchanged; so are the `interface` example's image,
  compared before and after on lavapipe, and the two fixtures of styles.

The times of the frames, and of compiling `uwui` with its setters generic, were not measured: the
machine was not at rest, the other track of the stage building and running its tests.

GitHub's hosted runners, on 2026-11-11, each run green, on `2ef0262`:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 52 s |
| `check (headless)` | 16 min 48 s |
| `check (windowed)` | 8 min 52 s |
| `check (game)` | 12 min 50 s |
| `windows (tests)` | 13 min 59 s |
| `windows (render)` | 6 min 56 s |
| `windows (game)` | 7 min 9 s |
| `windows-release` | 16 min 28 s |
| Docs' `links` | 25 s |

Every job stays within its limit of 20 minutes. `check (headless)` took 35 s more than on `72ff330`,
its margin now 3 min 12 s; `windows-release` 2 min 38 s more, its margin 3 min 32 s. Both run the
whole workspace's build; the milestone adds two files of tests and no crate.

## M6d.2b2b2, the user's layer over what code writes

The user's size of text through the cascade and a list's rows, given as `Preferences` with less
motion ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)),
on 2026-11-11. *Before* is `cd5a71e`, the code of M6d.2b2b1; *after* is the milestone's working
tree. The counters, in a debug build, as CI counts them, on lavapipe:

| Benchmark | Counter | Before | After |
|---|---|---|---|
| `ui.tree.look` | elements styled by the frame after the size of text changed, to 200 % | not counted | 12 487 |
| `ui.tree.look` | allocations of the frame after the size of text changed | not counted | 894 229 |
| `ui.tree.look` | bytes allocated by the frame after the size of text changed | not counted | 91 044 670 |
| `ui.tree.look` | allocations of the same tree's first frame at 200 % | not counted | 894 720 |
| `ui.tree.look` | allocations of the frame after the size of text changed for each element styled, at most the first frame's | not counted | 71.61, at most 71.66 |

What it says:

- A change of the size of text lays every text out again: it allocates as much as the tree's first
  frame at that size, its target, 71.6 times for each element. At 200 % the labels of the tree's
  panels, 300 logical pixels wide, break into more lines than at 100 %, whose first frame
  allocates 67.2 times for each element.
- Every other counter of every benchmark is unchanged; so are the images. The fixture of the
  `widgets` example's styles was recorded again: 126 of its lines changed, the labels and values
  whose width the example now writes as a least width, which draw the same.

The times of the frames were not measured, by the owner's choice: the machine could not be at
rest, other sessions building by turns. The first frame at 100 %, 67.2 allocations for each
element, was read from a run of the benchmark during the milestone, before its counter compared
the frame at 200 %; no counter keeps it. The times of compiling were not measured: the milestone
adds no crate and no dependency.

GitHub's hosted runners, on 2026-11-11, each run green, on `72ff330`:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 12 s |
| `check (headless)` | 16 min 13 s |
| `check (windowed)` | 9 min 24 s |
| `check (game)` | 11 min 48 s |
| `windows (tests)` | 13 min 51 s |
| `windows (render)` | 6 min 49 s |
| `windows (game)` | 6 min 9 s |
| `windows-release` | 13 min 50 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes. `check (headless)` took 5 min 4 s more than on
`e25112c`, every part of it about 1.5 times as long, its build 6 min 10 s against 4 min 6 s, its
tests 6 min 14 s against 4 min 17 s, its cook and samples alike: a slower runner, not the
milestone's few tests; its margin is 3 min 47 s. `windows (tests)` ran both fixtures of styles on
Windows, and the test at 200 %.

## M6d.2b2b1, transitions and the frame of a change of theme

Transitions reading the derive's colours and sharing what they show, and drawing again without
copying a text's key and style
([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)), on
2026-11-11. *Before* is `b32daaa`, the code of M6d.2b2a; *after* is the milestone's working tree.
The counters, in a debug build, as CI counts them, on lavapipe:

| Benchmark | Counter | Before | After |
|---|---|---|---|
| `ui.tree.look` | allocations of the frame of the change | 393 706 | 109 456 |
| `ui.tree.look` | bytes allocated by the frame of the change | 36 988 023 | 24 487 625 |
| `ui.tree.look` | allocations of the frame of the change for each element styled, at most 20 | 31.53 | 8.77 |
| `ui.tree.look` | allocations of a frame of the transition, its first | about 381 000 | 96 763 |
| `ui.tree.look` | bytes allocated by a frame of the transition, its first | not counted | 22 270 483 |
| `ui.tree.look` | allocations of a frame of the transition for each element drawn, at most 19 | 30.51 | 7.75 |
| `ui.tree.look` | elements styled by the frame of the change, drawn by a frame of the transition | 12 487 | 12 487 |
| `ui.tree.look` | frames of 240 Hz of the transition | 29 | 29 |
| `ui.tree.editor` | allocations of a frame after one value of the inspector changed | 32 163 | 32 088 |
| `ui.tree.editor` | bytes allocated by a frame after one value of the inspector changed | 7 157 318 | 7 147 614 |

What it says:

- The frame after a change of the look's colours allocates 72 % less: each element moving no
  longer clones its style, some eleven allocations, the elements that move alike sharing one
  style shown, about a dozen in this tree; and drawing a label again, whose text the cache holds,
  no longer copies the cache's key and the text's style.
- Each frame of the transition allocates 75 % less, for the same two reasons. The figure *before*
  was counted on 2026-11-11 by a copy of the benchmark that matched CI's counter of the frame of
  the change; no counter of a frame of the transition existed. Every later frame of the transition
  allocates within a few allocations of the first, the last a little less, its style no longer
  shown.
- What remains is drawing each element again, its lists of primitives made anew
  ([`debt.md`](debt.md)).
- `ui.tree.editor`'s frame after a value changed draws again some labels, which no longer copy
  their key; its other counters, and the other benchmarks', are unchanged; so are the fixtures of
  the styles and the images.
- The tree holds a dozen styles, all its elements moving alike in groups; a tree whose elements
  each go to a style of their own shares nothing, and the map of styles shown then keeps room for
  each element moving, about 3 MB for 12 487, for the interface's life.

The times of the frames were not measured: the owner's machine could not be at rest, other
sessions building throughout. The times of compiling were not measured either: the milestone adds
no crate and no dependency.

GitHub's hosted runners, on 2026-11-11, each run green, on `e25112c`:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 22 s |
| `check (headless)` | 11 min 9 s |
| `check (windowed)` | 9 min 43 s |
| `check (game)` | 8 min 1 s |
| `windows (tests)` | 14 min 25 s |
| `windows (render)` | 7 min 37 s |
| `windows (game)` | 7 min 50 s |
| `windows-release` | 12 min 19 s |
| Docs' `links` | 20 s |
| uwui's `check`, on its `a28fe47` | 16 s |

Every job stays within its limit of 20 minutes; `windows (tests)`, the longest, has 5 min 35 s of
margin. `windows (tests)` ran both fixtures of styles on Windows, and the tests of transitions.

## M6d.9a1a, the development channel on uwui's core for agents

On 2026-11-12, on an AMD Ryzen 7 5800X, the machine at rest (load 0.2, no `cargo` nor `rustc`
running), no GPU: a request of the development channel answered at once, on the loopback, with 64
bytes after its answer, the median of 21, as `slime-channel`'s test
`a_request_is_answered_in_well_under_the_delay_of_an_acknowledgement` measures it, in a release
build (`cargo test --release -p slime-channel a_request_is_answered -- --nocapture`). Before is
`0dbe7e4`, the channel's binary encoding through the engine's reflection, built in a worktree of
its own; after is `b923757`, M6d.9a1a's, JSON-RPC a message a line through `uwui-agent`. Five passes
each, alternated; the median of the five.

| Measure | Before | After |
|---|---|---|
| a request of the development channel, answered at once, median of 21, release | 48.2 µs | 42.8 µs |
| its five passes | 43.1 to 52.5 µs | 41.4 to 44.8 µs |

M6c.0's 0.14 ms came from the same test, its build not recorded, before later changes of the machine
and the toolchain: it is not compared here. The answer did not grow with JSON; most of it is the
loopback and the threads that hand a request to the game and its answer back.

GitHub's hosted runners, on 2026-11-12, each run green, on `b923757`:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 24 s |
| `check (headless)` | 14 min 32 s |
| `check (windowed)` | 9 min 8 s |
| `check (game)` | 15 min 27 s |
| `check (gles)` | 4 min 4 s |
| `windows (tests)` | 15 min 17 s |
| `windows (render)` | 7 min 4 s |
| `windows (game)` | 10 min 51 s |
| `windows-release` | 16 min 20 s |
| `compositors (weston)` | 13 min 29 s |
| `compositors (sway)` | 19 min 37 s |
| `compositors (kwin)` | 11 min 3 s |
| `compositors (mutter)` | 16 min 59 s |
| `compositors (x11)` | 13 min 16 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes; `compositors (sway)` has 23 s of margin. Against its
run on `5291eb1`, 11 min 35 s, each of its builds took about half again as long, a slower runner,
and the zone was cooked whole, 3 min 2 s against 3 s, where that run found it cooked, its cooker
changed with `slime-serialize`; the agent's session that drives the game, `drive`, took 2 min 43 s against 1 min 56 s.

## M6d.5a, the host's API tried on a prototype

On 2026-11-12, on an AMD Ryzen 7 5800X, in a release build, single runs, the CPU's load not
recorded: the throwaway prototype of [ADR-0249](adr/0249-the-hosts-api-its-items-and-their-table.md),
at [`9e48a0e`](https://github.com/Slime-Corp/SlimeEngine/commit/9e48a0ebbaa0e3d85a8cdcf193c14b297cada026), on a branch since deleted, its test `cost_over_a_field_of_4000_bytes`
(`cargo test -p uwui --release --test host_prototype -- --ignored --nocapture`). A single-line field
holds 4,000 bytes, 2,590 characters; the host asks its questions as an input method would.

| Question | Time |
|---|---|
| a character's rectangle | 109 to 122 µs, of which parley's selection 101 to 109 µs |
| the caret's rectangle | 15 µs, of which parley's caret 3.5 µs |
| the character at a point | 13.5 µs, of which parley's cluster 3.1 µs |
| the text around the caret, its UTF-16 offsets computed | 6.1 µs |
| the text laid out again after an edit, then a question | 1.1 ms, of which shaping 0.88 ms |

Parley's selection walks the whole line, wherever the character lies. Shaping is what each edit
pays already. Against the editor's frame of 4.17 ms at 240 Hz ([the quality bar](quality-bar.md)),
an edit with its question takes about a quarter; a host that asks a rectangle for each character
of a composition pays the first line's figure for each. The lowest machine is not measured, nor
was it at M6d.5c, none being set up; M6d.5c1 counts a pointer's move in uwui's benchmarks. These
are not benchmarks.

How long CI's jobs took on `226ae4c`, the commit that decided the host's API, on 2026-11-13: the
documents changed and `uwui`'s colours' paths compiled only with the tests that read them.

| Job | Time |
|---|---|
| `check (lint)` | 10 min 10 s |
| `check (headless)` | 17 min 12 s |
| `check (windowed)` | 9 min 13 s |
| `check (game)` | 9 min 34 s |
| `check (gles)` | 3 min 28 s |
| `windows (tests)` | 12 min 41 s |
| `windows (render)` | 7 min 0 s |
| `windows (game)` | 5 min 58 s |
| `windows-release` | 12 min 37 s |
| Docs' `links` | 23 s |

Every job stays within its limit of 20 minutes; the compositors' jobs did not run, no path of
theirs changed. Against M6d.9a1a's run above, `check (headless)` took 2 min 40 s more and
`check (lint)` 2 min 46 s more, while `check (game)`, `windows (tests)`, `windows (game)` and
`windows-release` took 3 to 6 min less: the runners vary, and uwui's one `cfg` explains neither.
`check (headless)` keeps 2 min 48 s of margin.

## M6d.5b, the times

The rest, on 2026-11-13, by the checks that the quality bar names, in `scripts/check.sh` on an AMD
Ryzen 7 5800X with lavapipe in a headless Weston, the machine not at rest (the other track
building): the editor at rest with a panel floating, then Hunna Wood paused and minimized, none of
their threads waking in 10 s, as before the milestone. No series ran on the RX 6900 XT, by the
owner's choice: the milestone changes the times given, no frame nor wake at rest.

The counters: the frame of a change of the editor's look (`ui.tree.look`) allocates as many times
as before and 24,688,729 bytes against 24,488,489, 0.8 % more: each transition's start names the
clock that it follows.

How long CI's jobs took on `ab9496e`, the commit that gave uwui the host's times, on 2026-11-13:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 13 s |
| `check (headless)` | 12 min 14 s |
| `check (windowed)` | 10 min 16 s |
| `check (game)` | 11 min 51 s |
| `check (gles)` | 4 min 17 s |
| `windows (tests)` | 11 min 4 s |
| `windows (render)` | 7 min 0 s |
| `windows (game)` | 7 min 50 s |
| `windows-release` | 16 min 46 s |
| `compositors (weston)` | 11 min 39 s |
| `compositors (sway)` | 11 min 47 s |
| `compositors (kwin)` | 14 min 28 s |
| `compositors (mutter)` | 15 min 0 s |
| `compositors (x11)` | 14 min 44 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes. `windows-release` is the longest, with 3 min 14 s
of margin, 4 min 9 s more than at M6d.5a's run above; `check (headless)` took 4 min 58 s less. The
runners vary; the milestone adds no job and one test file of uwui.

## M6d.9a1b1, requests in flight

On 2026-11-13, on an AMD Ryzen 7 5800X: the most bytes held at once while `uwui-agent`'s reader
reads a request's line of 1 MiB, the reader's copy of the line counted, not the caller's, as
`uwui-agent`'s test
`a_request_s_line_costs_a_bounded_multiple_of_its_size_as_it_is_read` counts them through a global
allocator of its own (`cargo test --release -p uwui-agent --test request_memory -- --nocapture`).
Its parameters are one shape repeated in a list; a debug build gives the same figures. It replaces
the 17 times that M6d.9a1a's documents gave, which no measure held.

| A line of 1 MiB whose parameters are a list of | Bytes held at most | Times the line |
|---|---|---|
| numbers, `0` | 26,214,415 | 25.0 |
| empty lists, `[]` | 26,214,415 | 25.0 |
| empty texts, `""` | 26,214,415 | 25.0 |
| empty objects, `{}` | 26,214,415 | 25.0 |
| short texts, `"lamp 3"` | 7,733,269 | 7.4 |
| the world's commands, as an editor sends them | 2,471,605 | 2.4 |

The worst holds a value of 32 bytes for each two or three of the line, in a list that doubles its
room as it grows, its last two blocks held at once. The test fails past 25.5 times. It measures the
reader alone: the game then reads the value into its request, both held a moment, which no test
measures.

On 2026-11-13, on the same machine at rest before each series (load under 1, no `cargo` nor
`rustc` running), in release builds:

- A request of the development channel answered at once, on the loopback, with 64 bytes after its
  answer, the median of 21, as `slime-channel`'s test
  `a_request_is_answered_in_well_under_the_delay_of_an_acknowledgement` measures it
  (`cargo test --release -p slime-channel a_request_is_answered -- --nocapture`). Before is
  `e4616dc`, one request in flight a connection, built in a worktree of its own; after is this
  milestone's, each connection with a reader and a writer. Five passes each, alternated; the median
  of the five.

| Measure | Before | After |
|---|---|---|
| a request of the development channel, answered at once, median of 21 | 41.1 µs | 45.3 µs |
| its five passes | 38.3 to 42.1 µs | 43.7 to 46.3 µs |

  The writer's thread adds a hop between the game's answer and the socket.

- A headless run's frames by the wall's clock, over six seconds after two of warming, while seven
  connections each keep sixteen lists of a thousand entities in flight, of a world of five thousand,
  and an eighth asks how the frames went, as `slime-app`'s test `frames_with_agents_at_the_bounds`
  measures it (`cargo test --release -p slime-app --features development --test channel --
  --ignored frames_with_agents --nocapture`). Each frame rests 1 ms, as the channel's tests do.
  With the budget of a frame's start, 0.5 ms, and without it, the same build with the budget made
  endless. Three passes each, alternated; the load rose to 2.4 during them, the measure's own nine
  threads.

| A frame, with agents at the bounds | With the budget | Without it |
|---|---|---|
| frames in six seconds | 1,424 to 1,474 | 0 |
| median | 4.03 to 4.10 ms | none |
| longest | 5.84 to 12.22 ms | none |

  Without the budget, the agents' requests come back as fast as the frame's start takes them, and
  it never ends. With it, one round, a list of each connection, passes the 0.5 ms alone: the frame
  holds the round and the rest.

GitHub's hosted runners, on 2026-11-13, each run green, on `8581945`:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 27 s |
| `check (headless)` | 17 min 52 s |
| `check (windowed)` | 11 min 31 s |
| `check (game)` | 9 min 59 s |
| `check (gles)` | 4 min 14 s |
| `windows (tests)` | 15 min 29 s |
| `windows (render)` | 7 min 6 s |
| `windows (game)` | 7 min 10 s |
| `windows-release` | 15 min 56 s |
| `compositors (weston)` | 13 min 20 s |
| `compositors (sway)` | 16 min 2 s |
| `compositors (kwin)` | 13 min 28 s |
| `compositors (mutter)` | 14 min 2 s |
| `compositors (x11)` | 14 min 42 s |
| Docs' `links` | 21 s |

Every job stays within its limit of 20 minutes; `check (headless)` keeps 2 min 8 s of margin, the
least, and `compositors (sway)` took 3 min 35 s less than at M6d.9a1a, on another runner.

## M6d.5c1, input as the host's events

A pointer's move, on 2026-11-13, by `editor.hierarchy.100k` in a release build on an AMD Ryzen 7
5800X, the machine not at rest (the other track building, a load of 1.4 to 6.0): the move from a
row of the hierarchy over 100,000 entities to the next and back, each move hovering another row,
given before any frame, as a host gives it; the code before and after a move walked the tree once
for the hover and the rest, built and run in turn, twice.

| Series | A move, median of 15 | Allocations |
|---|---|---|
| Before, first | 3.2 µs | 0 |
| After, first | 1.6 µs | 0 |
| Before, second | 3.2 µs | 0 |
| After, second | 1.6 µs | 0 |

What it says: a move costs half as much, and allocates nothing, which `benches/counters.txt` now
checks. A mouse at 1,000 Hz gives about four moves for each frame at 240 Hz; the engine gives them
uwui as one, so the hierarchy costs about 1.6 µs of hit test for each frame of motion; the editor's
whole window, whose hit test walks every root's elements, costs more, not measured. The lowest
machine of the quality bar was not measured: it is not set up yet. Input to present waits for
M6d.5c3 and the owner's go on the GPU.

The window's input through the engine, on the same day, by `scripts/input-to-present.sh` on
lavapipe in a headless sway at 240 Hz, the machine not at rest: an end-to-end check that the
engine's events and its moves given as one reach the interface, not a measure of the budget,
which waits for the GPU. The editor gave 141 images after 200 inputs apart, clicks, the wheel, keys
and moves, a median of 10.4 ms and a 99th percentile of 13.9 ms; and 441 after 1,000 moves in a
row, 11.6 ms and 17.2 ms. *Hunna Wood* drew a frame every few seconds on lavapipe, too few to give
any; both ended well.

How long CI's jobs took on `b3cc0cd`, the commit that gave uwui its input as the host's events, on
2026-11-13:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 49 s |
| `check (headless)` | 17 min 1 s |
| `check (windowed)` | 9 min 34 s |
| `check (game)` | 13 min 27 s |
| `check (gles)` | 3 min 17 s |
| `windows (tests)` | 15 min 14 s |
| `windows (render)` | 5 min 54 s |
| `windows (game)` | 5 min 56 s |
| `windows-release` | 16 min 5 s |
| `compositors (weston)` | 11 min 29 s |
| `compositors (sway)` | 15 min 48 s |
| `compositors (kwin)` | 10 min 27 s |
| `compositors (mutter)` | 13 min 12 s |
| `compositors (x11)` | 12 min 14 s |
| Docs' `links` | 19 s |

Every job stays within its limit of 20 minutes. `check (headless)` is the longest, with 2 min 59 s
of margin; `windows (tests)` took 15 min 14 s, on another runner. The part adds one test file of
uwui and two tests of `slime-app`.

## M6d.9a1b2, events

On 2026-11-13, on an AMD Ryzen 7 5800X, in release builds, each series started at rest: a load
under 1 over a minute, no `cargo` nor `rustc` running; the loads over five and fifteen minutes still
near 4, from builds that had just ended. Before is `c08c90c`, built in a worktree of its own; after
is this milestone's.

- A request of the development channel answered at once, as M6d.9a1b1 measured it
  (`cargo test --release -p slime-channel --lib a_request_is_answered -- --nocapture`), five passes
  each, alternated; the median of the five. The writer now looks at the subscriptions' cells
  between two items: no change.

| Measure | Before | After |
|---|---|---|
| a request of the development channel, answered at once, median of 21 | 46.3 µs | 45.7 µs |
| its five passes | 45.8 to 50.6 µs | 39.6 to 49.8 µs |

- An event, `play/time`, from the game's publication to the tool's function that the client calls
  on its own thread, on the loopback, 21 times: alone, then each behind the answer to a request of
  a 4K capture's bytes, 3840 × 2160 × 4, which the game leaves for the writer just before it
  publishes, as `slime-channel`'s test `an_event_behind_a_capture` measures it
  (`cargo test --release -p slime-channel --lib an_event_behind -- --ignored --nocapture`). Three
  passes; the median of their medians, and the range of their slowest.

| An event to the tool | Median of 21 | Slowest of 21 |
|---|---|---|
| alone | 22.4 µs | 28.9 to 62.2 µs |
| behind a 4K capture | 13.2 ms | 24.0 to 27.7 ms |

  Behind a capture, the event waits for the writer to write its 33 MB, then goes out before the
  next answer ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).
  A tool that wants its events at once asks for no capture on their connection, as the editor's
  Play does.

- Play's time to control on a level of 100 000 entities, `play.level.100k`
  (`cargo run --release -p slime-benches -- play.level.100k`), before measured by asking the game
  every 5 ms and after by the first `play/time` whose `held` is false; two passes each, alternated.

| `play.level.100k`, of 5 | Before | After |
|---|---|---|
| from the request to control, median, pass 1 | 1,358 ms | 1,503 ms |
| from the request to control, 90th percentile, pass 1 | 1,361 ms | 2,495 ms |
| from the request to control, median, pass 2 | 1,325 ms | 1,330 ms |
| from the request to control, 90th percentile, pass 2 | 1,346 ms | 1,498 ms |
| of it, the editor writing the level, median, pass 1 | 374 ms | 448 ms |
| of it, the editor writing the level, 90th percentile, pass 1 | 379 ms | 804 ms |
| of it, the editor writing the level, median, pass 2 | 366 ms | 368 ms |
| of it, the editor writing the level, 90th percentile, pass 2 | 377 ms | 470 ms |

  The first pass after was disturbed: the editor writing the level, which the milestone does not
  change, took a fifth longer at the median and twice as long at the 90th percentile. In the
  second, the medians agree, and the 90th percentile is a tenth higher, as is the editor's writing,
  which the event does not touch: the event gives about the same time to control as the question
  it replaces, which two passes cannot tell apart better. ADR-0110's budget, at the 90th
  percentile, holds in each. *Hunna Wood*'s `play.zone` runs in a window on the owner's desktop, and was not
  measured again: a [check by hand](checks-by-hand.md).

- At rest, a game subscribed to by two connections wakes none of its channel's threads over a
  second, as `slime-app`'s test `a_run_on_demand_tells_its_subscribers_how_game_time_stands` counts
  their context switches on Linux; it runs on every check.

How long CI's jobs took on `15a6c2b`, the commit that sent tools the events they subscribed to, on
2026-11-13:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 39 s |
| `check (headless)` | 13 min 55 s |
| `check (windowed)` | 7 min 33 s |
| `check (game)` | 9 min 26 s |
| `check (gles)` | 4 min 5 s |
| `windows (tests)` | 15 min 52 s |
| `windows (render)` | 7 min 10 s |
| `windows (game)` | 6 min 28 s |
| `windows-release` | 16 min 12 s |
| `compositors (weston)` | 11 min 32 s |
| `compositors (sway)` | 12 min 45 s |
| `compositors (kwin)` | 11 min 31 s |
| `compositors (mutter)` | 10 min 33 s |
| `compositors (x11)` | 11 min 7 s |
| Docs' `links` | 18 s |

Every job stays within its limit of 20 minutes. `windows-release` is the longest, with 3 min 48 s
of margin. The milestone adds a dozen tests of `slime-channel`, six of `uwui-agent`, one of
`slime-app` that runs a game, and a step to `slime-mcp`'s session of the editor.

## M6d.5c2, the clipboard and the host's questions

The host's questions over a field of one line of 4,000 bytes, on 2026-11-13, in a release build on
an AMD Ryzen 7 5800X, the machine not at rest: another project's tests ran, a load of 2.6 to 4.3.
The prototype of M6d.5a (`9e48a0e`, its test `cost_over_a_field_of_4000_bytes`) and this
milestone's test of the same name (`cargo test -p uwui --release --test questions -- --ignored
--nocapture`) were run in turn, three times each, over the prototype's text: ASCII, two-byte,
three-byte and four-byte characters, `word é 日 😀 ` repeated. Each figure is the range of the
three runs' means, each mean of 2,000 to 20,000 questions; the edit, of 200.

| Question | Prototype | M6d.5c2 |
|---|---|---|
| The text around the caret, 100 units of UTF-16 each side | 6.4 to 6.8 µs | 2.3 to 2.4 µs |
| The box of the last character | 123 to 125 µs | 19 to 20 µs |
| The box of the first character | 113 to 116 µs | 7.5 to 8.4 µs |
| The caret's box at the end | 15.5 to 16.0 µs | 14.7 to 16.5 µs |
| The character at a point | 12.6 to 13.0 µs | 12.6 to 13.0 µs |
| An edit to a new text, Backspace, then a box | 1.14 to 1.18 ms | 1.03 to 1.09 ms |

What it says:

- A character's box costs a sixth of the prototype's: a range of one direction on one line is
  boxed from its ends' carets, where the prototype walked the whole line.
- The text around the caret costs a third: its places are counted once from the text's start,
  then within the excerpt.
- The caret's box and the character at a point cost what they did.
- An edit with its question still takes about a quarter of the editor's frame at 240 Hz: the
  shaping of the edit's new text, which every edit pays, holds it.
- A host that asks a box for each character of a composition, as Android and the web do, pays
  about 20 µs for each.

Over two other texts of 4,000 bytes, the same day, twice each, this milestone's code alone:

| Question | Latin and Hebrew, `word שלום ` repeated | A few of those, then one word of 3,400 letters |
|---|---|---|
| The text around the caret | 2.4 µs | 2.3 µs |
| The box of the last character | 30 to 31 µs | 278 to 286 µs |
| The caret's box at the end | 22 µs | 196 to 199 µs |
| The character at a point | 18 to 19 µs | 204 to 208 µs |
| An edit, Backspace, then a box | 1.34 to 1.38 ms | 0.92 to 0.95 ms |

Two directions cost about half as much again as one. A long word after text of two directions
costs ten times as much, the character at a point included, which calls parley alone: the cause is
not found ([`debt.md`](debt.md)). The lowest machine of the quality bar is not measured: none is
set up yet. These are not benchmarks.

How long CI's jobs took on `5bb456e`, the commit that gave uwui's clipboard to its host, on
2026-11-13:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 39 s |
| `check (headless)` | 11 min 56 s |
| `check (windowed)` | 11 min 31 s |
| `check (game)` | 9 min 35 s |
| `check (gles)` | 3 min 10 s |
| `windows (tests)` | 15 min 41 s |
| `windows (render)` | 5 min 50 s |
| `windows (game)` | 7 min 51 s |
| `windows-release` | 15 min 54 s |
| `compositors (weston)` | 10 min 23 s |
| `compositors (sway)` | 11 min 22 s |
| `compositors (kwin)` | 14 min 34 s |
| `compositors (mutter)` | 11 min 42 s |
| `compositors (x11)` | 11 min 0 s |
| Docs' `links` | 16 s |

Every job stays within its limit of 20 minutes. `windows-release` is the longest, with 4 min 6 s of
margin, and `windows (tests)` keeps 4 min 19 s; `check (headless)` took 5 min 5 s less than at
M6d.5c1, on another runner. The compositors' series found the clipboard as its table says on each.

## M6d.5c3a, input and outputs per target

A pointer's move, on 2026-11-14, by `editor.hierarchy.100k` in a release build on an AMD Ryzen 7
5800X, the machine not at rest (another project's tests building, a load near 15): the move from a
row of the hierarchy over 100,000 entities to the next and back, given before any frame, as a host
gives it; the code before, `bdd1ddd`, built apart, and after, each target's input kept apart, run
in turn, twice.

| Series | A move, median of 15 | Allocations | A frame standing still, median of 15 |
|---|---|---|---|
| After, first | 1.7 µs | 0 | 8.0 µs |
| Before, first | 1.6 µs | 0 | 8.2 µs |
| After, second | 1.6 µs | 0 | 8.3 µs |
| Before, second | 1.7 µs | 0 | 8.0 µs |

What it says: keeping each target's input apart, and finding a root's target at each walk of the
roots, costs nothing that this series can tell, under its noise of 0.1 µs; a move still allocates
nothing, and a frame standing still visits the same 638 elements. The lowest machine of the quality
bar is not measured: none is set up yet. Input to present waits for M6d.5c3b and the owner's go on
the GPU.

The window's input through the engine, on the same day, by `scripts/input-to-present.sh` on
lavapipe in a headless sway at 240 Hz, the machine not at rest: an end-to-end check that the
engine's input still reaches the interface on `TargetId::MAIN`, not a measure of the budget, which
waits for the GPU. The editor gave 147 images after 200 inputs apart, clicks, the wheel, keys and
moves, a median of 11.9 ms and a 99th percentile of 18.3 ms; and 436 after 1,000 moves in a row,
12.4 ms and 17.0 ms, near M6d.5c1's. *Hunna Wood* drew a frame every few seconds on lavapipe, too
few to give any; both ended well.

How long CI's jobs took on `fdd5d74`, the commit that gave each of uwui's roots its target, on
2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 42 s |
| `check (headless)` | 13 min 54 s |
| `check (windowed)` | 11 min 25 s |
| `check (game)` | 12 min 55 s |
| `check (gles)` | 3 min 53 s |
| `windows (tests)` | 15 min 26 s |
| `windows (render)` | 6 min 54 s |
| `windows (game)` | 6 min 40 s |
| `windows-release` | 15 min 55 s |
| `compositors (weston)` | 13 min 14 s |
| `compositors (sway)` | 12 min 38 s |
| `compositors (kwin)` | 10 min 37 s |
| `compositors (mutter)` | 13 min 19 s |
| `compositors (x11)` | 10 min 31 s |
| Docs' `links` | 15 s |

Every job stays within its limit of 20 minutes. `windows-release` is the longest, with 4 min 5 s of
margin, and `windows (tests)` keeps 4 min 34 s. The part adds one test file of uwui, of 19 tests.

## M6d.9a1b3a, the interface's family in uwui

The check that the game built for shipping holds neither the development channel nor uwui's answers
to agents, shown to fail, on 2026-11-14: the step of `scripts/check.sh` run alone, on *Hunna Wood*
built with its default features first, each mutation undone and its files checked by their sha256.

| Mutation | The step |
|---|---|
| None | passes |
| `slime-app`'s manifest gives `uwui` its feature `agents` in every build | fails: the crate `uwui-agent` and uwui's feature `agents` |
| uwui's features read in the tree that is not inverted, as before | fails: the default build shows no `agents` there |
| `cargo tree` given a kind of edge that does not exist | fails: cargo's error |
| The game's binary missing, under a target directory of its own | fails: the binary is missing |
| A text that the binary does not hold, `interface/elementz` | fails: the default build lacks it |

What it says: the step reads `agents` where a feature that another turns on shows, which the tree
that it read before never showed; a text of `uwui::agents` that no call reaches is dropped by the
linker, and the trees find its crate and its feature then.

How long CI's jobs took on `52e5fe1`, the commit that moved the interface's family into uwui, on
2026-11-14; `check (headless)`, the `windows` jobs of tests and release, and `compositors
(mutter)` from their second run, a push of track B's having cancelled the first:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 31 s |
| `check (headless)` | 12 min 48 s |
| `check (windowed)` | 11 min 22 s |
| `check (game)` | 10 min 28 s |
| `check (gles)` | 4 min 11 s |
| `windows (tests)` | 16 min 17 s |
| `windows (render)` | 6 min 47 s |
| `windows (game)` | 8 min 4 s |
| `windows-release` | 15 min 57 s |
| `compositors (weston)` | 9 min 41 s |
| `compositors (sway)` | 11 min 12 s |
| `compositors (kwin)` | 10 min 24 s |
| `compositors (mutter)` | 13 min 3 s |
| `compositors (x11)` | 12 min 3 s |
| Docs' `links` | 18 s |

Every job stays within its limit of 20 minutes. `windows (tests)` is the longest, with 3 min 43 s of
margin, and `windows-release` keeps 4 min 3 s. The part adds 8 tests, 3 of them uwui's, one of
which takes the place of a test of `slime-app`'s.


## M6d.5c3b, frames and times per target

The frame of a change of look, on 2026-11-14, by `ui.tree.look` in a release build on an AMD Ryzen
7 5800X, the machine not at rest (another project building, a load falling from 8 to 5): the code
before, `52e5fe1`, built apart, and after, each target its own frame, run in turn, three times
each.

| Series | A frame after the look's colours changed, median of 15 | Its transition's 29 frames, together, median of 15 |
|---|---|---|
| Before, first | 56.79 ms | 776.43 ms |
| After, first | 59.58 ms | 871.29 ms |
| Before, second | 51.00 ms | 672.04 ms |
| After, second | 51.94 ms | 671.43 ms |
| Before, third | 50.86 ms | 646.44 ms |
| After, third | 52.22 ms | 695.43 ms |

Both builds style the same 12,487 elements and allocate the same 109,456 times in the frame of the
change; the counters of `benches/counters.txt` are unchanged, a frame standing still allocating as
before. What it says: noting each change on its target and filtering by the element's target may
cost about 1 ms of the change's 51 ms, under the series' noise of some 6 ms between its first
rounds. One target alone is measured: the filters on two targets are read to cost one comparison
for each element waiting, not timed.

Input to present on the GPU, the owner's go, the same day, by `scripts/input-to-present.sh --gpu` on
the RX 6900 XT, its clock on `high`, in a headless sway at 240 Hz; before and after in turn, twice
each, the machine's load falling from 4.5 to 1.9, not at rest. The intervals from an input to the
end of the present of the image after it, before then after, each pair the two series:

| Program | Inputs | Median before | Median after | 99th percentile before | 99th percentile after |
|---|---|---|---|---|---|
| The editor, on the yard | apart | 0.71 ms, 0.97 ms | 0.71 ms, 0.70 ms | 13.05 ms, 13.17 ms | 12.87 ms, 1.55 ms |
| The editor, on the yard | in a row | 12.68 ms, 13.05 ms | 12.37 ms, 12.53 ms | 16.53 ms, 16.67 ms | 16.57 ms, 17.07 ms |
| *Hunna Wood* | apart | 8.81 ms, 9.35 ms | 8.80 ms, 8.75 ms | 16.48 ms, 16.66 ms | 16.58 ms, 16.42 ms |
| *Hunna Wood* | in a row | 12.64 ms, 12.94 ms | 12.81 ms, 12.53 ms | 16.86 ms, 17.40 ms | 16.74 ms, 16.56 ms |

What it says: the engine's input reaches its image as before; the editor and the game draw one
target, and take the path of one. The editor's 99th percentile still passes its frame of 4.17 ms,
an input waiting for the next frame of a schedule of 60 a second, as at M6c.Q2d
([`debt.md`](debt.md)); *Hunna Wood* stays within its two frames.

How long CI's jobs took on `d1c795d`, the commits that gave each target its frame, on 2026-11-14,
run again once track A's run of `52e5fe1` ended (each push to `main` cancels the run before it):

| Job | Time |
|---|---|
| `check (lint)` | 8 min 22 s |
| `check (headless)` | 17 min 15 s |
| `check (windowed)` | 10 min 51 s |
| `check (game)` | 12 min 5 s |
| `check (gles)` | 3 min 11 s |
| `windows (tests)` | 16 min 0 s |
| `windows (render)` | 7 min 12 s |
| `windows (game)` | 6 min 49 s |
| `windows-release` | 11 min 58 s |
| `compositors (weston)` | 14 min 5 s |
| `compositors (sway)` | 15 min 35 s |
| `compositors (kwin)` | 14 min 23 s |
| `compositors (mutter)` | 10 min 20 s |
| `compositors (x11)` | 12 min 40 s |
| Docs' `links` | 23 s |

Every job stays within its limit of 20 minutes. `check (headless)` is the longest, with 2 min 45 s
of margin, 3 min 21 s longer than at M6d.5c3a: the commit carries M6d.9a1b3a's tests too, and the
runners' times vary. `windows (tests)` keeps 4 min. The part adds 13 tests of uwui and one of
`slime-app`'s, in files that existed.

## M6d.5d1, each reader its changes, each target its tree

A change of look and the changes taken after it, on 2026-11-14, by a scratch test that the
repository does not keep: one root of 6,000 buttons and 6,000 texts, 12,001 elements, in the
editor's look, its colours changed from dark to light, then its main target's frame timed, then
one reader's changes taken; a release build on an AMD Ryzen 7 5800X, the machine not at rest
(track A's tests running, a load between 4 and 8). The code before, `05852fa`, built apart, and
after, run in turn three times each, then three times again after the closing review's fixes;
each figure the median of 12.

| Series | The frame of the change, no reader | The frame, one reader | The changes taken |
|---|---|---|---|
| Before, six rounds | 111.2 to 117.8 ms | 113.4 to 119.6 ms | 4.0 to 6.7 ms |
| After, six rounds | 112.4 to 121.7 ms | 114.5 to 121.4 ms | 4.2 to 7.8 ms |

What it says: a reader's own marks cost the change of look and its changes about what one list for
everyone cost, under the noise of a machine that was not at rest. With two readers, the frame and a
take stay in the same ranges. A frame standing still marks nothing, and the counters of
`benches/counters.txt` are unchanged.

How long CI's jobs took on `18b64cd`, the commit that gave each reader its changes, on 2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 9 min 43 s |
| `check (headless)` | 14 min 45 s |
| `check (windowed)` | 8 min 32 s |
| `check (game)` | 9 min 18 s |
| `check (gles)` | 4 min 7 s |
| `windows (tests)` | 15 min 37 s |
| `windows (render)` | 6 min 3 s |
| `windows (game)` | 7 min 38 s |
| `windows-release` | 12 min 2 s |
| `compositors (weston)` | 12 min 29 s |
| `compositors (sway)` | 11 min 38 s |
| `compositors (kwin)` | 10 min 7 s |
| `compositors (mutter)` | 10 min 37 s |
| `compositors (x11)` | 15 min 9 s |
| Docs' `links` | 21 s |

Every job stays within its limit of 20 minutes. `windows (tests)` is the longest, with 4 min 23 s of
margin; `check (headless)` keeps 5 min 15 s. The part adds five tests of uwui and three of
`slime-app`'s, in files that existed.

## M6d.5d2, the translation in uwui-accesskit

The crate's compiling time, on 2026-11-14, on an AMD Ryzen 7 5800X, a load of 1.4 falling after a
run of `scripts/check.sh`, nothing else compiling: `cargo clean -p uwui-accesskit`, then `cargo
build -p uwui-accesskit` and `cargo test -p uwui-accesskit --no-run`, with the default debug
settings, its dependencies built, three times.

| Build | Time |
|---|---|
| The library | 0.27 to 0.35 s |
| Its test binary | 0.90 to 1.09 s |

What it says: the crate costs about a second of compiling to a change of its own; it adds no crate
to the build, its dependencies already built for `uwui` and `slime-platform`. `slime-app`'s own
compiling time was not measured before and after: its translation left it, about 580 lines and
1,080 of tests.

How long CI's jobs took on `7a42132`, the commit of the closing review's fixes, on 2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 23 s |
| `check (headless)` | 12 min 55 s |
| `check (windowed)` | 8 min 28 s |
| `check (game)` | 8 min 32 s |
| `check (gles)` | 3 min 32 s |
| `windows (tests)` | 12 min 40 s |
| `windows (render)` | 6 min 57 s |
| `windows (game)` | 5 min 46 s |
| `windows-release` | 11 min 50 s |
| `compositors (weston)` | 11 min 18 s |
| `compositors (sway)` | 12 min 37 s |
| `compositors (kwin)` | 14 min 18 s |
| `compositors (mutter)` | 14 min 11 s |
| `compositors (x11)` | 14 min 55 s |
| Docs' `links` | 17 s |

Every job stays within its limit of 20 minutes. `windows (tests)` and `check (headless)` run the
crate's test binary and its doc test, the tests that left `slime-app`'s, which gained two; both
took less than at M6d.5d1, within the runners' own spread. A frame standing still does nothing
new, and the counters of `benches/counters.txt` are unchanged.

## M6d.9a1b3b1, lists

On 2026-11-14, on an AMD Ryzen 7 5800X at rest before each pass (load under 1, no `cargo` nor
`rustc` running), in release builds. Before is `85303f8`, built in a worktree of its own with its
own target directory; after is this milestone's. Passes alternated.

- A page of a thousand buttons of a tree of ten thousand elements, `uwui::agents::answer` to
  `interface/elements` with the role `button`, the median of 21, as `uwui`'s test
  `a_page_of_a_thousand_elements` measures it
  (`cargo test --release -p uwui --features agents --lib a_page_of -- --ignored --nocapture`); before,
  the same test written against the list of then, which walked the whole tree, formatted every
  element's path and counted the rest. Five passes each.

| Measure | Before | After |
|---|---|---|
| a page of a thousand elements, median of 21 | 1.64 to 1.72 ms | 380 to 394 µs |

  A page now walks the elements that it gives and those before them, and formats the paths of
  those that it gives alone.

- A headless run's frames over six seconds after two of warming, while seven connections each keep
  sixteen lists of the world's entities in flight, a page of at most a thousand each, of a world of
  five thousand, and an eighth asks how the frames went, as M6d.9a1b1 measured them
  (`cargo test --release -p slime-app --features development --test channel -- --ignored
  frames_with_agents --nocapture`). Each frame rests 1 ms. Three passes each.

| A frame, with seven agents listing | Before | After |
|---|---|---|
| frames in six seconds | 1,445 to 1,473 | 3,599 to 3,604 |
| median | 4.03 to 4.09 ms | 1.66 to 1.67 ms |
| longest | 5.34 to 5.94 ms | 1.75 to 1.78 ms |

  Each page now takes its share of the frame's start, 0.5 ms parted among the round's pages, past
  a floor of 64 visits, where a list of before walked the whole world: the frame holds its budget,
  the 1 ms of rest and some 0.16 ms more.

Both series ran before the closing review's fixes: a later round's pages then each took a share of
the whole budget again, where they now share what is left of it, and a page resumed by indices
where it now resumes by its elements' places. Neither fix adds work to a page from the list's
start, which the series measure; the frames were not measured again.

How long CI's jobs took on `9ca2f80`, the commit that reads long lists by pages, on 2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 1 s |
| `check (headless)` | 12 min 51 s |
| `check (windowed)` | 9 min 24 s |
| `check (game)` | 11 min 23 s |
| `check (gles)` | 4 min 14 s |
| `windows (tests)` | 15 min 34 s |
| `windows (render)` | 5 min 4 s |
| `windows (game)` | 10 min 38 s |
| `windows-release` | 16 min 9 s |
| `compositors (weston)` | 12 min 18 s |
| `compositors (sway)` | 15 min 11 s |
| `compositors (kwin)` | 14 min 5 s |
| `compositors (mutter)` | 12 min 56 s |
| `compositors (x11)` | 17 min 30 s |
| Docs' `links` | 18 s |

Every job stays within its limit of 20 minutes. `compositors (x11)` is the longest, with 2 min 30 s
of margin: it took 12 min 3 s at M6d.9a1b3a, then 12 min 40 s, 15 min 9 s and 14 min 55 s over
track B's three parts since, and this part adds no test of its own to it. `windows-release` keeps
3 min 51 s. The part adds some 20 tests to `uwui-agent`, `uwui`, `slime-world`,
`slime-channel`, `slime-app` and `slime-mcp`, one of them a run of `slime-app`'s channel.

## M6d.5e1, the lifecycle

Input to present on the GPU, the owner's go, on 2026-11-14, by `scripts/input-to-present.sh --gpu`
on the RX 6900 XT through RADV, its clock on `high`, in a headless sway at 240 Hz: the code before,
`2f83a43`, built apart, and after, the code of `cf476e0`, run in turn, twice each, the machine's load between
1.3 and 1.7, near rest, no other build running. The intervals from an input to the end of the
present of the image after it, each pair the two series:

| Program | Inputs | Median before | Median after | 99th percentile before | 99th percentile after |
|---|---|---|---|---|---|
| The editor, on the yard | apart | 0.68 ms, 0.70 ms | 0.72 ms, 0.66 ms | 13.37 ms, 12.79 ms | 12.45 ms, 13.29 ms |
| The editor, on the yard | in a row | 13.04 ms, 12.84 ms | 12.53 ms, 12.75 ms | 16.56 ms, 16.51 ms | 16.61 ms, 16.52 ms |
| *Hunna Wood* | apart | 10.66 ms, 8.80 ms | 6.67 ms, 8.84 ms | 16.49 ms, 16.33 ms | 16.61 ms, 16.41 ms |
| *Hunna Wood* | in a row | 12.76 ms, 12.96 ms | 12.87 ms, 12.77 ms | 17.76 ms, 16.64 ms | 20.34 ms, 16.57 ms |

What it says: the engine's input reaches its image as before, within the series' noise; the
focus's event and the new holds change nothing on a window that shows. Rest is checked by CI's and
`scripts/check.sh`'s tests of a program at rest
([ADR-0185](adr/0185-rest-checked-in-ci.md)), which pass; the benchmarks' counters are unchanged, a
frame standing still allocating as before. The windowed lifecycle test gains three scenarios of a
surface given up, some 4.5 s of its 13 s on lavapipe.

How long CI's jobs took on `cf476e0`, the commits of the lifecycle, on 2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 42 s |
| `check (headless)` | 17 min 42 s |
| `check (windowed)` | 9 min 2 s |
| `check (game)` | 12 min 48 s |
| `check (gles)` | 3 min 32 s |
| `windows (tests)` | 12 min 25 s |
| `windows (render)` | 7 min 5 s |
| `windows (game)` | 7 min 18 s |
| `windows-release` | 16 min 14 s |
| `compositors (weston)` | 14 min 4 s |
| `compositors (sway)` | 15 min 11 s |
| `compositors (kwin)` | 13 min 59 s |
| `compositors (mutter)` | 10 min 17 s |
| `compositors (x11)` | 12 min 12 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes. `check (headless)` is the longest, with 2 min 18 s
of margin: it took 12 min 51 s at M6d.9a1b3b1 and 17 min 15 s at M6d.5c3b, and this part adds it
eight tests of uwui and slime-app, which take well under a second, and `check (windowed)` three
scenarios of the lifecycle test; the runners'
times vary by minutes from one run to the next. `compositors (x11)`, 17 min 30 s at M6d.9a1b3b1,
took 12 min 12 s.

## M6d.9a1b3b2, the editor's journal

On 2026-11-14, on an AMD Ryzen 7 5800X at rest before the passes (load under 1, no `cargo` nor
`rustc` running), in release builds, the journal on the NVMe disk of `/tmp`. Before is
`4345878`, built in a worktree of its own with its own target directory, one pass; after is this
milestone's final code, two passes.

- A page of the editor's journal read on the editor's thread, as `Session::edit` answers
  `editing/journal`, in journals of some 32 KiB, 1 MiB and 8 MiB whose level's entry holds nearly
  all of it on one line, as `slime-editor`'s test `journal_pages_timed` measures it
  (`cargo test --release -p slime-editor --lib journal_pages_timed -- --ignored --nocapture`):
  the median of 101 reads with the file in the system's cache, and of 21 with the file dropped
  from it before each (GNU `dd iflag=nocache count=0`, once the file is synced). After, also the
  answer counted again as the channel's listener counts it as it sends it, on the same thread
  (`Outgoing::answer`), and the median of 101 pages within a share of 0.5 ms, the frame's start
  for a page alone in its round, with the bytes that it gave. Before, the test written against
  the journal of then, read whole.

| Read, cached / uncached | 32 KiB journal | 1 MiB journal | 8 MiB journal |
|---|---|---|---|
| before: the whole journal | 5.9 / 109 µs | 47.8 / 944 µs | 348 / 5,157 µs |
| after: a page of 32 KiB, from the start | 19.6 / 157 to 158 µs | 17.3 to 17.4 / 198 to 200 µs | 17.8 to 18.9 / 201 µs |
| after: a page of 32 KiB, from the middle | — | 20.9 to 21.1 / 241 to 242 µs | 21.1 to 21.2 / 238 to 242 µs |
| after: a page of 1 MiB, from the start | 18.9 to 19.1 / 158 to 167 µs | 388 / 1,089 to 1,114 µs | 388 to 394 / 1,167 to 1,191 µs |
| after: a page of 1 MiB, from the middle | — | — | 389 to 391 / 1,233 to 1,261 µs |

| After, cached | answer counted again | within 0.5 ms |
|---|---|---|
| a page of 32 KiB, from the middle of 8 MiB | 15.6 µs | 21.7 to 21.9 µs for 32,766 B |
| a page of 1 MiB, from the start of 8 MiB | 0.1 µs | 388 to 390 µs for 97 B |
| a page of 1 MiB, from the middle of 8 MiB | 449 to 460 µs | 392 to 399 µs for 1,048,574 B |

  A page costs some 0.37 ns a byte, its JSON counted by blocks of 64 bytes, against some 0.05 ns
  for the whole file read before: an agent's page of 32 KiB, the MCP server's, takes some 21 µs
  of the frame's start, and some 16 µs more as the listener counts it, where reading a journal of
  8 MiB whole took 0.35 ms, and 5.2 ms from the disk. A page of 1 MiB, the most, takes its share
  of 0.5 ms, then some 0.45 ms more as the listener counts it again, outside that share
  ([`debt.md`](debt.md)). A series of the same day, before the second closing review's fixes,
  which change neither count, gave that second count at about half these figures, 8 to 10 µs and
  0.23 ms, and the pages some 5 % faster; the difference was not explained. Without its share, a
  page of 1 MiB from the disk takes 1.1 to 1.3 ms; within it, it stops once its time has passed,
  past its first read of 4 KiB, before any further read, which was not measured from the disk.
  The first page from the journal's start reads up to its bytes, then steps back to the last
  line's end before the level's line, and gives its first 95 to 97 bytes alone. A first version
  of the page, which counted each character through `Pager::visit`, took some 3.5 ns a byte, a
  second one some 1.1 ns; neither was kept.

How long CI's jobs took on `2dd530f`, the commits that read the editor's journal by pages, on
2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 27 s |
| `check (headless)` | 16 min 55 s |
| `check (windowed)` | 11 min 27 s |
| `check (game)` | 9 min 29 s |
| `check (gles)` | 3 min 12 s |
| `windows (tests)` | 12 min 49 s |
| `windows (render)` | 7 min 42 s |
| `windows (game)` | 6 min 8 s |
| `windows-release` | 16 min 6 s |
| `compositors (weston)` | 14 min 7 s |
| `compositors (sway)` | 11 min 38 s |
| `compositors (kwin)` | 9 min 38 s |
| `compositors (mutter)` | 10 min 15 s |
| `compositors (x11)` | 15 min 9 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes. `check (headless)` is the longest, with 3 min 5 s
of margin: it took 17 min 42 s at M6d.5e1 and 12 min 51 s at M6d.9a1b3b1, and this part adds it
some 15 tests of `slime-editor`, `uwui-agent`, `slime-channel` and `slime-mcp`, one of them
reading a journal of some 18 MiB by pages in about two seconds, and the MCP server's session
test pages of the journal. `windows-release` keeps 3 min 54 s; `compositors (x11)` 4 min 51 s.

## M6d.5e2, each target's size and scale from its host

The editor's and the game's starts, on 2026-11-14, by `scripts/start-times.sh`'s runs on lavapipe
in a headless Weston, warm, 10 runs each: the code before, `2dd530f`, and after, `313e4ed`, built
apart and run in turn, before then after, twice; no game, build nor other measure running, the
load of 6 to 17 that lavapipe's own threads make. The start, to the first image, and the level
drawn whole, each pair the two series:

| Program | Start before | Start after | Level drawn whole before | Level drawn whole after |
|---|---|---|---|---|
| The editor, on the yard | 438.4 ms, 450.5 ms | 449.4 ms, 448.8 ms | 427.6 ms, 440.6 ms | 437.4 ms, 432.0 ms |
| The zone's editor | 320.9 ms, 347.1 ms | 332.1 ms, 326.7 ms | 1445.1 ms, 1462.0 ms | 1472.5 ms, 1467.6 ms |
| *Hunna Wood* | 581.7 ms, 578.6 ms | 575.9 ms, 579.7 ms | 1185.5 ms, 1113.8 ms (zone drawn) | 1230.1 ms, 1123.2 ms (zone drawn) |

What it says: the starts are as before, within the series' noise, which moves a series by up to
26 ms between two runs of the same build. A frame standing still allocates less than before: a
box's scroll bars, which the pointer asks for at each move over stacked roots, are kept without an
allocation, and a frame that draws them holds their primitives at their exact count. The
benchmarks' counters, written again by `--write-counters`:

| Benchmark | Allocations of a frame standing still, before and after | Its bytes, before and after |
|---|---|---|
| `ui.tree.editor` | 31, 28 | 4 565 992, 4 565 512 |
| `ui.tree.list.100k` | 16, 15 | 38 616, 38 456 |
| `devui.world_panel.100k` | 66, 65 | 37 562, 37 402 |
| `editor.hierarchy.100k` | 19, 18 | 72 904, 72 744 |
| `editor.window.entities`, 10k and 100k | 71, 70 | not counted |

The host giving the same size at every frame costs a comparison.

How long CI's jobs took on `83e2e87`, the commits of the targets' sizes, on 2026-11-14:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 7 s |
| `check (headless)` | 12 min 36 s |
| `check (windowed)` | 8 min 44 s |
| `check (game)` | 13 min 32 s |
| `check (gles)` | 3 min 7 s |
| `windows (tests)` | 16 min 3 s |
| `windows (render)` | 7 min 19 s |
| `windows (game)` | 6 min 14 s |
| `windows-release` | 10 min 4 s |
| `compositors (weston)` | 10 min 22 s |
| `compositors (sway)` | 11 min 33 s |
| `compositors (kwin)` | 14 min 27 s |
| `compositors (mutter)` | 13 min 18 s |
| `compositors (x11)` | 14 min 44 s |
| Docs' `links` | 19 s |

## M6d.9a2a, uwui's MCP library

On 2026-11-15, on an AMD Ryzen 7 5800X, the machine at rest before each pass (load under 1, no
`cargo` nor `rustc` running, the other track holding its builds), in release builds: the engine's
answer through its MCP server, as `slime-mcp`'s measure `answer` takes it
(`cargo test --release -p slime-mcp --test answer -- <cooked examples>`), the `editor` example's
window on a copy of the yard in a headless Weston, drawn with lavapipe. Each call is timed from the
line that the agent writes to the line that it reads: the median and the slowest of 21, after three
to warm up. Before is `60c6634`, the server's own tools of the interface, built in a worktree of
its own; after is M6d.9a2a's working tree, those tools through `uwui-mcp`. Five passes each,
alternated; the median of the five passes' medians.

| Call | Before | After |
|---|---|---|
| `game_state` | 16.71 ms | 16.72 ms |
| `find_elements`, the editor's whole interface, 12.4 kB of text | 17.46 ms | 17.47 ms |
| `editor_journal`, its first page, 1.3 kB of text | 15.81 ms | 15.82 ms |
| the slowest of 21, across the calls and the passes | 15.9 to 20.8 ms | 15.9 to 20.2 ms |

The third pass after saw the load rise to 1.3 while it ran, and is marked disturbed: its medians,
16.15, 18.19 and 15.17 ms, stray from the others' by up to 0.7 ms; without it, the medians are the
same to 0.01 ms. A call waits for the editor's next frame, which the compositor paces at 60 Hz: the
floor of some 16.7 ms is one frame, and hides what the library adds, under 0.05 ms. The texts after
are two bytes longer, the level's path in the measure's own directory. The channel's own answer,
without a frame, is [M6d.9a1a's](#m6d9a1a-the-development-channel-on-uwuis-core-for-agents)
figure. The lowest machine supported is not measured.

GitHub's hosted runners, on 2026-11-15, each run green, on `35c6ac6`:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 23 s |
| `check (headless)` | 12 min 19 s |
| `check (windowed)` | 8 min 56 s |
| `check (game)` | 12 min 56 s |
| `check (gles)` | 3 min 29 s |
| `windows (tests)` | 15 min 52 s |
| `windows (render)` | 7 min 8 s |
| `windows (game)` | 7 min 10 s |
| `windows-release` | 16 min 18 s |
| `compositors (weston)` | 11 min 37 s |
| `compositors (sway)` | 11 min 22 s |
| `compositors (kwin)` | 10 min 15 s |
| `compositors (mutter)` | 12 min 3 s |
| `compositors (x11)` | 10 min 59 s |
| Docs' `links` | 19 s |

Every job stays within its limit of 20 minutes; `windows-release`, the longest, has 3 min 42 s of
margin. `check (lint)` took 2 min 16 s more than on `83e2e87`, with the new crate linted on Linux and
Windows.

## M6d.7a1, the host's core and its Wayland window

uwui's desktop host is checked, not timed, at this part: its own cost above the blank window is
M6d.7a2's measure. Its example's rest is checked in the series' job: none of its threads wakes in
10 s after its start, nor after the pointer's hover on its button ends, in Weston, sway, KWin and
Mutter ([`compositors.md`](compositors.md)).

GitHub's hosted runners, on 2026-11-15, each run green, on `5272440`, against `35c6ac6` before it
([M6d.9a2a](#m6d9a2a-uwuis-mcp-library)):

| Job | Time | Before |
|---|---|---|
| `check (lint)` | 10 min 38 s | 10 min 23 s |
| `check (headless)` | 14 min 18 s | 12 min 19 s |
| `check (windowed)` | 12 min 54 s | 8 min 56 s |
| `check (game)` | 10 min 25 s | 12 min 56 s |
| `check (gles)` | 3 min 39 s | 3 min 29 s |
| `windows (tests)` | 16 min 19 s | 15 min 52 s |
| `windows (render)` | 5 min 10 s | 7 min 8 s |
| `windows (game)` | 7 min 41 s | 7 min 10 s |
| `windows-release` | 16 min 7 s | 16 min 18 s |
| `compositors (weston)` | 11 min 45 s | 11 min 37 s |
| `compositors (sway)` | 17 min 27 s | 11 min 22 s |
| `compositors (kwin)` | 13 min 3 s | 10 min 15 s |
| `compositors (mutter)` | 15 min 49 s | 12 min 3 s |
| `compositors (x11)` | 11 min 39 s | 10 min 59 s |
| Docs' `links` | 18 s | 19 s |

Every job stays within its limit of 20 minutes; `compositors (sway)`, the longest, has 2 min 33 s
of margin. Most of the growth is the runners': in sway, the builds that this milestone does not
change took 47 % longer than before (3 min 55 s then 5 min 45 s for the editor's, the same in
proportion for the others), and in `check (windowed)` 30 % longer. What the host adds: in each
compositor's job, the example built, some 70 s on that runner, its test built, 3 s, and its run,
25 s with input, 12 s without; in `check (windowed)`, its test built with the features of its
package alone, 66 s, and its run, 12 s. A job near its limit can build the host's test with the
others' in one invocation, which shares their dependencies.

## M6d.9a2b1, the engine's families on uwui's MCP library

On 2026-11-15, on an AMD Ryzen 7 5800X, in release builds, two measures of `slime-mcp`'s measure
`answer` (`crates/slime-mcp/tests/answer.rs`, its commands in [`CONTRIBUTING.md`](../CONTRIBUTING.md#commands)).
Before is the server alone built at `60c6634`, before M6d.9a2a, in a worktree of its own, named by
`SLIME_MCP_SERVER`; after is M6d.9a2b1's working tree. Both drive the same programs, built after; the review's corrections, made after the series, leave
the paths timed unchanged.
Five passes each, before and after alternated, each started once the load was under 1 with no
`cargo` nor `rustc` running; the median of the five passes' medians.

What the server and the development channel add, the call answered at once by a program of the
tests' own on the channel's listener (`--at-once`), with no frame to wait for: each a median and the
slowest of 201, after 21 to warm up.

| Call | Before | After |
|---|---|---|
| `read_report`, 36 bytes of text | 0.200 ms | 0.124 ms |
| `list_entities`, a page of 100 entities, 2.7 kB of text | 0.307 ms | 0.225 ms |
| the slowest of 201, across the calls and the passes | 0.253 to 0.454 ms | 0.160 to 0.379 ms |

The engine's answer, the `editor` example's window on a copy of the yard in a headless compositor,
drawn with lavapipe, as at [M6d.9a2a](#m6d9a2a-uwuis-mcp-library): each a median and the slowest
of 21, after three.

| Call | Before | After |
|---|---|---|
| `game_state` | 16.70 ms | 16.71 ms |
| `find_elements`, the editor's whole interface, 12.4 kB of text | 17.37 ms | 17.47 ms |
| `editor_journal`, its first page, 1.3 kB of text | 15.93 ms | 15.83 ms |
| the slowest of 21, across the calls and the passes | 15.99 to 21.76 ms | 15.88 to 22.70 ms |

The calls through uwui's MCP library take some 0.08 ms less than the server's own path before it;
why was not studied. Against the editor's window, a call waits for its next frame, which the
compositor paces at 60 Hz: the floor of some 16.7 ms is one frame. The calls are taken in turn, so
that one call's time moves the next one's place in the frame: the gaps of 0.1 ms there, one up and
one down, are that phase, not the library, whose cost the first table gives. The owner's other
programs held the load near 1 throughout: the second pass's run of the window after, and the
fifth pass's two runs of the window, saw the load rise to 1.8 to 2.1 while they ran, and are marked
disturbed; their medians are within 0.03 ms of the others'. The lowest machine supported is not
measured.

GitHub's hosted runners, on 2026-11-15, each run green, on `2a9eaf2`:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 58 s |
| `check (headless)` | 14 min 39 s |
| `check (windowed)` | 12 min 45 s |
| `check (game)` | 12 min 49 s |
| `check (gles)` | 3 min 25 s |
| `windows (tests)` | 13 min 19 s |
| `windows (render)` | 6 min 0 s |
| `windows (game)` | 5 min 57 s |
| `windows-release` | 12 min 3 s |
| `compositors (weston)` | 11 min 39 s |
| `compositors (sway)` | 11 min 46 s |
| `compositors (kwin)` | 13 min 38 s |
| `compositors (mutter)` | 12 min 0 s |
| `compositors (x11)` | 12 min 18 s |
| Docs' `links`, on `4e02479` | 19 s |

Every job stays within its limit of 20 minutes; `check (headless)`, the longest, has 5 min 21 s of
margin.

## M6d.7a2a, Wayland's input and window in uwui's desktop host

uwui's desktop host is checked, not timed, at this part: its own cost above the blank window is
M6d.7a2c's measure. In the series' job, its example takes the keys typed into its field in sway,
KWin and Mutter, sets its cursor by shape, draws at 1.5 on an output at 1.5 (at 2 in Weston), and
rests ([`compositors.md`](compositors.md)).

GitHub's hosted runners, on 2026-11-17, each run green, on `b1bd343`, against the runs before it:
CI's on `beb5dedc`, the series' on `0718fff7`:

| Job | Time | Before |
|---|---|---|
| `check (lint)` | 11 min 11 s | 8 min 40 s |
| `check (headless)` | 13 min 6 s | 13 min 12 s |
| `check (windowed)` | 8 min 39 s | 10 min 3 s |
| `check (game)` | 9 min 14 s | 10 min 29 s |
| `check (gles)` | 3 min 26 s | 3 min 33 s |
| `windows (tests)` | 13 min 13 s | 11 min 20 s |
| `windows (render)` | 6 min 21 s | 6 min 27 s |
| `windows (game)` | 6 min 57 s | 6 min 5 s |
| `windows-release` | 9 min 41 s | 11 min 59 s |
| `compositors (weston)` | 16 min 24 s | 13 min 49 s |
| `compositors (sway)` | 14 min 42 s | 14 min 59 s |
| `compositors (kwin)` | 12 min 14 s | 19 min 12 s |
| `compositors (mutter)` | 16 min 4 s | 14 min 48 s |
| `compositors (x11)` | 12 min 25 s | 19 min 47 s |
| Docs' `links` | 20 s | 21 s |

Every job stays within its limit of 20 minutes; `compositors (weston)`, the longest, has 3 min 36 s
of margin. The runners' own spread is larger than what the host adds: the same series took
19 min 47 s under X11 before, where the host does not run, and 12 min 25 s now. What this part adds
in each compositor's job: the host's second test, run once on the output at another scale, some
2 s, and in sway, KWin and Mutter the field typed into, some 10 s more of the first test's rest.

## M6d.9a2b2, the server's game off its lock

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-17. The CI workflow on `e3ba654`,
which holds the milestone's `feeb792` and a diagnostic of a test of `slime-channel`; the
compositors' workflow on `feeb792`, the last commit that it runs on.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 54 s |
| `check (headless)` | 13 min 17 s |
| `check (windowed)` | 7 min 53 s, failed on uwui's host's test of rest |
| `check (game)` | 9 min 31 s |
| `check (gles)` | 3 min 19 s |
| `windows (tests)` | 13 min 4 s |
| `windows (render)` | 5 min 1 s |
| `windows (game)` | 6 min 47 s |
| `windows-release` | 13 min 52 s |
| `compositors (weston)` | 12 min 47 s |
| `compositors (sway)` | 13 min 31 s |
| `compositors (kwin)` | 16 min 17 s |
| `compositors (mutter)` | 16 min 24 s |
| `compositors (x11)` | 12 min 4 s |

Every job stays within its limit of 20 minutes; `compositors (mutter)`, the longest, has 3 min 36 s
of margin. On `feeb792`, `check (headless)` took 17 min 47 s, with 2 min 13 s of margin: the jobs'
times vary by minutes from one run to the next. `slime-mcp`'s tests of the server's game, which
`cargo test` runs in each job of tests, take some 0.4 s on the owner's AMD Ryzen 7 5800X.

## V1, uwui's documents versioned

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-17, on `e1667667`, which holds
the milestone. The compositors' workflow did not run: V1 changes none of the files that it
watches.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 58 s |
| `check (headless)` | 12 min 36 s |
| `check (windowed)` | 10 min 4 s |
| `check (game)` | 9 min 37 s |
| `check (gles)` | 4 min 16 s |
| `windows (tests)` | 16 min 50 s |
| `windows (render)` | 7 min 23 s |
| `windows (game)` | 5 min 51 s |
| `windows-release` | 16 min 30 s |

Every job stays within its limit of 20 minutes; `windows (tests)`, the longest, has 3 min 10 s of
margin. Reading the editor's default layout allocates once fewer, 49 times
([`benches/counters.txt`](../benches/counters.txt)): its node `version` is read without a list
of its entries. The look's documents and the editor's tables of shortcuts, each now starting with
`version 1`, allocate as before.

## M6d.7a2b1, the seam and the pointers in uwui's desktop host

uwui's desktop host is checked, not timed, at this part: it stands on its platform layer,
`uwui-windowing`, and its example rests, takes its keys and draws at its scale in the series as at
M6d.7a2a ([`compositors.md`](compositors.md)). The GPU's clock: `high`.

GitHub's hosted runners, on 2026-11-18, each run green, on `7b279c4a`, against M6d.7a2a's:

| Job | Time | Before |
|---|---|---|
| `check (lint)` | 8 min 32 s | 11 min 11 s |
| `check (headless)` | 16 min 12 s | 13 min 6 s |
| `check (windowed)` | 10 min 25 s | 8 min 39 s |
| `check (game)` | 9 min 37 s | 9 min 14 s |
| `check (gles)` | 3 min 13 s | 3 min 26 s |
| `windows (tests)` | 16 min 24 s | 13 min 13 s |
| `windows (render)` | 5 min 52 s | 6 min 21 s |
| `windows (game)` | 7 min 41 s | 6 min 57 s |
| `windows-release` | 16 min 17 s | 9 min 41 s |
| `compositors (weston)` | 11 min 51 s | 16 min 24 s |
| `compositors (sway)` | 13 min 14 s | 14 min 42 s |
| `compositors (kwin)` | 13 min 7 s | 12 min 14 s |
| `compositors (mutter)` | 12 min 14 s | 16 min 4 s |
| `compositors (x11)` | 12 min 29 s | 12 min 25 s |
| Docs' `links` | 22 s | 20 s |

Every job stays within its limit of 20 minutes; `windows (tests)`, the longest, has 3 min 36 s of
margin. `windows-release` took 6 min 36 s more and `check (headless)` 3 min 6 s more, where this
part adds two small crates and moves code; the runners' spread, seen at M6d.7a2a under X11, is as
large, and one run cannot tell them apart. Followed at the next part's run.

## S1a, safe files

What syncing a file's directory adds to a write whole, which `slime_files::write` now does after
its rename: `write` beside the same write without the directory's sync, alternated, 300 writes of
4 KiB and 100 of 1 MiB. Run by `TMPDIR=<a folder on the disk> cargo test --release -p slime-files
write_timed -- --ignored --nocapture`, on the development machine's NVMe disk, btrfs, on
2026-11-18. **Disturbed:** other sessions built and ran meanwhile, a load average of 30; to
measure again at rest.

| Write | Without the directory synced, median (p90) | With it, median (p90) |
|---|---|---|
| 4 KiB, a save, a level, a layout | 0.99 ms (3.4 ms) | 3.4 ms (4.7 ms) |
| 1 MiB, a cooked texture | 5.3 ms (7.0 ms) | 7.5 ms (9.5 ms) |

The sync adds about 2.2 to 2.4 ms a file; a first run of the same system calls from Python, as
disturbed, gave 2.6 to 2.9 ms. A fresh cook of *Hunna Wood*'s zone writes 176 files: about half a
second more, beside its minutes. Writes made on a frame's thread pay it: [`debt.md`](debt.md).

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-18, on `bec753e9`, which holds
the milestone. Its new key cooked *Hunna Wood*'s zone again in `check (game)`, `windows (game)` and
`windows-release`, and in the compositors' jobs.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 6 s |
| `check (headless)` | 14 min 31 s |
| `check (windowed)` | 11 min 40 s |
| `check (game)` | 11 min 36 s |
| `check (gles)` | 3 min 12 s |
| `windows (tests)` | 11 min 3 s |
| `windows (render)` | 6 min 20 s |
| `windows (game)` | 11 min 2 s |
| `windows-release` | 15 min 11 s |
| `compositors (weston)` | 15 min 16 s |
| `compositors (sway)` | 15 min 12 s |
| `compositors (kwin)` | 15 min 25 s |
| `compositors (mutter)` | 14 min 20 s |
| `compositors (x11)` | 16 min 18 s |

Every job stays within its limit of 20 minutes; `compositors (x11)`, the longest, has 3 min 42 s of
margin. On Windows, `slime-files`' tests open and sync a directory, and eight threads that write
one file at once each write it whole.

## S1b, the editor's journal

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-18, on `55bda8e7`, which holds the
milestone. The compositors' jobs did not run: no file that they watch changed.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 52 s |
| `check (headless)` | 14 min 46 s |
| `check (windowed)` | 10 min 11 s |
| `check (game)` | 9 min 28 s |
| `check (gles)` | 3 min 15 s |
| `windows (tests)` | 16 min 24 s |
| `windows (render)` | 5 min 56 s |
| `windows (game)` | 5 min 4 s |
| `windows-release` | 16 min 34 s |

Every job stays within its limit of 20 minutes; `windows-release`, the longest, has 3 min 26 s of
margin. `windows (tests)` took 5 min 21 s more than at S1a, though the change adds
a few tests of the editor alone; its cause is not looked into, and the next milestones' runs tell
whether it holds.

## M6d.7a2b2, a lost device and a lost surface in uwui's desktop host

How long uwui's desktop host takes to draw again after a loss asked on purpose: from the command
written on the `application` example's input to a new swap chain's image attached to its surface,
read in its protocol's log every 50 ms. Run by the `rest` test
`the_application_draws_again_after_its_device_and_its_surface_are_lost`, five times, in a headless
Weston 16 on lavapipe, on the owner's AMD Ryzen 7 5800X, on 2026-11-18, the machine quiet, a load
average of 0.6 to 2.2, on `5c00110a` with the fixes of its closing review.

| Loss | Drawn again after, five runs |
|---|---|
| The device, lost in a frame's draw, replaced at once | 51 ms each, the first read |
| The surface, made again a second later (ADR-0264) | 1,012 to 1,014 ms |

A device's time is a new adapter and device, through the same instance, the surface, the
renderer and its first frame, on the processor: below the reads' 50 ms. The surface's is its
wait of one second, then a new swap chain and a frame. Before the review's fixes, with the other
sessions' load at 19 to 33, the device took 51 to 801 ms and the surface 1,055 to 1,222 ms. The
four `rest` tests took 31 s in Weston, within `scripts/check.sh windowed`'s 120 s.

GitHub's hosted runners, on 2026-11-18, each run green, on `9ca50783`, which holds the milestone:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 28 s |
| `check (headless)` | 13 min 1 s |
| `check (windowed)` | 10 min 29 s |
| `check (game)` | 9 min 12 s |
| `check (gles)` | 5 min 10 s |
| `windows (tests)` | 11 min 15 s |
| `windows (render)` | 5 min 6 s |
| `windows (game)` | 6 min 29 s |
| `windows-release` | 15 min 18 s |
| `compositors (weston)` | 16 min 36 s |
| `compositors (sway)` | 12 min 53 s |
| `compositors (kwin)` | 12 min 20 s |
| `compositors (mutter)` | 17 min 24 s |
| `compositors (x11)` | 12 min 11 s |
| Docs' `links` | 19 s |

Every job stays within its limit of 20 minutes; `compositors (mutter)`, the longest, has 2 min 36 s
of margin. Each compositor's job runs the new test once, some 17 s; the series found the
application drawn again after both losses in Weston, sway, KWin and Mutter.

## S1c, saves migrated and a panic's end

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-18, on `56548f9d`, which holds the
milestone. The compositors' jobs ran, since `slime-app` changed.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 19 s |
| `check (headless)` | 17 min 8 s |
| `check (windowed)` | 10 min 20 s |
| `check (game)` | 15 min 56 s |
| `check (gles)` | 3 min 9 s |
| `windows (tests)` | 11 min 5 s |
| `windows (render)` | 7 min 19 s |
| `windows (game)` | 11 min 2 s |
| `windows-release` | 11 min 56 s |
| `compositors (weston)` | 13 min 50 s |
| `compositors (mutter)` | 14 min 58 s |
| `compositors (sway)` | 15 min 39 s |
| `compositors (x11)` | 18 min 56 s |
| `compositors (kwin)` | 19 min 48 s |

Every job stays within its limit of 20 minutes, but `compositors (kwin)` has 12 s of margin, and
`compositors (x11)` 1 min 4 s. `compositors (kwin)` took 7 min 28 s more than on `9ca50783`: the
milestone changed `slime-world` and `slime-serialize`, which the cooked zone's key holds, so the
zone was cooked again, about 3 min, and its build started colder, 6 min to the first binary. A run
whose cooker's crates do not change takes neither; the next runs tell whether the margin comes
back.

## M6d.7a2b3, crashes and panics in uwui's desktop host

What a run's crash directory costs uwui's desktop host
([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)):
its start, the facts that a report would hold read, the system's name among them, then
`Crashes::start_in`, its markers scanned and its own made; its clean end, the tally read, written
beside, synced and renamed, the marker removed. Timed by a test thrown away after, 50 starts and
ends in a row in a directory under `/tmp`, on the same NVMe disk as the user's state directory,
built in release, on the owner's AMD Ryzen 7 5800X, on 2026-11-18, a load average of 1.2, on
`694538ad` with the milestone's changes and its closing review's fixes.

| Step | Median | Slowest of 50 |
|---|---|---|
| The start, no run found that did not end | 0.07 ms | 0.13 ms |
| A clean end: the tally synced, the marker removed | 0.56 ms | 0.69 ms |

A start syncs nothing unless it finds a run that did not end, whose count it then writes; the
end's time is the disk's sync, once the window has closed. A first measure, before the review's
fixes, saw one end take 7.6 ms. The seven `rest` tests took 31.9 s in a headless Weston on
lavapipe, within `scripts/check.sh windowed`'s 120 s: the three new ones, panics in the step, the
start and the stop, a run killed, and a window kept open, 1.4 s together.

GitHub's hosted runners, on 2026-11-18, each run green, on `fcf6ad2c`, which holds the milestone;
`c0ab080c` before it failed `windows (tests)` alone, a test of the report reading its panic's file
with `/` where Windows writes `\`:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 53 s |
| `check (headless)` | 12 min 37 s |
| `check (windowed)` | 13 min 25 s |
| `check (game)` | 12 min 48 s |
| `check (gles)` | 3 min 14 s |
| `windows (tests)` | 13 min 15 s |
| `windows (render)` | 6 min 31 s |
| `windows (game)` | 7 min 46 s |
| `windows-release` | 10 min 43 s |
| `compositors (weston)` | 13 min 39 s |
| `compositors (sway)` | 18 min 44 s |
| `compositors (kwin)` | 17 min 2 s |
| `compositors (mutter)` | 12 min 15 s |
| `compositors (x11)` | 11 min 39 s |
| Docs' `links`, on `c0ab080c` | 21 s |

Every job stays within its limit of 20 minutes; `compositors (sway)`, the longest, has 1 min 16 s
of margin. `windows (tests)` runs the crash directory's unit tests on Windows: a marker named
through the handle that holds its lock, there too.

## R1, Rust 1.100

The workspace's build and tests on Rust 1.99.0, at `702ef958`, beside Rust 1.100.0, at `41bf2126`,
which holds the milestone ([R1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#r1--rust-1100)). Each run archived its commit into a
directory of its own and built it in that commit's own development shell, from an empty target
directory, with the default debug settings: `cargo build --workspace --locked`, then
`cargo test --workspace --locked --no-run`, then the tests run, `cargo test --workspace --locked`,
on lavapipe, as `scripts/measure.sh` takes its first figures. Two runs of each toolchain, in turn,
on the owner's AMD Ryzen 7 5800X, 16 logical CPUs, an NVMe disk, on 2026-11-18. The machine was not
at rest: another project's checks ran for part of the time, and the one-minute load average, taken
every 30 s, went from 4.5 to 28, 14.8 at the median, these builds' own included. The figures
compare the two toolchains, run in turn under the same load, not the engine against its budgets.

| Step | 1.99.0 | 1.100.0 |
|---|---|---|
| The workspace from nothing | 80.1 s, 67.1 s | 71.1 s, 71.1 s |
| Then its tests' build | 108.9 s, 95.3 s | 100.4 s, 96.2 s |
| Then the tests' run | 133.2 s, 135.5 s | 135.7 s, 122.6 s |
| The target directory after | 30.34 GB | 30.20 GB |

No step moves beyond the gap between two runs of one toolchain: Rust 1.100 builds and tests the
workspace as fast as 1.99. Cargo's new build directory takes 0.5 % less disk.

GitHub's hosted runners, on 2026-11-18, each run green, on `41bf2126`, beside `fcf6ad2c`, the last
run on 1.99:

| Job | 1.99.0 | 1.100.0 |
|---|---|---|
| `check (lint)` | 7 min 53 s | 9 min 5 s |
| `check (headless)` | 12 min 37 s | 13 min 6 s |
| `check (windowed)` | 13 min 25 s | 10 min 30 s |
| `check (game)` | 12 min 48 s | 11 min 41 s |
| `check (gles)` | 3 min 14 s | 3 min 42 s |
| `windows (tests)` | 13 min 15 s | 13 min 3 s |
| `windows (render)` | 6 min 31 s | 7 min 35 s |
| `windows (game)` | 7 min 46 s | 10 min 48 s |
| `windows-release` | 10 min 43 s | 12 min 20 s |
| `compositors (weston)` | 13 min 39 s | 18 min 59 s |
| `compositors (sway)` | 18 min 44 s | 15 min 49 s |
| `compositors (kwin)` | 17 min 2 s | 14 min 48 s |
| `compositors (mutter)` | 12 min 15 s | 14 min 12 s |
| `compositors (x11)` | 11 min 39 s | 14 min 51 s |

Every job stays within its limit of 20 minutes; `compositors (weston)`, the longest, has 1 min 1 s
of margin. The cooked zone's key holds `rust-toolchain.toml` (`scripts/cooked-zone-key.sh`): the
jobs that read the zone cooked it again, 4 min 31 s in `windows (game)`, which explains its 3 min
more, and part of the compositors'. The Windows jobs now build their tests in the step that puts
DXC beside them, 5 min 29 s in `windows (game)`, time that their tests' step no longer takes. The
next runs, the zone cooked, tell what the toolchain itself costs.

## M6d.7a2c1, uwui's desktop host measured

uwui's desktop host's own cost, what its example `application` adds above a blank window on the
host's platform layer, beside the same blank window on winit
([ADR-0307](adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)),
measured by `scripts/host-cost.py` in one headless sway 1.12 at 1920 × 1080 and 240 Hz, built in
release, on the owner's AMD Ryzen 7 5800X and RX 6900 XT, on 2026-11-18, on the milestone's code
with its closing review's fixes, the machine at rest: other programs used about 0.1 of a core and
none of the GPU meanwhile. Starts are the median of 10 after one that warms the caches, from the
launch to the end of the first image's present. Input to present runs from the moment the tool
sends a notch of the wheel to the end of the present of the first image that took it: 100 notches
100 ms apart, then 1,000 at 180 a second. It ends at the present, not at the screen: the
compositor and the display are not measured.

On the GPU, through sway's GL renderer and RADV:

| Measure | Blank, uwui's layer | Blank, winit | `application` | The host's own cost |
|---|---|---|---|---|
| Start, median (min–max) | 46.5 ms (45.1–49.6) | 45.9 ms (43.3–47.3) | 49.8 ms (48.4–50.1) | +3.3 ms |
| Memory, Pss / Rss / peak | 32.4 / 56.2 / 65.1 MB | 34.0 / 57.7 / 66.7 MB | 39.9 / 63.8 / 68.6 MB | +7.4 MB Pss |
| Video memory | 51.7 MB | 51.7 MB | 54.3 MB | +2.6 MB |
| Binary, built / stripped | 7.2 / 5.1 MB | 10.1 / 6.9 MB | 17.9 / 14.4 MB | +9.3 MB stripped |
| At rest over 10 s: frames, wake-ups a second, share of a core | 0, 0.0, 0.00 % | 0, 0.0, 0.00 % | 0, 0.0, 0.00 % | none |
| Input to present, apart: median / 99th / longest | 0.44 / 0.51 / 0.55 ms | 0.46 / 0.55 / 0.57 ms | 0.79 / 0.92 / 0.96 ms | +0.40 ms at the 99th |
| Input to present, in a row: median / 99th / longest | 0.20 / 0.28 / 0.58 ms | 0.20 / 0.32 / 0.45 ms | 0.36 / 0.46 / 0.85 ms | +0.18 ms at the 99th |
| A frame's work, start to present: median / 99th | 0.15 / 0.32 ms | 0.15 / 0.31 ms | 0.28 / 0.62 ms | +0.13 ms |

On lavapipe, which draws on the processor, its memory counted in the process's:

| Measure | Blank, uwui's layer | Blank, winit | `application` | The host's own cost |
|---|---|---|---|---|
| Start, median (min–max) | 31.6 ms (30.8–33.2) | 32.6 ms (30.7–33.8) | 44.3 ms (43.2–47.4) | +12.7 ms |
| Memory, Pss / Rss / peak | 75.3 / 79.7 / 79.7 MB | 76.5 / 80.9 / 80.9 MB | 105.8 / 110.3 / 110.3 MB | +30.5 MB Pss |
| At rest over 10 s | 0 frames, 0 wake-ups | 0 frames, 0 wake-ups | 0 frames, 0 wake-ups | none |
| Input to present, apart: median / 99th / longest | 0.95 / 1.35 / 4.13 ms | 0.96 / 3.93 / 3.99 ms | 8.14 / 10.57 / 11.06 ms | +9.22 ms at the 99th |
| Input to present, in a row: median / 99th / longest | 0.65 / 0.94 / 1.30 ms | 0.64 / 0.76 / 1.56 ms | 12.39 / 15.42 / 16.60 ms (722 images) | +14.47 ms at the 99th |
| A frame's work, start to present: median / 99th | 0.61 / 1.09 ms | 0.59 / 1.00 ms | 7.63 / 8.72 ms | +7.03 ms |

The two blank windows match within the runs' spread, at their start, memory and input to present;
uwui's layer's binary is 1.8 MB smaller stripped. On the GPU the
example stays under 1 ms from input to present, within the editor's budget of 4.17 ms; on
lavapipe its frame's work, 7.6 ms, makes inputs in a row wait behind the frame being drawn. These
figures are M6d.7a2c2's starting point, before its frames are drawn just in time.

GitHub's hosted runners, on 2026-11-18, each run green, on `b44f5f31`, which holds the milestone:

| Job | Time |
|---|---|
| `check (lint)` | 10 min 45 s |
| `check (headless)` | 13 min 5 s |
| `check (windowed)` | 10 min 16 s |
| `check (game)` | 9 min 20 s |
| `check (gles)` | 4 min 16 s |
| `windows (tests)` | 16 min 57 s |
| `windows (render)` | 7 min 7 s |
| `windows (game)` | 5 min 50 s |
| `windows-release` | 16 min 30 s |
| `compositors (weston)` | 11 min 38 s |
| `compositors (sway)` | 15 min 39 s |
| `compositors (kwin)` | 12 min 18 s |
| `compositors (mutter)` | 12 min 4 s |
| `compositors (x11)` | 13 min 45 s |
| Docs' `links` | 20 s |

Every job stays within its limit of 20 minutes; `windows (tests)`, the longest, has 3 min 3 s of
margin. The eight `rest` tests take 33 s in a headless Weston on lavapipe, within
`scripts/check.sh windowed`'s 120 s.

## M6d.9a2c1, each family described

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-18, on `79f9faf6`, which holds the
milestone's `195eca22`; the compositors' workflow does not run on these crates.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 58 s |
| `check (headless)` | 12 min 32 s |
| `check (windowed)` | 10 min 35 s |
| `check (game)` | 9 min 6 s |
| `check (gles)` | 3 min 14 s |
| `windows (tests)` | 13 min 21 s |
| `windows (render)` | 7 min 8 s |
| `windows (game)` | 7 min 29 s |
| `windows-release` | 17 min 0 s |

Every job stays within its limit of 20 minutes. `check (lint)` now checks out the whole history,
for the check of the families' kept copies: its checkout took 4 s, the check itself under a
second. `windows-release`, the longest, has 3 min of margin: its build of the examples and the
game took 10 min 32 s, against 10 min 43 s to 13 min 52 s for the whole job on the runs before. No
cache holds its build, which builds every crate each run, and the milestone adds only a few lines
to what a program compiles, the rest being tests: the gap is taken for the runner's; the next runs
tell.

## M6d.9a2c2, the journal that waits

From a step to the answer of a tool that waits for the journal's next entry, as `slime-mcp`'s
measure `answer` takes it (`cargo test --release -p slime-mcp --test answer -- <cooked examples>`):
the `editor` example's window on a copy of the yard in a headless Weston, drawn with lavapipe;
`editor_journal` waits from the journal's end, the editor holds the request for 300 ms, then
`edit` makes a step, timed from the line that the agent writes for the step to the line that it
reads for the wait. The median and the slowest of 21, after three to warm up. On 2026-11-18, on
an AMD Ryzen 7 5800X, in release builds, **disturbed**: another project's builds and tests held
the machine's load between 13 and 20 throughout (between 17 and 21 at the start of each pass).
Three passes of each, alternated: the waits answered at the frame's end, after it is drawn, as
first built, and once the simulation ran, before it is drawn, as kept
([ADR-0310](adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)).

| Pass | At the frame's end: median, slowest | Once the simulation ran: median, slowest | `game_state`'s median, in each run |
|---|---|---|---|
| 1 | 305.2 ms, 1077.0 ms | 0.66 ms, 0.83 ms | 16.8 ms, 20.9 ms |
| 2 | 186.3 ms, 564.5 ms | 0.63 ms, 5.58 ms | 18.5 ms, 16.8 ms |
| 3 | 78.4 ms, 169.1 ms | 0.61 ms, 0.86 ms | 16.8 ms, 19.0 ms |

Answered at the frame's end, a wait waited for the frame's drawing, which lavapipe does on the
processor, its time growing with the load. Answered once the simulation ran, the step, which wakes
the editor at rest, and the wait's answer leave within the frame's start: under a millisecond,
under the floor of a call that `game_state` takes, which comes while the editor draws the frame
that the measure's last call asked for. A fourth run, which checks that the page answered holds the
step, gave 0.69 ms. To measure again at rest ([`debt.md`](debt.md)).

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-18, on `40d9ae07`, the milestone's
commit.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 6 s |
| `check (headless)` | 13 min 22 s |
| `check (windowed)` | 13 min 22 s |
| `check (game)` | 8 min 49 s |
| `check (gles)` | 9 min 5 s |
| `windows (tests)` | 13 min 19 s |
| `windows (render)` | 6 min 0 s |
| `windows (game)` | 7 min 36 s |
| `windows-release` | 10 min 46 s |

Every job stays within its limit of 20 minutes. `windows-release` is back to its range before
M6d.9a2c1's 17 min 0 s, which supports taking that run as the runner's. `check (windowed)` and
`check (headless)` grew by under 3 minutes, the session tests' waits among them; `check (gles)`
by almost 6, where this milestone touches nothing that it builds alone: the next runs tell.

## M6d.7a2c2, frames drawn just in time

uwui's desktop host drawing its frames just in time, before and after
([ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)),
measured by `scripts/host-cost.py` as at [M6d.7a2c1](#m6d7a2c1-uwuis-desktop-host-measured), in one
headless sway 1.12 at 1920 × 1080 and 240 Hz, built in release, on the owner's AMD Ryzen 7 5800X and
RX 6900 XT, on 2026-11-18. The tool now also gives inputs in motion, 1,000 notches at 400 a second,
more than the display's refreshes, so that frames run without a rest; and input to shown, to when
the image showed as `wp_presentation` tells it, which winit's program does not tell.

- *Before*: the milestone's code with the presentations read and the time predicted, its frames
  still started on the signal, from a commit that the milestone's history no longer holds. Other
  programs, the owner's browser and another session's tests, used 0.5 to 1.7 cores meanwhile, which
  the tool marked as disturbed for each program on the GPU; and a frame's work then ran from the
  frame's start, not its turn's.
- *After*: `7c6c3849`, the milestone with its closing review's fixes, on a clean tree, the machine at
  rest: other programs used 0.04 to 0.10 of a core and none of the GPU, but during the blank window
  on winit on the GPU, where the tool counted 180 cores, more than the machine has: a process that
  ended then, its whole time counted at once; that column's figures match the other runs'.

A headless sway tells no period with its presentations: the host measures it there from the frame
callbacks' gaps ([`compositors.md`](compositors.md)). It composes a late image when it comes, not
at the next refresh as a display does: no frame missed here proves little of a display
([`debt.md`](debt.md)).

The host's example `application` on the GPU, before and after:

| Input | To present, before | To present, after | To shown, before | To shown, after |
|---|---|---|---|---|
| Apart, median / 99th | 0.56 / 0.72 ms | 0.79 / 0.87 ms | 0.75 / 0.95 ms | 1.07 / 1.16 ms |
| In a row (180 a second), median / 99th | 0.37 / 0.47 ms | 0.36 / 0.46 ms | 0.50 / 0.66 ms | 0.48 / 0.61 ms |
| In motion (400 a second), median / 99th | 3.27 / 4.50 ms | 3.13 / 4.37 ms | 7.06 / 8.30 ms | 4.17 / 5.43 ms |

In motion, an input reaches the screen 2.9 ms sooner at the median and at the 99th percentile: its
image is composed at the refresh after its frame rather than waiting a refresh at the compositor.
Input to present does not move in motion, as ADR-0309 foresaw, and stays within its budgets: 4.17 ms
at rest, and in motion a refresh plus the frame's work at its 99th percentile, from its turn's
start, 4.17 + 0.65 = 4.82 ms. Inputs apart take about 0.2 ms longer at the median after than before, in
the example as in the two blank windows, which draw no frame just in time: the runs differ there, not the
pacing.

After, on the GPU, through sway's GL renderer and RADV:

| Measure | Blank, uwui's layer | Blank, winit | `application` | The host's own cost |
|---|---|---|---|---|
| Start, median (min–max) | 47.3 ms (46.3–49.0) | 47.4 ms (46.2–48.9) | 51.0 ms (49.3–52.7) | +3.7 ms |
| Memory, Pss / Rss / peak | 39.8 / 56.2 / 65.2 MB | 40.9 / 57.3 / 66.0 MB | 46.4 / 62.9 / 68.1 MB | +6.6 MB Pss |
| Video memory | 51.7 MB | 51.7 MB | 54.3 MB | +2.6 MB |
| Binary, built / stripped | 7.3 / 5.2 MB | 10.1 / 6.9 MB | 18.0 / 14.5 MB | +9.3 MB stripped |
| At rest over 10 s: frames, wake-ups a second, share of a core | 0, 0.0, 0.00 % | 0, 0.0, 0.00 % | 0, 0.0, 0.00 % | none |
| Input to present, apart: median / 99th / longest | 0.49 / 0.60 / 0.71 ms | 0.48 / 0.52 / 0.52 ms | 0.79 / 0.87 / 0.90 ms | +0.27 ms at the 99th |
| Input to present, in a row: median / 99th / longest | 0.19 / 0.27 / 0.63 ms | 0.20 / 0.25 / 0.40 ms | 0.36 / 0.46 / 0.77 ms | +0.19 ms at the 99th |
| Input to present, in motion: median / 99th / longest | 3.07 / 4.31 / 4.40 ms | 3.09 / 4.34 / 4.36 ms | 3.13 / 4.37 / 4.48 ms | +0.07 ms at the 99th |
| Input to shown, apart: median / 99th / longest | 0.79 / 0.88 / 0.96 ms | not told | 1.07 / 1.16 / 1.17 ms | +0.27 ms at the 99th |
| Input to shown, in a row: median / 99th / longest | 0.31 / 0.45 / 0.78 ms | not told | 0.48 / 0.61 / 1.02 ms | +0.16 ms at the 99th |
| Input to shown, in motion: median / 99th / longest | 6.99 / 8.21 / 8.33 ms | not told | 4.17 / 5.43 / 5.74 ms | −2.78 ms at the 99th |
| Frames drawn just in time that missed their refresh | — | — | 0 | — |
| A frame's work, its turn's start to present: median / 99th | 0.15 / 0.33 ms | 0.15 / 0.31 ms | 0.31 / 0.65 ms | +0.16 ms |
| Other programs' load meanwhile | 0.04 cores | **disturbed**: 180.57 cores, see above | 0.05 cores | |

The blank window on the layer starts its frames on the signal, the plain program that the host is
measured against: in motion, the host's example now shows each input 2.8 ms before it does.

After, on lavapipe, which draws on the processor, the machine at rest (0.05 to 0.10 of a core):

| Measure | Blank, uwui's layer | Blank, winit | `application` | The host's own cost |
|---|---|---|---|---|
| Start, median (min–max) | 31.5 ms (30.6–32.9) | 31.4 ms (30.7–34.4) | 44.3 ms (42.0–45.8) | +12.8 ms |
| Memory, Pss / Rss / peak | 76.3 / 79.9 / 79.9 MB | 77.2 / 80.7 / 80.7 MB | 105.9 / 109.7 / 109.7 MB | +29.7 MB Pss |
| Input to present, apart: median / 99th / longest | 0.93 / 1.19 / 3.98 ms | 0.92 / 3.78 / 4.02 ms | 8.18 / 10.76 / 11.04 ms | +9.57 ms at the 99th |
| Input to present, in a row: median / 99th / longest | 0.64 / 0.84 / 0.95 ms | 0.64 / 0.85 / 1.11 ms | 12.21 / 16.36 / 18.94 ms | +15.52 ms at the 99th |
| Input to present, in motion: median / 99th / longest | 3.42 / 4.77 / 4.93 ms | 3.41 / 4.79 / 5.02 ms | 14.02 / 15.54 / 15.98 ms | +10.77 ms at the 99th |
| Input to shown, in motion: median / 99th / longest | 6.78 / 8.01 / 8.05 ms | not told | 14.05 / 15.57 / 16.02 ms | +7.56 ms at the 99th |
| Frames drawn just in time that missed their refresh | — | — | 0 | — |
| A frame's work, its turn's start to present: median / 99th | 0.60 / 1.02 ms | 0.60 / 0.97 ms | 7.58 / 9.59 ms | +6.98 ms |

On lavapipe the example's frame takes longer than a refresh: its start just in time has always
passed, and its frames start on the signal as before (14.28 / 16.96 ms to present in motion
before, a disturbed run). Its start, memory, binary and rest match M6d.7a2c1's within the runs'
spread. The compositor and the display after the shown time are not measured.

GitHub's hosted runners, on 2026-11-18, each run green, on `9eec12be`, which holds the milestone:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 0 s |
| `check (headless)` | 14 min 57 s |
| `check (windowed)` | 13 min 33 s |
| `check (game)` | 12 min 35 s |
| `check (gles)` | 3 min 36 s |
| `windows (tests)` | 18 min 16 s |
| `windows (render)` | 6 min 21 s |
| `windows (game)` | 6 min 2 s |
| `windows-release` | 12 min 15 s |
| `compositors (weston)` | 12 min 4 s |
| `compositors (sway)` | 15 min 40 s |
| `compositors (kwin)` | 13 min 54 s |
| `compositors (mutter)` | 12 min 18 s |
| `compositors (x11)` | 13 min 59 s |
| Docs' `links` | green |

Every job stays within its limit of 20 minutes. `windows (tests)`, the longest, grew from
M6d.7a2c1's 16 min 57 s to 18 min 16 s and has 1 min 44 s of margin left, where this milestone adds
unit tests of a few milliseconds: the runner's spread, which the next runs tell, but close enough to
its limit to watch.

## M6d.9a2c3, waits in uwui

What the checks of waits on elements read and allocate
([ADR-0312](adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md)),
counted, not timed: the machine's load does not change them. On 2026-11-19.

On the editor's hierarchy, `editor.hierarchy.100k` (319 elements; `--counters` checks these): two
waits held with the list at its top, the absence of every row named `entity`, which keeps the rows
in sight, and the presence of a button that never comes.

| After | Elements read | Allocations of the check |
|---|---|---|
| A frame standing still | 0 | 0 |
| A pointer's move to another row | 2 | 2 |
| An entity in sight renamed | 2 | 2 |
| A frame scrolled by a row | 15 | 4 |

A pointer's move reads the row's name that the pointer left and the one that it reached; a rename,
the row and its name; a scroll, the row built and its six elements, the row removed and its six, and
the list. The rows that only moved are not read. Each allocation counted is a name written in small letters,
Rust's `to_lowercase`, as `interface/elements` writes it: one for each element read whose role a
wait with a name matches, the rows (`TreeItem`) for the first wait and the buttons of a row, its
name, its eye and its lock, for the second. A check also allocates when a wait's set of elements
grows, and for a wait met.

Without a reader of meaning, a mark of an element and what it holds no longer makes its list
before it finds none: `ui.tree.look`'s first frame at twice the size of text allocates 894 412
times, against 894 717 before.

In uwui's tests (`agents::wait_tests`), on a root of 209 elements, 200 of them labels in a box that
scrolls: a frame standing still reads 0; a button disabled, 1; the pointer over a button, 1; a scroll
and a target resized, 0; a button removed, 3, the button, its box and the root above; a modal dialog
opened, then closed, 4 each, its three elements and the button whose focus it took or gave back; a
root moved to another target, its 209 elements on each target; a reader past its bound, a walk of
the target's 609 elements; a box of 1 200 rows removed, past the bound, a walk of the 8 left; a root
of one label removed below two floating panels of 20 labels, 2, and a panel raised, 0.

GitHub's hosted runners, on 2026-11-19, each run green, on `8f9a0dec`, the milestone's commit:

| Job | Time |
|---|---|
| `check (lint)` | 7 min 53 s |
| `check (headless)` | 18 min 23 s |
| `check (windowed)` | 10 min 44 s |
| `check (game)` | 19 min 13 s |
| `check (gles)` | 3 min 21 s |
| `windows (tests)` | 17 min 23 s |
| `windows (render)` | 7 min 26 s |
| `windows (game)` | 7 min 51 s |
| `windows-release` | 12 min 1 s |
| Docs' `links` | green |

Every job stays within its limit of 20 minutes, `check (game)` by 47 s only. Its step that writes
the cooked zone's key, the job's first `nix develop`, took 609 s, against 40 s on `9eec12be`, and
`check.sh game` 513 s against 696 s: the time went before the checks, which this milestone does
not touch; not diagnosed. `check (headless)`'s `check.sh headless` took 1 092 s against 885 s on
`9eec12be`, where this milestone adds tests of about a second on this machine. Both to watch at the
next runs. The compositors' workflow did not run: no path that it watches changed.

## M6d.7b1, X11's window, frames and pointer

No timed measure: the milestone checks that uwui's desktop host rests under Xvfb, in the series'
column of X11 ([`compositors.md`](compositors.md)), not how fast it draws.

GitHub's hosted runners, on 2026-11-19, each run green, on `fc42de25`, the milestone's last commit:

| Job | Time |
|---|---|
| `check (lint)` | 11 min 22 s |
| `check (headless)` | 18 min 15 s |
| `check (windowed)` | 10 min 52 s |
| `check (game)` | 12 min 48 s |
| `check (gles)` | 3 min 36 s |
| `windows (tests)` | 15 min 29 s |
| `windows (render)` | 7 min 11 s |
| `windows (game)` | 5 min 4 s |
| `windows-release` | 16 min 9 s |
| `compositors (weston)` | 14 min 0 s |
| `compositors (sway)` | 17 min 11 s |
| `compositors (kwin)` | 16 min 50 s |
| `compositors (mutter)` | 14 min 57 s |
| `compositors (x11)` | 13 min 54 s |
| Docs' `links` | green |

Every job stays within its limit of 20 minutes, `check (headless)` by 1 min 45 s, as at M6d.9a2c3;
`check (game)` is back to 12 min 48 s, from 19 min 13 s. `check (lint)` took 11 min 22 s, against
7 min 53 s on `8f9a0dec`; it now compiles `x11rb`'s XInput2, RandR and Present code, whose share
is not measured: to watch at the next runs. The column of X11 runs uwui's host and the layer's own
`x11` test, and stays the fastest of the five.

## M6d.9a2c4a, the library that waits on the interface

The waits' counters on the editor's hierarchy, `editor.hierarchy.100k`, which `--counters` checks,
on 2026-11-19: unchanged from [M6d.9a2c3](#m6d9a2c3-waits-in-uwui), 0 elements read and 0
allocations after a frame standing still, 2 and 2 after a pointer's move or a rename, 15 and 4 after
a scroll by a row. A check now first asks whether its target holds a change not yet framed, a
search of the targets' records that allocates nothing; the bench's waits read the interface as it
stands, so that no handle of elements seen is counted.

GitHub's hosted runners, on 2026-11-19, each run green, on `b60b12c1`, the milestone's commit:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 44 s |
| `check (headless)` | 15 min 21 s |
| `check (windowed)` | 10 min 49 s |
| `check (game)` | 9 min 39 s |
| `check (gles)` | 3 min 20 s |
| `windows (tests)` | 11 min 32 s |
| `windows (render)` | 7 min 22 s |
| `windows (game)` | 7 min 58 s |
| `windows-release` | 15 min 28 s |
| Docs' `links` | green |
| Compositors | green |

Every job stays within its limit of 20 minutes. `check (headless)` took 15 min 21 s, against
18 min 23 s on `8f9a0dec` and 18 min 15 s on M6d.7b1's commit, though this milestone adds tests of
about three seconds on this machine; `windows (tests)` 11 min 32 s against 17 min 23 s. The
runners' share of these swings is not diagnosed.

## M6d.7b2, X11's keyboard, cursor, scale and touch

No timed measure: the milestone checks that uwui's desktop host takes the keyboard, its cursor's
shapes and its scale under Xvfb, and rests there while another window is clicked, scrolled and
typed into, in the series' column of X11 ([`compositors.md`](compositors.md)), not how fast it
draws.

GitHub's hosted runners, on 2026-11-22, each run green, on `494d8e44`, the milestone's last commit
of code:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 5 s |
| `check (headless)` | 13 min 30 s |
| `check (windowed)` | 10 min 39 s |
| `check (game)` | 9 min 39 s |
| `check (gles)` | 3 min 24 s |
| `windows (tests)` | 14 min 11 s |
| `windows (render)` | 6 min 21 s |
| `windows (game)` | 7 min 5 s |
| `windows-release` | 16 min 53 s |
| `compositors (weston)` | 12 min 34 s |
| `compositors (sway)` | 13 min 51 s |
| `compositors (kwin)` | 12 min 52 s |
| `compositors (mutter)` | 13 min 6 s |
| `compositors (x11)` | 15 min 36 s |
| Docs' `links` | green |

Every job stays within its limit of 20 minutes, `windows-release` by 3 min 7 s. The column of X11
took 15 min 36 s, 1 min 42 s more than at M6d.7b1, with the layer's test grown from 11 tests to
40, about 70 s on this machine against 17 s, and the host's rest through another window's input,
about 46 s. The milestone's three earlier pushes, `d3a24875`, `e1f98b4c` and `052fbad3`, ran green
too; across the four, `check (lint)` took from 6 min 54 s to 10 min 30 s and `check (headless)`
from 13 min 30 s to 18 min 34 s for the same dependencies: the runners' share of these swings is
not diagnosed.

## M6d.7b3, a resume's notice on Linux

No timed measure: the milestone checks that a resume reaches uwui on Linux, from the kernel's own
notice, and that the window still rests, in the series' columns
([`compositors.md`](compositors.md)), not how fast it draws. The kernel's cancel of the notice is
tested in CI's headless job through a clock set, three sets in a row: the step took 0.34 s on
`92cb8246`, each set ending its wait of 10 s about 0.11 s after it began, and reuses the
workspace's build since `83e9ece7`.

GitHub's hosted runners, on 2026-11-23, each run green, on `3aa3e327`, the milestone's last commit
of code:

| Job | Time |
|---|---|
| `check (lint)` | 8 min 32 s |
| `check (headless)` | 15 min 5 s |
| `check (windowed)` | 10 min 32 s |
| `check (game)` | 13 min 3 s |
| `check (gles)` | 3 min 18 s |
| `windows (tests)` | 16 min 50 s |
| `windows (render)` | 7 min 26 s |
| `windows (game)` | 5 min 56 s |
| `windows-release` | 16 min 43 s |
| `compositors (weston)` | 16 min 26 s |
| `compositors (sway)` | 14 min 30 s |
| `compositors (kwin)` | 16 min 8 s |
| `compositors (mutter)` | 16 min 40 s |
| `compositors (x11)` | 15 min 31 s |
| Docs' `links` | green |

Every job stays within its limit of 20 minutes, `windows (tests)` by 3 min 10 s. The milestone's
earlier pushes ran green too, but `e8cddc6f`, whose CI and Compositors runs the next push
cancelled: across the three green ones, `92cb8246`, `83e9ece7` and `3aa3e327`, `check (headless)`
took from 13 min 46 s to 18 min 14 s, and the compositors' columns from 12 min 26 s to 18 min 23 s,
`compositors (sway)` 18 min 23 s on `83e9ece7`, against 12 min 34 s to 15 min 36 s at M6d.7b2, for
the same jobs and a few seconds of new tests: the runners' share of these swings is not
diagnosed.

## M6d.9a2c4b, the engine that waits on the interface

From a change to the answer of a tool that waits for it, as `slime-mcp`'s measure `answer` takes it
(`cargo test --release -p slime-mcp --test answer -- <cooked examples>`): the `editor` example's
window on a copy of the yard in a headless Weston, drawn with lavapipe. Each wait is held by the
editor for 300 ms, then the change comes, timed from the line that the agent writes for it to the
line that it reads for the wait: for the journal, a step made by `edit`, as at
[M6d.9a2c2](#m6d9a2c2-the-journal-that-waits); for the interface, a press that opens the File menu,
which `wait_for_elements` waits for, its item *Open a level…*, the menu closed after each. The
median and the slowest of 21, after three to warm up. On 2026-11-23, on an AMD Ryzen 7 5800X, in
release builds, **at rest**: no other build or test ran; the load average over one minute stayed
between 1.95 and 2.93 throughout, the processes at the top of `ps` a chat client and the
compositor, each under 3 % of a core. Three passes of each, alternated: the waits on the interface
checked after `extract` and after the drawing, as kept, and checked after the drawing alone, the
check after `extract` taken out, the *before*
([ADR-0316](adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)).

| Pass | The interface's wait, kept: median, slowest | Before: median, slowest | The journal's wait, kept; before | `game_state`'s median, kept; before |
|---|---|---|---|---|
| 1 | 0.72 ms, 0.96 ms | 6.56 ms, 7.51 ms | 0.72 ms; 0.67 ms | 16.7 ms; 16.7 ms |
| 2 | 0.71 ms, 0.87 ms | 6.53 ms, 7.16 ms | 0.67 ms; 0.67 ms | 16.7 ms; 16.7 ms |
| 3 | 0.81 ms, 0.91 ms | 6.41 ms, 6.70 ms | 0.75 ms; 0.67 ms | 16.7 ms; 16.7 ms |

Checked after `extract`, the editor's wait leaves in the frame of the press before the drawing,
under a millisecond, as the journal's; checked after the drawing alone, it waits for lavapipe to
draw the window, about 6 ms more at rest. The journal's wait at rest, 0.67 to 0.75 ms, is within 0.1 ms
of M6d.9a2c2's under a heavy load, 0.61 to 0.66 ms, which settles that debt: its answer never
waited for the drawing that the load slowed. The calls that wait for a frame, `game_state`
included, take one frame of the editor's, about 16.7 ms, the same in both builds.

The counters of the waits' checks on the editor's hierarchy (`cargo run -p slime-benches --
--counters editor.hierarchy.100k`) are those that `benches/counters.txt` records, unchanged:
`scripts/check.sh game` passed on the milestone's code.

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-25, on `86124cca`, the milestone's
commit.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 4 s |
| `check (headless)` | 13 min 11 s |
| `check (windowed)` | 14 min 27 s |
| `check (game)` | 9 min 34 s |
| `check (gles)` | 3 min 13 s |
| `windows (tests)` | 12 min 2 s |
| `windows (render)` | 7 min 23 s |
| `windows (game)` | 8 min 21 s |
| `windows-release` | 12 min 48 s |
| `compositors (sway)` | 14 min 13 s |
| `compositors (weston)` | 16 min 27 s |
| `compositors (mutter)` | 17 min 37 s |
| `compositors (kwin)` | 12 min 43 s |
| `compositors (x11)` | 17 min 5 s |

Every job stays within its limit of 20 minutes. The milestone's new tests, the channel's own in
`slime-app` and the waits in `edit_window` and `drive`, add a few seconds of their own: against
M6d.9a2c4a, `check (headless)` took 2 min 10 s less and `windows-release` 2 min 40 s less, the
runners' swings larger than what the tests add. `check (windowed)`, which runs `edit_window`, took
14 min 27 s, against 10 min 32 s to 10 min 49 s on the three milestones before: the test's waits
add about 3 s to its run, held for a second at most each, so the rest of the 3 min 38 s is not
diagnosed; the next runs tell, and the job keeps 5 min 33 s of margin.

## M6d.7c1, Windows' window, frames and pointer

How long CI's jobs took, on GitHub's hosted runners, on 2026-11-25, on `4036bdfa`, the
milestone's last commit: CI's run 45711261214 and Compositors' run 45711260012, both green.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 14 s |
| `check (headless)` | 18 min 21 s |
| `check (windowed)` | 10 min 48 s |
| `check (game)` | 10 min 33 s |
| `check (gles)` | 4 min 11 s |
| `windows (tests)` | 13 min 45 s |
| `windows (render)` | 7 min 11 s |
| `windows (game)` | 7 min 58 s |
| `windows (host)` | 6 min 17 s |
| `windows-release` | 16 min 24 s |
| `compositors (sway)` | 19 min 38 s |
| `compositors (weston)` | 12 min 27 s |
| `compositors (mutter)` | 13 min 4 s |
| `compositors (kwin)` | 12 min 49 s |
| `compositors (x11)` | 15 min 42 s |

Every job stays within its limit of 20 minutes. `windows (host)` is the milestone's new job: its
`windows` test of `uwui-desktop` on the runner's desktop takes 1 min 37 s, after the 4 min 3 s of
the step that puts DXC beside the programs. `check (lint)`, which now clippies that test for
Windows too, took 10 s more than at M6d.9a2c4b. `check (headless)` and `compositors (sway)`, which
run no new test of the milestone's, took about 5 min more, keeping 1 min 39 s and 22 s of margin,
while `weston` and `mutter` took about 4 min less: the runners'
swings, not diagnosed, as at M6d.7b3; the next runs tell whether these two stay within their
limit.

## M6d.7c2, Windows' keyboard, focus and touch

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-12, on `6417ecb2`, the
milestone's last code: CI's run 49006777928 and Compositors' run 49006777933, both green.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 1 s |
| `check (headless)` | 13 min 41 s |
| `check (windowed)` | 13 min 57 s |
| `check (game)` | 10 min 14 s |
| `check (gles)` | 3 min 22 s |
| `windows (tests)` | 16 min 48 s |
| `windows (render)` | 7 min 13 s |
| `windows (game)` | 4 min 38 s |
| `windows (host)` | 5 min 12 s |
| `windows-release` | 17 min 40 s |
| `compositors (sway)` | 13 min 57 s |
| `compositors (weston)` | 16 min 24 s |
| `compositors (mutter)` | 12 min 28 s |
| `compositors (kwin)` | 18 min 1 s |
| `compositors (x11)` | 15 min 26 s |

Every job stays within its limit of 20 minutes. `windows (host)`'s `windows` test of
`uwui-desktop`, now with typing, touch and F11 there and back, takes 1 min 47 s, against 1 min
37 s at M6d.7c1. On `c8e5231e`, the same branch before its review's fixes, `windows-release` took
10 min 27 s and `windows (tests)` 11 min 49 s: the fixes added unit tests that take milliseconds,
so the 7 min and 5 min more are taken for the runners' swings, not diagnosed; the two jobs keep
2 min 20 s and 3 min 12 s of margin, which the next runs watch.

## M6d.9a3a1, secrets and what a person types

The counters of `editor.hierarchy.100k`, whose rename the milestone changed, as
`benches/counters.txt` records them, unchanged: 319 elements, 18 allocations and 72,744 bytes for a
frame standing still, and the waits' counts of M6d.9a2c3. `scripts/check.sh game` checked them in
CI's run below.

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-12, on `c8264dd0`, the
milestone's last code: CI's run 49020186062 and Compositors' run 49020186011, both green.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 43 s |
| `check (headless)` | 15 min 19 s |
| `check (windowed)` | 11 min 8 s |
| `check (game)` | 9 min 37 s |
| `check (gles)` | 3 min 28 s |
| `windows (tests)` | 17 min 10 s |
| `windows (render)` | 7 min 14 s |
| `windows (game)` | 5 min 0 s |
| `windows (host)` | 5 min 1 s |
| `windows-release` | 16 min 34 s |
| `compositors (sway)` | 14 min 13 s |
| `compositors (weston)` | 12 min 11 s |
| `compositors (mutter)` | 12 min 52 s |
| `compositors (kwin)` | 14 min 54 s |
| `compositors (x11)` | 15 min 15 s |

Every job stays within its limit of 20 minutes; the milestone's tests take milliseconds, and the
MCP server's session of the `interface` example a few more requests.

## M6d.7c3a, a window's life on Windows

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-12, on `c3a4d02e`, the
milestone's last code, rebased on M6d.9a3a1: CI's run 49024677190 and Compositors' run 49024677229,
both green.

| Job | Time |
|---|---|
| `check (lint)` | 10 min 40 s |
| `check (headless)` | 12 min 56 s |
| `check (windowed)` | 10 min 20 s |
| `check (game)` | 13 min 14 s |
| `check (gles)` | 4 min 12 s |
| `windows (tests)` | 16 min 17 s |
| `windows (render)` | 5 min 52 s |
| `windows (game)` | 6 min 9 s |
| `windows (host)` | 5 min 54 s |
| `windows-release` | 13 min 29 s |
| `compositors (sway)` | 18 min 6 s |
| `compositors (weston)` | 16 min 51 s |
| `compositors (mutter)` | 17 min 12 s |
| `compositors (kwin)` | 14 min 59 s |
| `compositors (x11)` | 15 min 47 s |

Every job stays within its limit of 20 minutes; `compositors (sway)` keeps 1 min 54 s of margin,
against 6 min at M6d.7c2, though the milestone touched none of its tests: taken for the runners'
swings, which the next runs watch. `windows (host)`'s `windows` test of `uwui-desktop`, now with a
hidden window, a resume and the session's end, takes 2 min 13 s, against 1 min 47 s at M6d.7c2.
On the runner, WARP draws the example's endless bar of progress at 13 frames in 2 s: a window
locked or cloaked draws none in 2 s once the frames already on their way are drawn.

## M6d.7c4, a window covered by others on Windows

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-13, on `4127b19b`, the
milestone's last code: CI's run 49048279782 and Compositors' run 49048279769, green but for the
link to this section, which this section adds.

| Job | Time |
|---|---|
| `check (lint)` | 7 min 50 s |
| `check (headless)` | 17 min 52 s |
| `check (windowed)` | 10 min 41 s |
| `check (game)` | 13 min 7 s |
| `check (gles)` | 3 min 19 s |
| `windows (tests)` | 17 min 9 s |
| `windows (render)` | 6 min 16 s |
| `windows (game)` | 7 min 32 s |
| `windows (host)` | 7 min 45 s |
| `windows-release` | 10 min 27 s |
| `compositors (sway)` | 14 min 0 s |
| `compositors (weston)` | 12 min 36 s |
| `compositors (mutter)` | 13 min 33 s |
| `compositors (kwin)` | 14 min 46 s |
| `compositors (x11)` | 19 min 35 s |

Every job stays within its limit of 20 minutes; `compositors (x11)` keeps 25 s of margin and
`check (headless)` 2 min 8 s, though the milestone touched neither's tests: taken for the runners'
swings, which the next runs watch. `windows (host)`'s `windows` test of `uwui-desktop`, now with
a covered window, takes 2 min 59 s, against 2 min 13 s at M6d.7c3a.

On the runner, the example's endless bar of progress draws 9 to 10 frames in 2 s; under a window
of the test's own that covers it whole, none in 2 s, a quarter second after the cover and the
frames already on their way. Drawn again once Windows tells an event that uncovers it: a strip
seen, in 41 ms; the cover hidden, in 31 ms; closed, in 50 ms; made translucent, which Windows
tells by no event, by the walks made while held, in 1.32 s. The example at rest wakes none of its
threads in 10 s while a window of the test's own beside it shows and hides every quarter second.
The cost of a walk among many windows is not measured: the runner's desktop holds few
([`debt.md`](debt.md)).

## M6d.7e2a, uwui's bar under Weston and Mutter

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-13, on `e9d52623`, the
milestone's last code: CI's run 49161285916 and Compositors' run 49161285899, green but for the
link to this section, which this section adds. The milestone's first run, on `661c50b6`, failed:
the X11 layer's test, which the workspace's commands do not build, did not compile, the style
fixtures and the look's counters were not written again, and `windows (host)` failed at the rest
of the covered window's test beside a blinking window ([`debt.md`](debt.md)).

| Job | Time |
|---|---|
| `check (lint)` | 7 min 46 s |
| `check (headless)` | 13 min 39 s |
| `check (windowed)` | 10 min 54 s |
| `check (game)` | 9 min 25 s |
| `check (gles)` | 3 min 17 s |
| `windows (tests)` | 17 min 21 s |
| `windows (render)` | 5 min 15 s |
| `windows (game)` | 7 min 55 s |
| `windows (host)` | 9 min 11 s |
| `windows-release` | 17 min 14 s |
| `compositors (sway)` | 14 min 13 s |
| `compositors (weston)` | 15 min 34 s |
| `compositors (mutter)` | 13 min 49 s |
| `compositors (kwin)` | 17 min 19 s |
| `compositors (x11)` | 15 min 56 s |

Every job stays within its limit of 20 minutes. The bar's test in the series, the window moved,
resized, maximized, restored, minimized, then closed by its bar in a second run, takes 10.9 s in
Weston on Xvfb and 10.9 s in Mutter on CI's runner, 12.2 s and 11.2 s on the Deck; Weston's job
also starts Xvfb and Weston again for it. The look's rules and icons of the bar add 162
allocations to the reading of the look's documents, 3,538 against 3,376, and 112 to the frame of a
change of look over the editor's 12,487 elements, 109,565 against 109,453
([`benches/counters.txt`](../benches/counters.txt)). The frame's cost per frame, a root of six
elements, and the bar's look at 4K are not measured: the shadow's milestone, M6d.7e2b, measures
the frame at 4K.

## M6d.7e1b, several windows on Windows

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-13, on `36715e1e`, the
milestone's last code: CI's run 49112117355 and Compositors' run 49112117390, green but for the
link to this section, which this section adds. The milestone's first run, on `6bcdc8ed`, failed in
`windows (host)` at the rest of the covered window's test, beside a blinking window, and passed when
run again ([`debt.md`](debt.md)).

| Job | Time |
|---|---|
| `check (lint)` | 8 min 43 s |
| `check (headless)` | 12 min 52 s |
| `check (windowed)` | 10 min 10 s |
| `check (game)` | 11 min 36 s |
| `check (gles)` | 3 min 11 s |
| `windows (tests)` | 14 min 19 s |
| `windows (render)` | 7 min 24 s |
| `windows (game)` | 7 min 33 s |
| `windows (host)` | 8 min 53 s |
| `windows-release` | 15 min 50 s |
| `compositors (sway)` | 15 min 28 s |
| `compositors (weston)` | 16 min 52 s |
| `compositors (mutter)` | 15 min 28 s |
| `compositors (kwin)` | 13 min 3 s |
| `compositors (x11)` | 15 min 58 s |

Every job stays within its limit of 20 minutes. `windows (host)` took 8 min 53 s against 7 min 30 s
at M6d.7e1a: its three tests of several windows, which replace one, take 60 s, 22, 5 and 33 s, nearly all
their rests watched and their frames counted.

On CI's runner, under WARP: two windows, the second dragged by its title, the button held still,
drew 3 and 2 frames while the test counted, all its windows' turns from the window of messages;
both covered by a window of the test's own drew again 55 ms after it closed; the first, covered by
the second, drew again 291 and 311 ms after the second moved away, on two runs; the second,
minimized, drew none in 2 s beside the first. The memory and the wakes of several windows that
move, on Windows as on Linux, are not measured ([`debt.md`](debt.md)).

## M6d.7e1a, several windows on Linux

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-13, on `3491c40a`, the
milestone's last code: CI's run 49076762904 and Compositors' run 49076762895, green but for the
link to this section, which this section adds, and for `windows (host)`, whose test of the cursor
after a resize failed once, then passed when run again (job 150988197752,
[`debt.md`](debt.md)).

| Job | Time |
|---|---|
| `check (lint)` | 8 min 9 s |
| `check (headless)` | 13 min 19 s |
| `check (windowed)` | 11 min 30 s |
| `check (game)` | 9 min 18 s |
| `check (gles)` | 3 min 38 s |
| `windows (tests)` | 11 min 14 s |
| `windows (render)` | 6 min 56 s |
| `windows (game)` | 5 min 17 s |
| `windows (host)` | 7 min 30 s |
| `windows-release` | 18 min 16 s |
| `compositors (sway)` | 14 min 15 s |
| `compositors (weston)` | 18 min 22 s |
| `compositors (mutter)` | 12 min 42 s |
| `compositors (kwin)` | 17 min 10 s |
| `compositors (x11)` | 19 min 11 s |

Every job stays within its limit of 20 minutes. `compositors (x11)` keeps 49 s of margin; it took
19 min 52 s on the milestone's first run, `46568f0d`: the two tests of several windows that each
compositor now runs take about 35 s, nearly all the 10 s of rest watched with two windows open
and the settling after; the next runs watch that job. `windows-release` took 18 min 16 s against
10 min 27 s at M6d.7c4, though the milestone touched nothing of a release's build: taken for the
runners' swings.

On the Deck, its 8 threads shared with other sessions, `uwui-desktop`'s `rest` tests take 70 s in a
headless Weston, the two of several windows among them, under the bound of 120 s that
`scripts/check.sh windowed` sets; the two under Xvfb take 45 s, with the test of the losses. The
memory and the wakes of several windows that move are not measured ([`debt.md`](debt.md)).

## M6d.9a3a2a, the windowed checks in Yuna

How long CI's jobs took, on GitHub's hosted runners, on 2026-12-14, on `37ad0637`, the milestone's
last code: CI's run 49186712552 and Compositors' run 49186712528, both green. The windowed checks
and the game's runs moved from a headless Weston to a headless Yuna
([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)). The run found no Yuna kept in
GitHub's cache, `flake.lock` having changed: each Linux job built Yuna from its source in its
shell's step, 2 min 1 s to 2 min 40 s, against 35 s to 51 s in CI's run 49084414127 on the
branch, which imported it, its import 2.9 s.

| Job | Before, on `main`, 2026-12-12 | After |
|---|---|---|
| `check (lint)` | 8 min 12 s to 11 min 0 s | 9 min 39 s |
| `check (headless)` | 13 min 36 s to 15 min 36 s | 16 min 53 s |
| `check (windowed)` | 10 min 42 s to 13 min 48 s | 13 min 7 s |
| `check (game)` | 8 min 48 s to 13 min 24 s | 14 min 33 s |
| `check (gles)` | 3 min 24 s to 3 min 48 s | 4 min 48 s |
| `windows (tests)` | | 16 min 29 s |
| `windows (render)` | | 6 min 0 s |
| `windows (game)` | | 5 min 51 s |
| `windows (host)` | | 8 min 25 s |
| `windows-release` | | 14 min 55 s |
| `compositors (sway)` | | 15 min 43 s |
| `compositors (weston)` | | 18 min 16 s |
| `compositors (mutter)` | | 14 min 16 s |
| `compositors (kwin)` | | 14 min 46 s |
| `compositors (x11)` | | 17 min 9 s |

Every job stays within its limit of 20 minutes. The times before are the four runs of CI on `main`
from 2026-12-12 at 08:31 to 21:19 UTC, each job's least and most; the series' jobs were not timed
before. Once a branch has kept Yuna's build, each Linux job's shell step takes 1.5 to 2 minutes
less than in the run above. The series' jobs enter the shell with Yuna too, through the same step.

On the Deck, its 8 threads shared with other sessions, Yuna's build from its source took about
2 min 15 s of `nix develop`, with 4 cores. `uwui-desktop`'s `rest` tests, the input's part
among them, took 78.5 s in a headless Yuna, under the bound of 120 s that `scripts/check.sh
windowed` sets, against 70 s in Weston without input at M6d.7e1a; in CI, 77.9 s. The lifecycle
test's three rescaled scenarios take a few seconds.

## M6d.7e2b1, uwui's frame drawn cheaply

`render.frame` on the Steam Deck's GPU (AMD Van Gogh, `1002:1435`), RADV of Mesa 26.2.0, in a
release build, on 2026-12-14, on the milestone's code: the GPU idle before and after the run, the
system's load 2.5, other sessions' editors and agents at rest beside it. Each figure is the median
of the 30 frames that the canvas's timestamps reported
([`benches/README.md`](../benches/README.md)).

| Size | The window alone, without margins | Its shadows in its margins' ring | Its shadows drawn whole under it |
|---|---|---|---|
| 1280 × 800 | 197.6 µs | 204.8 µs | 572.4 µs |
| 1920 × 1080 | 397.6 µs | 409.4 µs | 1.15 ms |
| 3840 × 2160 | 1.55 ms | 1.59 ms | 4.51 ms |

The frame's shadow, drawn in its margins' ring, adds 7 µs to the window at 1280 × 800, the
Deck's own screen, and 40 µs at 3840 × 2160; drawn whole, a quad over the window and three
deviations around it, it would add 375 µs and 2.96 ms. The window alone is what the bar and the
program's content cost, two opaque fills over the image, the clear with the window's color in the
same pass: the Deck's fill rate, not the frame's. On the CPU, `InterfaceRenderer::draw_canvas`
takes 150 µs to 350 µs in all three, 22 items for the ring against 5 drawn whole and 2 alone.
What the compositor pays to blend the margins on each frame, and the power, are not measured
([`debt.md`](debt.md)).

The look's tokens of the frame add 41 allocations to the reading of the look's documents, 3,579
against 3,538 ([`benches/counters.txt`](../benches/counters.txt)).

How long CI's jobs took for M6d.7e2b1, on GitHub's hosted runners, on 2026-12-14, on `d91d25a8`,
the milestone's last code: CI's run 49193069161, `windows (host)` and `windows (tests)` run again
after failures that [`debt.md`](debt.md) records, and Compositors' run 49193069167.

| Job | Time |
|---|---|
| `check (lint)` | 10 min 48 s |
| `check (headless)` | 13 min 34 s |
| `check (windowed)` | 10 min 43 s |
| `check (game)` | 12 min 17 s |
| `check (gles)` | 4 min 12 s |
| `windows (tests)` | 16 min 46 s |
| `windows (render)` | 5 min 23 s |
| `windows (game)` | 7 min 52 s |
| `windows (host)` | 8 min 17 s |
| `windows-release` | 16 min 53 s |
| `compositors (sway)` | 15 min 38 s |
| `compositors (weston)` | 12 min 12 s |
| `compositors (mutter)` | 13 min 30 s |
| `compositors (kwin)` | 13 min 7 s |
| `compositors (x11)` | 18 min 46 s |

Every job stays within its limit of 20 minutes.

## M6d.7e2b2, Wayland gives the frame its margins

How long CI's jobs took for M6d.7e2b2, on GitHub's hosted runners, on 2026-12-14, on `9e2fb9f9`,
the milestone's last code: CI's runs 49274759048 and 49274759001, the series'.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 21 s |
| `check (headless)` | 13 min 44 s |
| `check (windowed)` | 10 min 50 s |
| `check (game)` | 10 min 28 s |
| `check (gles)` | 3 min 25 s |
| `windows (tests)` | 16 min 4 s |
| `windows (render)` | 6 min 6 s |
| `windows (game)` | 7 min 52 s |
| `windows (host)` | 8 min 23 s |
| `windows-release` | 13 min 27 s |
| `compositors (sway)` | 15 min 51 s |
| `compositors (weston)` | 18 min 10 s |
| `compositors (mutter)` | 15 min 6 s |
| `compositors (kwin)` | 13 min 34 s |
| `compositors (x11)` | 18 min 40 s |

Every job stays within its limit of 20 minutes. In `compositors (weston)`, the build took 13 min
46 s of the 18 min 10 s, against about 7 min at M6d.7e2b1's run, which found more of it in the
cache; the frame's and the shadow's tests took 4.9 s, two screens taken among them, and the bar's
12.3 s. Headless Weston now draws with pixman's renderer, which the series' other steps under
Weston did not slow: the window example's 600 frames took 3.4 s.

What the compositor pays to blend the margins, and the power, are not measured: they need a
compositor on a real display ([`debt.md`](debt.md)). With its margins, 48 logical pixels across
and 48 down, the example's image of 720 × 516 holds 17 % more pixels.

## W1, the host's Windows job made reliable

CI's `windows (host)` on GitHub's hosted runners (image `windows-2025-vs2026` 20261207.335.1 at
every run below), from 2026-12-12 to 2026-12-14. A runner's speed is read in its log as the frames
that the hidden window's test counts in 2 s while shown, drawn by WARP on the runner's processor:
4 to 6 on a slow runner, 11 to 14 on a fast one, the same image throughout.

Before W1, the job's runs from 2026-12-12 to 2026-12-14 whose log tells that count:

| Runner | Runs | Failed | Where |
|---|---|---|---|
| Slow, 4 to 6 frames | 13 | 9 | the drag, a rest that a thread's end woke, the cursor, one older test |
| Between, 8 to 10 frames | 14 | 3 | tests of older versions, which their failures name by lines that have since moved |
| Fast, 11 to 13 frames | 16 | 13 | the covered window's rest, after the touch test |

The probes, on draft pull requests whose job ran alone, several times at once:

| Probe | Code | Runs | Failed |
|---|---|---|---|
| 1 | failures that tell what lay around them; three runs with the touch test last | 6 | 4, one of them twice: the touch keyboard's UI Automation (1, fast), the pool's release (3, slow), the drag (1, slow) |
| 2 to 4 | the touch test last | 22 | 2: the drag and the pool's release, each on a slow runner |
| 5 | the drag's steps made to last 50 ms at least, no fix | 6 | 3: the drag, at 5, 8 and 9 frames, the window moving 6 s late or not within 12 s while both windows drew 21 to 40 frames |
| 6 | the drag's steps at 50 ms, the turn that yields to input, the pool's release watched again | 12 | none, three runners slow |

The job's time stays within 7 and 9 minutes, its tests within 232 s and 250 s.

## M6d.9a3a2b, the channel's transport in uwui

On 2026-12-14, on a Steam Deck (an AMD Custom APU 0932, 4 cores and 8 threads, 14 GiB), in release
builds, `slime-mcp`'s measure `answer` with `--at-once`, a program of the tests' own on the
channel's listener that answers at once, each a median and the slowest of 201 after 21
(`crates/slime-mcp/tests/answer.rs`). Before is `f80d88d3`, the channel on TCP, built whole in a
worktree of its own, server and program, as this build's programs no longer speak the old
transport; after is the milestone's code, on a Unix socket. Five passes each, alternated.
**Every pass was disturbed**: other sessions built and tested Yuna on the machine throughout, the
load average over one minute between 4 and 20; no pass waited for the machine at rest.

| Call | Before: median of the passes' medians; the calmest pass | After: the same |
|---|---|---|
| `read_report`, 68 bytes of text | 0.615 ms; 0.195 ms at a load of 4.1 | 0.534 ms; 0.163 ms at 4.1 |
| `list_entities`, a page of 2.7 kB of text | 0.898 ms; 0.431 ms at 4.1 | 0.794 ms; 0.419 ms at 4.1 |

The channel's own answer, the test `a_request_is_answered_in_well_under_the_delay_of_an_acknowledgement`
in release, a request answered at once with 64 bytes after it, the median of 21, three runs each at
a load of 4 to 6: before, in `slime-channel` on TCP, 55.9, 57.4 and 58.6 µs; after, in
`uwui-channel` on a Unix socket, 36.3 and 35.9 µs, the first run of the three building the test.

The socket answers some 20 µs sooner than the loopback's TCP; through the MCP server, the load
hides any difference: what each call costs is the server's and the session's, as before. The
engine's answer against the `editor` example's window, which waits for its next frame, about
16.7 ms, was not measured again: the transport changes nothing a frame waits for.

How long CI's jobs took for M6d.9a3a2b, on GitHub's hosted runners, on 2026-12-14, on `a0c4b8e6`,
the milestone's last code: CI's run 49233152355 and Compositors' run 49233152462, every job green
at its first try.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 16 s |
| `check (headless)` | 17 min 45 s |
| `check (windowed)` | 11 min 5 s |
| `check (game)` | 9 min 36 s |
| `check (gles)` | 4 min 31 s |
| `windows (tests)` | 17 min 47 s |
| `windows (render)` | 7 min 3 s |
| `windows (game)` | 7 min 51 s |
| `windows (host)` | 8 min 37 s |
| `windows-release` | 12 min 32 s |
| `compositors (sway)` | 14 min 22 s |
| `compositors (weston)` | 14 min 58 s |
| `compositors (mutter)` | 13 min 36 s |
| `compositors (kwin)` | 17 min 42 s |
| `compositors (x11)` | 15 min 56 s |

Every job stays within its limit of 20 minutes, `check (headless)` by 2 min 15 s and
`windows (tests)` by 2 min 13 s.

On `main` after the merge, `windows (host)` passed at four runs of four: CI's run 49240044772 of
`5d92a63d`, W1's last commit, its job and two of its runs again (a third, cancelled by `main`'s
next run, is not counted), and run 49244693777 of `d477ab02`, the next code merged. Their
runners drew 8 or 9 frames in 2 s, none of them slow; the slow runners passed in the probes above.

## M6d.7e2c1, Windows' frame around uwui's bar

How long CI's jobs took for M6d.7e2c1, on GitHub's hosted runners, on 2026-12-14, on `40a770ba`,
the milestone's last code: CI's runs 49378643096 and 49378642974, the series'.

| Job | Time |
|---|---|
| `check (lint)` | 9 min 43 s |
| `check (headless)` | 18 min 30 s |
| `check (windowed)` | 11 min 47 s |
| `check (game)` | 9 min 30 s |
| `check (gles)` | 3 min 28 s |
| `windows (tests)` | 17 min 48 s |
| `windows (render)` | 7 min 19 s |
| `windows (game)` | 7 min 43 s |
| `windows (host)` | 7 min 32 s |
| `windows-release` | 12 min 33 s |
| `compositors (sway)` | 18 min 34 s |
| `compositors (weston)` | 13 min 23 s |
| `compositors (mutter)` | 13 min 17 s |
| `compositors (kwin)` | 12 min 48 s |
| `compositors (x11)` | 16 min 7 s |

Every job stays within its limit of 20 minutes, `check (headless)` and `compositors (sway)` the
closest, at 18 min 30 s and 18 min 34 s. In `windows (host)`, the bar's test took 6.1 s, each
search for the bar's buttons sending the example one hit test for each pixel of the bar's width;
the job's tests took 242 s.

## M6d.9a3a2c2a, attaching to the engine's programs

On 2026-12-14, on a Steam Deck (an AMD Custom APU 0932, 4 cores and 8 threads, 14 GiB), in a release
build, `editor.hierarchy.100k`'s two waits held on the hierarchy of 100 000 entities, checked 60
times after a pointer's move to another row and 60 times after a scroll by a row, back and forth,
first without a person's root, then with the agents' mark shown, a person's root that makes each
element that a wait reads walk up to its root (`Ui::is_persons`). The load average over one minute
was 2.4 as the run started and 3.0 as it ended, the closing review's builds done before it.

| The waits' check | Median | 90th percentile | Elements read |
|---|---|---|---|
| After a pointer's move, without a person's root | 0.7 µs | 0.7 µs | 2 |
| After a pointer's move, the agents' mark shown | 0.6 µs | 0.7 µs | 2 |
| After a scroll by a row, without a person's root | 2.9 µs | 3.1 µs | 16 |
| After a scroll by a row, the agents' mark shown | 3.1 µs | 3.3 µs | 16 |

The mark costs a check that reads 16 elements some 0.2 µs, each element walking up a tree of a
few levels to its root; a check reads the elements that changed alone. The counters, the elements
read and the check's allocations, are checked by CI (`benches/counters.txt`).

How long CI's jobs took for M6d.9a3a2c2a, on GitHub's hosted runners, on 2026-12-14, on `ccbb998c`,
the milestone's last code rebased on `main`: CI's run 49401955584, every job green at its first
try.

| Job | Time |
|---|---|
| `check (lint)` | 9 min 18 s |
| `check (headless)` | 15 min 16 s |
| `check (windowed)` | 13 min 19 s |
| `check (game)` | 9 min 24 s |
| `check (gles)` | 3 min 30 s |
| `windows (tests)` | 13 min 2 s |
| `windows (render)` | 7 min 33 s |
| `windows (game)` | 4 min 47 s |
| `windows (host)` | 7 min 6 s |
| `windows-release` | 17 min 43 s |

## M6d.9a3a2c2b, uwui's desktop host serving agents

The machine of 2026-12-18, an RX 9070 XT and a Ryzen 7 7800X3D, is not calibrated yet
([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)),
and another session built on it: no time was measured for this milestone. Its counters, which no
load changes, are checked by CI (`benches/counters.txt`).

| Counter | Before | After | Why |
|---|---|---|---|
| `editor.hierarchy.100k`, elements that the waits read after a scroll by a row, the agents' mark shown | 16 | 17 | the pointer measured clear of the mark, whose buttons are higher |
| `ui.tree.look`, allocations of reading the look's documents | 3579 | 3651 | the eight colors of the prompt and the mark |

How long CI's jobs took for M6d.9a3a2c2b, on GitHub's hosted runners, on 2026-12-24, on `25dbdbf5`:
CI's run 51540738655 and the compositors' 51540738491, every job green at its first try. On
`e97ee731`, the same day, `check (headless)` took 19 min 12 s and `compositors (sway)` 19 min 44 s,
near the 20 minutes that a job of CI may take.

| Job | Time |
|---|---|
| `check (lint)` | 9 min 9 s |
| `check (headless)` | 13 min 30 s |
| `check (windowed)` | 15 min 7 s |
| `check (game)` | 12 min 50 s |
| `check (gles)` | 3 min 54 s |
| `windows (tests)` | 16 min 57 s |
| `windows (render)` | 7 min 3 s |
| `windows (game)` | 7 min 46 s |
| `windows (host)` | 8 min 48 s |
| `windows-release` | 16 min 57 s |
| `compositors (sway)` | 14 min 41 s |
| `compositors (weston)` | 14 min 32 s |
| `compositors (mutter)` | 13 min 34 s |
| `compositors (kwin)` | 17 min 33 s |
| `compositors (x11)` | 15 min 53 s |

## Yuna in Weston's place

The series' compositor `yuna` ([ADR-0337](adr/0337-yuna-in-westons-place.md)), on 2026-12-24, on CI's
runner, at `d47965ab`, Yuna at `d1b9fe23`: the intervals between the starts of the `window` example's
frames, at most 240 a second, 590 of them after the first 10, by `scripts/frame-pacing.py`, drawn
with lavapipe; Weston's, on CI on 2026-11-11, is in
[M6d.6's table](#m6d6-the-series-of-headless-compositors).

| Compositor | Frames a second | Mean | Standard deviation | 99th percentile | Longest |
|---|---|---|---|---|---|
| Yuna | 234.04 | 4.273 ms | 0.606 ms | 8.318 ms | 8.743 ms |

Its median, 4.167 ms, is the refresh; about one frame in forty comes a whole refresh late, where
Weston's stayed within 0.1 ms. On the machine of 2026-12-18, another session building on it, it gave
234.84, then 144.35 frames a second: the load, not a figure to keep. The job took 14 min 28 s.

`scripts/start-times.sh` and `scripts/resources.sh` ran whole in Yuna that day, with few runs, on the
processor and, `--gpu`, on the RX 9070 XT for the first, on the RX 9070 XT alone for the second: no
figure of theirs is kept, the machine being neither calibrated nor at rest.

## M6d.7d1, uwui tested on macOS

How long CI's jobs took for M6d.7d1, on GitHub's hosted runners, on 2026-12-24, on `37ebb40f`: CI's
run 51566258763.

| Job | Time |
|---|---|
| `check (lint)` | 11 min 8 s |
| `check (headless)` | 14 min 11 s |
| `check (windowed)` | 12 min 52 s |
| `check (game)` | 11 min 28 s |
| `check (gles)` | 3 min 30 s |
| `windows (tests)` | 17 min 32 s |
| `windows (render)` | 5 min 12 s |
| `windows (game)` | 10 min 49 s |
| `windows (host)` | 8 min 25 s |
| `windows-release` | 17 min 22 s |
| `macos` | 5 min 15 s |

Every job stays within its limit of 20 minutes. `macos`, on macOS 15.8.3 and without a cache, passed
1,057 tests and left 3 aside, measures run by hand; the same command on `macos-26`, macOS 26.7.3, on
a throwaway branch that day, gave the same counts in 6 min 18 s. Both had waited 10 minutes for a
machine, and five other jobs asked of `macos-15` that day found none in 15 minutes.

## M6d.7d2a, one whole window on macOS

What the test `macos` of `uwui-desktop` wrote on GitHub's hosted Macs on 2026-12-24, twice on each
system, on a throwaway branch: macOS 15.8.3 and 26.7.3, virtual machines whose display is of 60 Hz at
a scale of 1, the example in a debug build. They tell that nothing holds the window, not how fast a
Mac is.

| What | macOS 15 | macOS 26 |
|---|---|---|
| Frames a second, a bar of progress moving | 60 | 60 |
| Frames a second while the border is dragged | 93 to 95 | 89 to 93 |
| Longest time without a frame while it is dragged | 27 ms | 33 ms |
| Longest time without a frame in the whole test | 27 ms | 179 to 196 ms |
| From the mouse over *Add* to its hover drawn | 23 to 53 ms | 39 to 41 ms |
| Drawn again after the device is lost | 0 to 36 ms | 39 to 48 ms |
| Drawn again after the surface is lost, tried again after one second by design | 1.0 s | 1.0 s |

On macOS 26, one stall of two frames comes each time about a second after the border is let go of; its
cause is not known ([`debt.md`](debt.md)). While the border is dragged, the display's ticks and the
window's new sizes both ask for a frame: hence more frames than refreshes.

How long CI's jobs took on GitHub's hosted runners, on 2026-12-24, on `459f4ecb`: CI's runs
51656588989 and 51656588975, the series'.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 50 s |
| `check (headless)` | 18 min 39 s |
| `check (windowed)` | 12 min 26 s |
| `check (game)` | 12 min 27 s |
| `check (gles)` | 3 min 9 s |
| `windows (tests)` | 17 min 13 s |
| `windows (render)` | 6 min 9 s |
| `windows (game)` | 7 min 13 s |
| `windows (host)` | 10 min 57 s |
| `windows (times)` | 4 min 31 s |
| `windows-release` | 10 min 48 s |
| `macos` | 10 min 49 s |
| `compositors (yuna)` | 13 min 35 s |
| `compositors (sway)` | 14 min 28 s |
| `compositors (mutter)` | 15 min 9 s |
| `compositors (kwin)` | 13 min 43 s |
| `compositors (x11)` | 17 min 18 s |

Every job stays within its limit of 20 minutes. In `macos`, the window's twelve tests took 400 s, one at
a time. The times of `macos` and `windows (host)` are those of their second attempt: no Mac was found
for the first within 19 minutes, and `windows (host)` failed once on a menu that this milestone does
not touch ([`debt.md`](debt.md)).

## M6d.7d2b, macOS's sizes and several windows

What the test `macos` of `uwui-desktop` wrote on GitHub's hosted Macs on 2026-12-25, on a throwaway
branch: macOS 26.7.3 and 27.0.1, as [M6d.7d2a](#m6d7d2a-one-whole-window-on-macos)'s, the example in a
debug build. Two runs on each, but for the second and the third lines, of one.

| What | macOS 26 | macOS 27 |
|---|---|---|
| Frames a second of two windows together, a bar of progress moving in each | 122 to 123 | 122 |
| Opened again from the Dock while no window is open, to its first frame | 100 ms | 113 ms |
| Longest time without a frame while the system animates full screen, there or back | 675 ms | 571 to 775 ms |
| Longest time without a frame while its button zooms the window | 24 to 27 ms | 25 to 47 ms |
| Frames in the momentum of a trackpad's scroll | 8 | 8 |
| Frames a second while the border is dragged | 89 to 91 | 84 to 88 |
| From the mouse over *Add* to its hover drawn | 30 to 39 ms | 30 to 39 ms |

While it animates full screen, macOS says that the window does not show, which then draws nothing.
Without a window, the application rests: none of its threads ran in 10 s.

On macOS 15.8.3, one run of the whole test then three of its part on the sizes: 124 frames a second of
two windows together against 61 of one, and 558 to 582 ms at most without a frame while the system
animates full screen.

How long CI's jobs took for M6d.7d2b, on GitHub's hosted runners, on 2026-12-25, on `27e71040`: CI's
runs 51718915484 and 51718915468, the series'. Every job stays within its limit of 20 minutes;
`windows (tests)` passed when run again, its test of the vertical blank failed once
([`debt.md`](debt.md)).

| Job | Time |
|---|---|
| `check (lint)` | 12 min 16 s |
| `check (headless)` | 13 min 53 s |
| `check (windowed)` | 15 min 31 s |
| `check (game)` | 9 min 27 s |
| `check (gles)` | 4 min 30 s |
| `windows (tests)` | 15 min 42 s |
| `windows (render)` | 5 min 12 s |
| `windows (game)` | 8 min 2 s |
| `windows (host)` | 10 min 15 s |
| `windows (times)` | 3 min 15 s |
| `windows-release` | 10 min 20 s |
| `macos` | 12 min 34 s |
| `compositors (yuna)` | 15 min 4 s |
| `compositors (sway)` | 14 min 18 s |
| `compositors (mutter)` | 15 min 38 s |
| `compositors (kwin)` | 14 min 23 s |
| `compositors (x11)` | 16 min 10 s |

On the branch's last commit, `ec1adbde`, the same day (CI's run 51753295432 and the series'
51753295364), `macos` took 15 min 31 s, and two jobs passed 20 minutes: `compositors (sway)`, 22 min
30 s, and `compositors (kwin)`, 21 min 29 s, their series alone 1,256 s and 1,203 s against 787 s and
786 s above. `main` at `1a48eee4`, without this milestone, took as long, minutes before:
`compositors (x11)` 23 min, `compositors (sway)` 22 min.

## What wakes a program at rest on macOS

Measured on 2026-12-25 on GitHub's hosted Macs, macOS 26.7.3, on throwaway branches from `47d940cd`:
each thread's time on the processor, asked every 20 ms and read some 40 to 50 ms apart; and the calls
of the threads that ran, read from within the program by a library that it loaded. The program is the
`application` example of uwui's desktop host, beside a bare window of AppKit's without uwui.

| What wakes it | When | Main thread, each time | The bare window too |
|---|---|---|---|
| AppKit writes the state of the windows (`NSPersistentUIManager`) | 15 s and 30 s after the launch, and after a window closed | 0.7 to 22 ms | yes |
| Core Animation tells that an image showed; `FramePacing` counts the images | about once a second for the 30 s after the launch, and once 30 s after a surface made again; once in 276 lives, without end (below) | none, up to 1.1 ms | yes |
| AppKit's timer that asks whether the program may quit quietly (`_updateCanQuitQuietlyAndSafely`) | 5 s after the launch, after a write of the state, and after a layout of the title bar | 0.1 to 0.5 ms | yes |
| A timer on the main dispatch queue, whose owner was not read | some 30 s after the launch | 0.06 to 0.3 ms | yes |
| A message of the window server's, which gives no event | one to three times in the first two minutes | 0.2 to 2.2 ms | yes |
| A preference changed, anywhere in the system | now and then | 0.5 to 3 ms | yes |
| Another program started or changed its name | now and then | 0.3 to 4 ms | yes |
| AppKit lays the title bar out again, as macOS tells its appearance again to every program | now and then, once in a program's life at most | 9 to 24 ms | yes |

A few wakes, of a system's worker alone or with the main thread, up to 1.8 ms, were not named: the
calls were over when read. None of the calls read came from a timer, a source or a thread of uwui's:
its observer of the main run loop, called each time that something else wakes the loop, saw that
nothing came and turned nothing. The reading library's own work is counted in these times.

uwui refuses the first alone since `45f16137`. With the state kept, AppKit wrote it in each of four
runs of the example; refused, in none of four. The test that reads the log for it passed on macOS 15
and 26, and failed on both with the refusal taken out. In the test of an application without a window
(`crates/uwui-desktop/tests/macos.rs`), the watch from 27 to 37 s after the window closed holds the
second write. What the main thread ran in it:

| | Runs | Least | Median | Most |
|---|---|---|---|---|
| CI's runs before, the state kept | 8 | 1.5 ms | 4.3 ms | 10.3 ms |
| Three rounds on two Macs, refused | 6 | 0.5 ms | 0.6 ms | 1.5 ms |

How often the tests of rest fail was not seen to change by that alone. On a new Mac, a watch made again saw something
run 4 times of 15 before, 3 of 13 after. The six rounds passed; so had 21 of CI's 27 runs before.

In those 27 runs, more ran where an agent is attached: in 18 of 33 watches made again, up to 28 ms,
against 6 of 32 elsewhere. It is also the first test to rest on each Mac. The two were then told apart,
the same clicks with an agent and without, each first on a Mac and each second: from 33 s to 125 s
after the launch, the program was woken so many times.

| | First on its Mac | Second |
|---|---|---|
| An agent attached | 5 | 1 |
| None | 4 | 3 |

Ten of the thirteen had a cause of the table above; the calls of two with an agent and one without
were over when read. No thread but the main one, AppKit's for events and the system's workers ran.
These are four lives: they show no part of the agent's, and do not prove that it has none.

*Ticks without end.* On 2026-12-27, 276 lives of the example and of a bare window with a Metal
layer, from `d16b7c62`, on hosted Macs, macOS 15 and 26.7.3, one at a time and four beside each other,
with Metal's validation of calls and without: the ticks of `FramePacing` ended 31 to 44 s after the
launch, for both programs, but in one life of the example on macOS 26, where they went on for the
190 s that it was watched. On macOS 26, Core Animation told what became of the last image some 30 to
34 s after it was given, by Metal's `addPresentedHandler`, in 37 lives of 38: in that one, never. Its
heap then held one `FPInFlightDrawableLifetime` and one `FPInFlightCommandBuffer`, of which the 34
lives read at rest held none. On macOS 15, the last image was told within 4 s, and the ticks went on
for as long as on macOS 26.

A longer interval for `FramePacing` changed nothing, asked by the program's defaults (six intervals,
up to a year) or by the variable that its own text names, `FRAMEPACING_AGGREGATION_WINDOW_IN_SECONDS`
(an hour). Nothing shows that it read either.

Until then, a test of rest asked for 6 s still, then for a watch of 10 s, made again three times at most: a
wake lost a whole watch. Since, it seeks 16 s in a row from whichever wake they follow, within the
same time. Played on 14 of the lives recorded above, from each second of each, the first failed 14
times of 1,180, the second none of 1,191. On the hosted Macs, 35 rests of 35 were then found, four
rounds of seven on macOS 26 and one on macOS 15, the longest in 62.5 s.

*Layers of windows closed.* On 2026-12-27, from `b9d4775e`, on four hosted Macs, macOS 15 and 26, a
layer stayed in memory after its window where its last image was let go of outside a pool of
autoreleased objects: each time where the program let go of it after Metal, seldom where Metal shows
it, three programs at once keeping the Mac busy. A bare program with a Metal layer did the same.

| Images shown by Metal, let go of | Layers closed | Left |
|---|---|---|
| after the pool, a bare program | 35,144 | 47 |
| after the pool, `uwui-desktop` until then | 31,344 | 32 |
| within it, a bare program | 100,056 | 0 |
| within it, `uwui-desktop` since | 80,536 | 0 |

## M6d.7e2c2, Windows' buttons and Snap Layouts

How long CI's jobs took for M6d.7e2c2, on GitHub's hosted runners, on 2026-12-24, on `c8b3cbfc`,
the code that its closing review read: CI's runs 51564003351 and 51564003367, the series'.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 20 s |
| `check (headless)` | 16 min 1 s |
| `check (windowed)` | 13 min 33 s |
| `check (game)` | 10 min 19 s |
| `check (gles)` | 3 min 47 s |
| `windows (tests)` | 11 min 42 s |
| `windows (render)` | 5 min 22 s |
| `windows (game)` | 7 min 40 s |
| `windows (host)` | 10 min 12 s |
| `windows-release` | 16 min 39 s |
| `compositors (yuna)` | 13 min 22 s |
| `compositors (sway)` | 14 min 38 s |
| `compositors (mutter)` | 17 min 11 s |
| `compositors (kwin)` | 14 min 42 s |
| `compositors (x11)` | 19 min 2 s |

Every job stays within its limit of 20 minutes, `compositors (x11)` the closest, which this
milestone does not touch: it took 23 min 19 s, and `compositors (yuna)` 20 min 5 s, on
`5c86a27d`, whose runs shared the runners with others. In `windows (host)`, the 21 tests of the desktop took
293 s, then the two of touch, the pen's among them, 19 s.

## M6d.9a3a2d, the author kept

How long CI's jobs took for M6d.9a3a2d, on GitHub's hosted runners, on 2026-12-24, on `51448e9d`:
CI's runs 51588851218 and 51588851253, the series'.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 38 s |
| `check (headless)` | 13 min 47 s |
| `check (windowed)` | 12 min 11 s |
| `check (game)` | 10 min 28 s |
| `check (gles)` | 3 min 51 s |
| `windows (tests)` | 17 min 25 s |
| `windows (render)` | 5 min 1 s |
| `windows (game)` | 7 min 31 s |
| `windows (host)` | 10 min 14 s |
| `windows-release` | 13 min 39 s |
| `macos` | 4 min 51 s |
| `compositors (yuna)` | 20 min 48 s |
| `compositors (sway)` | 16 min 21 s |
| `compositors (mutter)` | 15 min 55 s |
| `compositors (kwin)` | 17 min 9 s |
| `compositors (x11)` | 17 min 53 s |

`compositors (yuna)` passed the limit of 20 minutes. Its series took 1,165 s, against 714 s on
`main` the same day (run 51581176943): the same builds took about 1.5 times as long on that runner,
and the zone, which no cache held, was cooked again, in 163 s. No other job passed it.

## M6d.7c3b, the images' times on Windows

How long CI's jobs took for M6d.7c3b, on GitHub's hosted runners, on 2026-12-24, on `740f8e6d`,
the code that its closing review read: CI's run 51591799782 and Compositors' run 51591799724.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 30 s |
| `check (headless)` | 13 min 51 s |
| `check (windowed)` | 16 min 22 s |
| `check (game)` | 10 min 54 s |
| `check (gles)` | 4 min 29 s |
| `windows (tests)` | 14 min 49 s |
| `windows (render)` | 7 min 38 s |
| `windows (game)` | 7 min 47 s |
| `windows (host)` | 10 min 20 s |
| `windows (times)` | 3 min 54 s |
| `windows-release` | 16 min 46 s |
| `compositors (yuna)` | 14 min 24 s |
| `compositors (sway)` | 14 min 31 s |
| `compositors (mutter)` | 13 min 49 s |
| `compositors (kwin)` | 15 min 52 s |
| `compositors (x11)` | 15 min 29 s |

Every job stays within its limit of 20 minutes. `check (lint)` failed there on the link to this
section alone, which this section adds, and `macos` found no machine in 18 minutes. In
`windows (times)`, new here, the test of the images' times takes 4 to 5 s, each of its two runs.

No figure of a frame is kept: a hosted machine draws on its processor, where an image shows hundreds
of milliseconds after its present. `scripts/windows-host-times.ps1` measures them on a graphics card
([checks by hand](checks-by-hand.md)).

## M6d.9a3b1, an agent looks or acts

How long CI's jobs took for M6d.9a3b1, on GitHub's hosted runners, on 2026-12-24, on `511a42b5`:
CI's run 51624418522 and Compositors' run 51624418657.

| Job | Time |
|---|---|
| `check (lint)` | 9 min 25 s |
| `check (headless)` | 16 min 7 s |
| `check (windowed)` | 16 min 27 s |
| `check (game)` | 10 min 13 s |
| `check (gles)` | 3 min 45 s |
| `windows (tests)` | 15 min 3 s |
| `windows (render)` | 6 min 20 s |
| `windows (game)` | 8 min 1 s |
| `windows (host)` | 10 min 13 s |
| `windows (times)` | 4 min 21 s |
| `windows-release` | 11 min 10 s |
| `compositors (yuna)` | 17 min 10 s |
| `compositors (sway)` | 19 min 34 s |
| `compositors (mutter)` | 18 min 36 s |
| `compositors (kwin)` | 13 min 47 s |
| `compositors (x11)` | 15 min 44 s |

Every job stays within its limit of 20 minutes. `macos` found no
machine in 37 minutes, then in 15 more.

## M6d.9a3b2, the person's choice

How long CI's jobs took for M6d.9a3b2, on GitHub's hosted runners, on 2026-12-25, on `94bd0d68`:
CI's run 51714780100 and Compositors' run 51714780072. The test that failed under `windows (host)`,
of the cursor after a resize, is in [`debt.md`](debt.md).

| Job | Time |
|---|---|
| `check (lint)` | 8 min 27 s |
| `check (headless)` | 15 min 48 s |
| `check (windowed)` | 12 min 42 s |
| `check (game)` | 10 min 13 s |
| `check (gles)` | 4 min 1 s |
| `windows (tests)` | 17 min 55 s |
| `windows (render)` | 7 min 12 s |
| `windows (game)` | 5 min 54 s |
| `windows (host)` | 8 min 33 s, one test failed |
| `windows (times)` | 4 min 30 s |
| `windows-release` | 12 min 3 s |
| `macos` | 11 min 42 s |
| `compositors (yuna)` | 14 min 29 s |
| `compositors (sway)` | 19 min 11 s |
| `compositors (mutter)` | 15 min 19 s |
| `compositors (kwin)` | 17 min 20 s |
| `compositors (x11)` | 20 min 32 s |

`compositors (x11)` passed the limit of 20 minutes by 32 s; this milestone adds nothing to what it
runs but the prompt's choice clicked in the agents' test.

## F1, images that never queue up

What issue 38 was, then what [ADR-0344](adr/0344-images-that-never-queue-up.md) made of it. A
hosted machine's times say how far the images were behind, not how fast the engine is.

### The images that waited, on WARP

GitHub's hosted `windows-2025`, Direct3D 12 on WARP, on 2026-12-24, before F1 (`bd2f3c1a`, with a
count of the images presented that the GPU had not finished): each example ran for ten
seconds, was minimized for twelve, the GPU drawing on what waited, was shown again for five, its
images queueing up again, then was closed.

| Example | Present mode | An image took, median | Waits of 1 s in wgpu | Images unfinished, at most | Closed after |
|---|---|---|---|---|---|
| `widgets`, small window | Mailbox | 0.47 s | 0 | 2 | 1.1 s |
| `widgets`, small window | Fifo | 0.65 s | 0 | 2 | 1.5 s |
| `widgets`, 1920 × 1080 | Mailbox | 1.27 s | 13 | 15 | 19.1 s |
| `widgets`, 1920 × 1080 | Fifo | 1.28 s | 13 | 15 | 18.8 s |
| `interface`, small window | Mailbox | 1.12 s | 14 | 16 | 17.6 s |
| `interface`, small window | Fifo | 1.28 s | 13 | 15 | 19.0 s |
| `interface`, 1920 × 1080 | Mailbox | 3.48 s | 6 | 8 | 26.4 s |
| `interface`, 1920 × 1080 | Fifo | 2.32 s | 8 | 10 | 7.7 s |

The same day, on Linux, Lavapipe had finished each image as its present returned.

### `gpu_behind`, before and after

The test's three scenarios on the same kind of machine, two runs each; "before" is the test on the
engine of `main`.

| Scenario | Limit | Before | After |
|---|---|---|---|
| `input`, images of 1.74 to 1.77 s | 4 images' time | 9.5 and 8.8 s | 4.2 and 3.9 s |
| `input`, the longest that a move of the pointer waited to be heard, the window resized meanwhile | 0.5 s | 4.8 and 4.3 s | 16 and 33 ms |
| `minimized`, images of 1.68 to 1.80 s | 4 images' time | 14.1 and 14.6 s | 3.4 and 3.6 s |
| `stopped`, images of 3.78 to 3.86 s | 2.5 s | 44.7 and 44.0 s | 1.0 and 1.0 s |

The three scenarios take 50 s, which `windows (tests)` spends besides.

*Hunna Wood* there, one image of its zone taking 14 s, closed 25 s after it was asked, and within
1.1 s since; stopped by the editor's Play, it was ended by force after 12 s, and ends by itself in
3 s since, its run saved.

### A fast GPU

An RX 9070 XT and a Ryzen 7 7800X3D, not calibrated yet
([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)),
a window in a headless Yuna, Vulkan, a release build, on 2026-12-24, **disturbed**: other sessions
built on the machine, its load average between 24 and 34. No reference: the two columns compare
with each other alone, their runs taken in turn.

| Each image on the GPU | Asked | Without the bound | With it |
|---|---|---|---|
| 4 ms | as many as it can | 225 to 244 frames a second | 223 to 243 |
| 2 ms | 240 frames a second | 240.3 | 239.9 to 240.1 |

### A modest GPU

The graphics inside the same Ryzen 7 7800X3D (RADV, `RAPHAEL_MENDOCINO`), which no display uses, a
window in a headless Yuna drawn there too, Vulkan, a debug build, on 2026-12-24, **disturbed** as
above. Images of 0.19 s: 33 came in 6 s with the bound, 35 without. Images of 0.75 s: the run ended
1.06 s after its stop was asked, and the process at once.

### CI's jobs

On GitHub's hosted runners, on 2026-12-24, on `9ec445f3`, the code of this milestone: CI's run
51623398028 and Compositors' run 51623397921.

| Job | Time |
|---|---|
| `check (lint)` | 8 min 40 s |
| `check (headless)` | 18 min 55 s |
| `check (windowed)` | 12 min 55 s |
| `check (game)` | 10 min 15 s |
| `check (gles)` | 4 min 28 s |
| `windows (tests)` | 12 min 58 s |
| `windows (render)` | 6 min 6 s |
| `windows (game)` | 8 min 16 s |
| `windows (host)` | 10 min 10 s |
| `windows (times)` | 3 min 36 s |
| `windows-release` | 10 min 49 s |
| `compositors (yuna)` | 15 min 5 s |
| `compositors (sway)` | 19 min 17 s |
| `compositors (mutter)` | 13 min 57 s |
| `compositors (kwin)` | 13 min 49 s |
| `compositors (x11)` | 20 min 58 s |

`compositors (x11)` passed the limit of 20 minutes, as other jobs of the series did on days of slow
runners; it runs uwui's host, which this milestone does not touch. No other job passed it. `macos`
had found no machine when these were read.

## M7.1, an asset kind in one place

The cook of *Hunna Wood*'s zone, 172 assets, by the cooker of before the milestone (`99ff3124`) and
by the new one, on 2026-12-24, on the Ryzen 7 7800X3D. Other programs used 6 to 10 of the
machine's 16 threads meanwhile: **the times are disturbed**, and only the processor's work compares.
`perf stat` counts it, as the instructions that the cooker runs; the same cook gives the same count
to 0.01 % whatever else runs.

| What | Before | After |
|---|---|---|
| from nothing, instructions | 3,616.8 billion | 3,616.8 billion |
| from nothing, processor time, median of 2 | 339.2 s | 339.8 s |
| from nothing, time, 2 runs, disturbed | 43.5 and 63.2 s | 46.7 and 55.9 s |
| nothing to cook, instructions | 460.9 million | 462.7 million |
| nothing to cook, time, median of 10, disturbed | 0.12 s | 0.14 s |

With nothing to cook, the new cooker first took 476.3 million, 3 % more, all of it in reading the
meshes, whose reader the compiler no longer inlined. Its errors are now made out of line
(`Reader::malformed`). A game loads its meshes through the same reader; no game was measured.

### CI's jobs

On GitHub's hosted runners, on 2026-12-24, on `96a5f864`, the code of this milestone: CI's run
51637535640.

| Job | Time |
|---|---|
| `check (lint)` | 11 min 39 s |
| `check (headless)` | 12 min 34 s |
| `check (windowed)` | 12 min 28 s |
| `check (game)` | 14 min 41 s |
| `check (gles)` | 3 min 26 s |
| `windows (tests)` | 17 min 11 s |
| `windows (render)` | 6 min 38 s |
| `windows (game)` | 5 min 52 s |
| `windows (host)` | 10 min 8 s |
| `windows (times)` | 4 min 50 s |
| `windows-release` | 15 min 15 s |
| `macos` | 5 min 25 s |

Every job stays within its limit of 20 minutes. Compositors did not run: the milestone changes none of
the files that start it.

## H1, CI's Windows jobs

On GitHub's hosted runners, on 2026-12-25, on `a2e88127`: CI's run 51711521138, with what H1
adds to the desktop host's tests: the display's scale changed, and Alt+Tab over a covered window.

| Job | Time |
|---|---|
| `windows (tests)` | 14 min 53 s |
| `windows (render)` | 6 min 19 s |
| `windows (game)` | 6 min 13 s |
| `windows (host)` | 10 min 56 s |
| `windows (times)` | 3 min 57 s |
| `windows-release` | 17 min 24 s |

Each stays within its limit of 20 minutes. The desktop host's 23 tests took 320 s, the 2 of touch 29 s.

## Calibration, RX 9070 XT and Ryzen 7 7800X3D

On 2026-12-25, the first calibration of the *measuring machine*
([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md),
[ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md)): each benchmark built again at the commit
that recorded it on the reference pair, in release, rustc 1.99.0. Linux 7.3.9, Mesa 26.3.2 (RADV),
the GPU's memory mapped whole by the CPU, the owner's desktop at rest, no other session building;
offscreen, as the reference. Each figure is the median of its rounds, five for what draws, three for the
rest, one benchmark at a time. What draws ran at `profile_peak`, the core clock sampled between 2,343
and 2,377 MHz. A ratio below 1 counts as 1; where two commits give a benchmark's ratio, the larger
counts.

What it says:

- **The CPU** takes 1.16 times less at the median. What walks much memory gains most, up to 1.66
  times; laying text out gains 2 to 16 %. Four figures of 73 are slower, and count as 1,
  the nine frames that mix both processors apart.
- **The GPU's passes** gain nothing: every ratio of the scenes is below 1, and the interface's are
  0.79 to 1.03. The GPU's figures are therefore checked as they are.
- **Compiling** takes 1.04 to 1.43 times less, one step apart, which was disturbed.
- A benchmark without a ratio takes the largest of its kind: 1.03 for the GPU's time, 1.66 for the
  CPU's, 1.43 for compiling.

### The GPU's time

| Commit | Benchmark | Measure | Reference pair | Measuring machine | Its rounds | Ratio |
|---|---|---|---|---|---|---|
| `6fc0c78` | `render.instances.10k` | passes on the GPU, summed at 1280 × 800 | 151.6 µs | 250.2 µs | 250.0 µs to 250.5 µs | 0.61 |
| `6fc0c78` | `render.instances.10k` | passes on the GPU, summed at 1920 × 1080 | 220.5 µs | 414.7 µs | 414.2 µs to 414.8 µs | 0.53 |
| `6fc0c78` | `render.instances.10k` | passes on the GPU, summed at 3840 × 2160 | 637.0 µs | 1.73 ms | 1.73 ms to 1.73 ms | 0.37 |
| `6fc0c78` | `render.unseen.10k` | passes on the GPU, summed at 1280 × 800 | 113.5 µs | 162.3 µs | 162.2 µs to 162.6 µs | 0.70 |
| `6fc0c78` | `render.unseen.10k` | passes on the GPU, summed at 1920 × 1080 | 168.3 µs | 268.5 µs | 268.0 µs to 268.9 µs | 0.63 |
| `6fc0c78` | `render.unseen.10k` | passes on the GPU, summed at 3840 × 2160 | 480.3 µs | 1.30 ms | 1.29 ms to 1.30 ms | 0.37 |
| `6fc0c78` | `render.instances.100k` | passes on the GPU, summed at 1280 × 800 | 268.3 µs | 494.2 µs | 492.8 µs to 495.4 µs | 0.54 |
| `6fc0c78` | `render.instances.100k` | passes on the GPU, summed at 1920 × 1080 | 359.3 µs | 751.9 µs | 748.1 µs to 757.6 µs | 0.48 |
| `6fc0c78` | `render.instances.100k` | passes on the GPU, summed at 3840 × 2160 | 941.7 µs | 2.46 ms | 2.45 ms to 2.47 ms | 0.38 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the editor's screen at 1280 × 800 | 44.5 µs | 52.4 µs | 52.0 µs to 52.9 µs | 0.85 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the game's menu at 1280 × 800 | 30.7 µs | 32.3 µs | 32.2 µs to 32.4 µs | 0.95 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the editor's screen at 1920 × 1080 | 76.0 µs | 86.1 µs | 85.6 µs to 86.5 µs | 0.88 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the game's menu at 1920 × 1080 | 60.1 µs | 62.4 µs | 61.8 µs to 62.4 µs | 0.96 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the editor's screen at 3840 × 2160 | 274.7 µs | 315.8 µs | 315.2 µs to 317.5 µs | 0.87 |
| `6fc0c78` | `render.canvas` | canvas on the GPU, the game's menu at 3840 × 2160 | 223.7 µs | 228.5 µs | 226.9 µs to 228.9 µs | 0.98 |
| `5291eb1` | `render.canvas` | canvas on the GPU, the editor's screen at 3840 × 2160 | 258.7 µs | 294.0 µs | 293.6 µs to 295.1 µs | 0.88 |
| `5291eb1` | `render.canvas` | canvas on the GPU, the game's menu at 3840 × 2160 | 221.4 µs | 214.8 µs | 213.6 µs to 216.4 µs | 1.03 |
| `5291eb1` | `ui.draw.menu` | canvas on the GPU at 3840 × 2160 | 198.7 µs | 196.4 µs | 196.1 µs to 197.5 µs | 1.01 |
| `5291eb1` | `render.canvas` | what the interface adds to a frame over a view, on the GPU, the editor's screen at 3840 × 2160 | 260.4 µs | 330.2 µs | 324.7 µs to 337.4 µs | 0.79 |
| `5291eb1` | `render.canvas` | what the interface adds to a frame over a view, on the GPU, the game's menu at 3840 × 2160 | 222.2 µs | 229.9 µs | 216.5 µs to 236.6 µs | 0.97 |
| `5291eb1` | `ui.draw.menu` | what the interface adds to a frame over a view, on the GPU, at 3840 × 2160 | 199.4 µs | 208.4 µs | 200.8 µs to 214.0 µs | 0.96 |

### The CPU's time

A frame timed until the GPU finished it mixes both processors: its ratio serves it alone.

| Commit | Benchmark | Measure | Reference pair | Measuring machine | Its rounds | Ratio |
|---|---|---|---|---|---|---|
| `5b7b05d` | `world.children` | a parent of 10000 children emptied, once | 91.9 µs | 61.1 µs | 61.0 µs to 61.3 µs | 1.50 |
| `5b7b05d` | `world.children` | a parent of 20000 children emptied, once | 188.8 µs | 118.5 µs | 118.3 µs to 119.0 µs | 1.59 |
| `5b7b05d` | `world.placements` | 2000 placements resolved | 31.97 ms | 23.56 ms | 23.54 ms to 23.88 ms | 1.36 |
| `5b7b05d` | `world.placements` | 8000 placements resolved | 161.18 ms | 105.65 ms | 102.93 ms to 110.36 ms | 1.53 |
| `ad246f0` | `world.frame.100k` | `FrameBuilder::build` | 10.37 ms | 10.76 ms | 10.76 ms to 10.85 ms | 0.96 |
| `ad246f0` | `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved | 3.44 ms | 3.08 ms | 3.05 ms to 3.30 ms | 1.12 |
| `ad246f0` | `world.changes.100k` | 1 000 lights changed through `World::get_mut` | 8.6 µs | 13.7 µs | 13.0 µs to 13.9 µs | 0.63 |
| `ad246f0` | `world.changes.100k` | a reader that compares each light with its copy, the 1 000 found | 3.39 ms | 2.04 ms | 2.04 ms to 2.05 ms | 1.66 |
| `ad246f0` | `world.changes.100k` | a reader that asks for the lights changed since it last read, the 1 000 found | 18.2 µs | 13.8 µs | 13.5 µs to 14.1 µs | 1.32 |
| `ad246f0` | `world.changes.100k` | the same, the 1 000 side by side | 4.2 µs | 4.1 µs | 3.9 µs to 4.1 µs | 1.02 |
| `b5cb3fa` | `loading.textures` | cooked data opened | 23.6 µs | 22.1 µs | 21.8 µs to 26.6 µs | 1.07 |
| `b5cb3fa` | `loading.textures` | first frame that draws them whole, from the opening | 215.03 ms | 140.41 ms | 132.80 ms to 176.71 ms | 1.53 |
| `b5cb3fa` | `loading.textures` | CPU of `Renderer::render` while they load | 338.2 µs | 244.5 µs | 236.2 µs to 263.2 µs | 1.38 |
| `b5cb3fa` | `loading.textures` | CPU of `Renderer::render` once they are loaded | 342.3 µs | 309.2 µs | 283.6 µs to 335.1 µs | 1.11 |
| `b5cb3fa` | `loading.zone` | cooked zone opened | 59.8 µs | 54.6 µs | 54.0 µs to 55.3 µs | 1.10 |
| `b5cb3fa` | `loading.zone` | first frame that draws them whole, from the opening | 45.85 ms | 33.96 ms | 28.55 ms to 88.62 ms | 1.35 |
| `b5cb3fa` | `loading.zone` | CPU of `Renderer::render` while they load | 544.7 µs | 420.4 µs | 282.0 µs to 445.4 µs | 1.30 |
| `b5cb3fa` | `loading.zone` | CPU of `Renderer::render` once they are loaded | 407.3 µs | 322.1 µs | 317.6 µs to 336.9 µs | 1.26 |
| `97a0815` | `ui.text.labels.1k` | 1 000 labels laid out | 7.45 ms | 7.16 ms | 7.12 ms to 7.18 ms | 1.04 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2123 characters of english laid out | 357.9 µs | 346.7 µs | 346.1 µs to 349.3 µs | 1.03 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2025 characters of arabic laid out | 810.0 µs | 724.0 µs | 723.2 µs to 736.5 µs | 1.12 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2102 characters of hindi laid out | 868.9 µs | 776.0 µs | 771.7 µs to 791.3 µs | 1.12 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2028 characters of thai laid out | 576.6 µs | 541.3 µs | 540.9 µs to 541.4 µs | 1.07 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2026 characters of japanese laid out | 1.16 ms | 1.13 ms | 1.13 ms to 1.13 ms | 1.03 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2003 characters of chinese laid out | 490.1 µs | 466.2 µs | 461.3 µs to 469.5 µs | 1.05 |
| `97a0815` | `ui.text.paragraphs` | a paragraph of 2069 characters of emoji laid out | 621.9 µs | 606.3 µs | 581.9 µs to 607.7 µs | 1.03 |
| `97a0815` | `ui.text.paragraphs` | the English paragraph's lines broken again in another width | 71.4 µs | 69.7 µs | 66.0 µs to 70.0 µs | 1.02 |
| `97a0815` | `ui.text.raster` | a Latin letter rasterized at 14 pixels | 1.2 µs | 1.1 µs | 1.0 µs to 1.1 µs | 1.09 |
| `97a0815` | `ui.text.raster` | a Latin letter rasterized at 32 pixels | 1.9 µs | 1.5 µs | 1.4 µs to 1.5 µs | 1.27 |
| `97a0815` | `ui.text.raster` | a Latin letter rasterized at 64 pixels | 3.1 µs | 2.2 µs | 2.1 µs to 2.3 µs | 1.41 |
| `97a0815` | `ui.text.raster` | a Chinese character rasterized at 14 pixels | 4.0 µs | 2.9 µs | 2.7 µs to 2.9 µs | 1.38 |
| `97a0815` | `ui.text.raster` | a Chinese character rasterized at 32 pixels | 6.7 µs | 4.4 µs | 3.9 µs to 4.4 µs | 1.52 |
| `97a0815` | `ui.text.raster` | a Chinese character rasterized at 64 pixels | 10.9 µs | 9.9 µs | 9.1 µs to 10.2 µs | 1.10 |
| `97a0815` | `ui.text.raster` | an emoji rasterized at 14 pixels | 201.6 µs | 191.9 µs | 174.6 µs to 199.8 µs | 1.05 |
| `97a0815` | `ui.text.raster` | an emoji rasterized at 32 pixels | 262.9 µs | 226.5 µs | 225.8 µs to 234.5 µs | 1.16 |
| `97a0815` | `ui.text.raster` | an emoji rasterized at 64 pixels | 377.2 µs | 325.9 µs | 325.6 µs to 328.0 µs | 1.16 |
| `6fc0c78` | `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800 | 2.28 ms | 2.06 ms | 2.05 ms to 2.09 ms | 1.11 |
| `6fc0c78` | `render.instances.10k` | frame, until the GPU finished it, at 1280 × 800 | 2.65 ms | 2.41 ms | 2.40 ms to 2.44 ms | 1.10 |
| `6fc0c78` | `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080 | 2.23 ms | 2.11 ms | 2.10 ms to 2.11 ms | 1.06 |
| `6fc0c78` | `render.instances.10k` | frame, until the GPU finished it, at 1920 × 1080 | 2.62 ms | 2.72 ms | 2.72 ms to 2.72 ms | 0.96 |
| `6fc0c78` | `render.instances.10k` | CPU of `Renderer::render` at 3840 × 2160 | 2.40 ms | 2.10 ms | 2.09 ms to 2.10 ms | 1.14 |
| `6fc0c78` | `render.instances.10k` | frame, until the GPU finished it, at 3840 × 2160 | 3.23 ms | 4.04 ms | 4.01 ms to 4.05 ms | 0.80 |
| `6fc0c78` | `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800 | 1.65 ms | 1.19 ms | 1.18 ms to 1.19 ms | 1.39 |
| `6fc0c78` | `render.unseen.10k` | frame, until the GPU finished it, at 1280 × 800 | 1.80 ms | 1.36 ms | 1.35 ms to 1.37 ms | 1.32 |
| `6fc0c78` | `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080 | 1.34 ms | 1.24 ms | 1.23 ms to 1.24 ms | 1.08 |
| `6fc0c78` | `render.unseen.10k` | frame, until the GPU finished it, at 1920 × 1080 | 1.51 ms | 1.59 ms | 1.58 ms to 1.59 ms | 0.95 |
| `6fc0c78` | `render.unseen.10k` | CPU of `Renderer::render` at 3840 × 2160 | 1.42 ms | 1.25 ms | 1.25 ms to 1.27 ms | 1.14 |
| `6fc0c78` | `render.unseen.10k` | frame, until the GPU finished it, at 3840 × 2160 | 2.06 ms | 3.21 ms | 3.20 ms to 3.22 ms | 0.64 |
| `6fc0c78` | `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800 | 19.14 ms | 15.34 ms | 15.32 ms to 15.35 ms | 1.25 |
| `6fc0c78` | `render.instances.100k` | frame, until the GPU finished it, at 1280 × 800 | 19.85 ms | 15.95 ms | 15.93 ms to 15.97 ms | 1.24 |
| `6fc0c78` | `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080 | 21.34 ms | 13.96 ms | 13.95 ms to 14.00 ms | 1.53 |
| `6fc0c78` | `render.instances.100k` | frame, until the GPU finished it, at 1920 × 1080 | 22.09 ms | 15.03 ms | 15.01 ms to 15.07 ms | 1.47 |
| `6fc0c78` | `render.instances.100k` | CPU of `Renderer::render` at 3840 × 2160 | 21.42 ms | 14.10 ms | 14.05 ms to 14.15 ms | 1.52 |
| `6fc0c78` | `render.instances.100k` | frame, until the GPU finished it, at 3840 × 2160 | 23.30 ms | 17.07 ms | 17.06 ms to 17.19 ms | 1.36 |
| `6fc0c78` | `render.shaders` | pipelines made again, shaders unchanged | 11.92 ms | 7.88 ms | 7.83 ms to 7.90 ms | 1.51 |
| `6fc0c78` | `render.shaders` | pipelines made again after an edit of the scene's shader | 11.67 ms | 7.85 ms | 7.80 ms to 7.89 ms | 1.49 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1280 × 800 | 659.6 µs | 571.6 µs | 570.4 µs to 572.4 µs | 1.15 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1280 × 800 | 207.5 µs | 167.1 µs | 165.7 µs to 167.1 µs | 1.24 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 1920 × 1080 | 646.8 µs | 567.6 µs | 566.4 µs to 569.5 µs | 1.14 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 1920 × 1080 | 198.8 µs | 167.1 µs | 165.5 µs to 168.2 µs | 1.19 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the editor's screen at 3840 × 2160 | 647.5 µs | 568.0 µs | 566.7 µs to 570.6 µs | 1.14 |
| `6fc0c78` | `render.canvas` | CPU of `Renderer::draw_canvas`, the game's menu at 3840 × 2160 | 204.0 µs | 167.8 µs | 166.7 µs to 168.8 µs | 1.22 |
| `f70f42a` | `ui.tree.editor` | a frame after one value of the inspector changed | 3.74 ms | 4.08 ms | 4.06 ms to 4.08 ms | 0.92 |
| `f70f42a` | `ui.tree.editor` | a frame with nothing changed | 529.3 µs | 448.2 µs | 440.5 µs to 458.3 µs | 1.18 |
| `f70f42a` | `ui.tree.list.100k` | a frame scrolled by 7 pixels | 68.7 µs | 54.2 µs | 53.9 µs to 54.8 µs | 1.27 |
| `f70f42a` | `devui.world_panel.100k` | a frame after an entity was renamed | 1.66 ms | 1.46 ms | 1.43 ms to 1.47 ms | 1.14 |
| `f70f42a` | `editor.hierarchy.100k` | a frame scrolled by a row | 278.7 µs | 344.5 µs | 343.2 µs to 344.9 µs | 0.81 |
| `f70f42a` | `editor.hierarchy.100k` | a frame that runs a search | 5.54 ms | 5.39 ms | 5.38 ms to 5.41 ms | 1.03 |
| `f70f42a` | `editor.hierarchy.100k` | a frame after an entity was spawned | 1.16 ms | 957.3 µs | 926.6 µs to 1.00 ms | 1.21 |
| `f70f42a` | `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved | 3.97 ms | 3.06 ms | 3.05 ms to 3.08 ms | 1.30 |
| `f70f42a` | `world.save.100k` | save of 100000 entities | 7.01 ms | 5.50 ms | 5.50 ms to 6.12 ms | 1.27 |
| `f70f42a` | `world.undo.1k` | deleted then restored | 2.78 ms | 2.44 ms | 2.44 ms to 2.44 ms | 1.14 |
| `f70f42a` | `ui.text.labels.1k` | 1 000 labels laid out | 7.87 ms | 6.77 ms | 6.68 ms to 6.83 ms | 1.16 |
| `f70f42a` | `editor.window.zone` | a frame standing still, its CPU whole | 161.8 µs | 130.0 µs | 128.5 µs to 132.1 µs | 1.24 |
| `f70f42a` | `editor.window.zone` | a frame after the selection changed, its CPU whole | 183.3 µs | 160.0 µs | 157.2 µs to 161.1 µs | 1.15 |
| `f70f42a` | `editor.window.zone` | a frame after a step, its CPU whole | 471.6 µs | 435.1 µs | 431.2 µs to 448.5 µs | 1.08 |
| `f70f42a` | `editor.window.entities` | a frame standing still, its CPU whole, 10k | 198.6 µs | 147.8 µs | 147.1 µs to 149.8 µs | 1.34 |
| `f70f42a` | `editor.window.entities` | a frame after the selection changed, its CPU whole, 10k | 227.6 µs | 177.6 µs | 173.5 µs to 178.0 µs | 1.28 |
| `f70f42a` | `editor.window.entities` | a frame after a step, its CPU whole, 10k | 603.2 µs | 525.0 µs | 521.1 µs to 529.7 µs | 1.15 |
| `f70f42a` | `editor.window.entities` | a frame standing still, its CPU whole, 100k | 196.6 µs | 144.8 µs | 143.9 µs to 145.6 µs | 1.36 |
| `f70f42a` | `editor.window.entities` | a frame after the selection changed, its CPU whole, 100k | 229.7 µs | 175.9 µs | 174.9 µs to 178.0 µs | 1.31 |
| `f70f42a` | `editor.window.entities` | a frame after a step, its CPU whole, 100k | 598.7 µs | 523.3 µs | 519.1 µs to 526.8 µs | 1.14 |

### Compiling

`scripts/compile-times.sh` at `fb2be2ab`, the changes of [C1](#c1-after-ryzen-7-5800x) once committed;
7 runs of each change, 3 from nothing. The copy was built on btrfs, the reference's on ext4.
**Disturbed**: the session's own short commands ran beside it, so that the ranges of the small changes
are wide. The step slower than its reference counts as 1, to be taken again.

| Step | Reference pair | Measuring machine | Its range | Ratio |
|---|---|---|---|---|
| the workspace from nothing | 61.96 s | 45.23 s | 41.97 to 47.97 s | 1.37 |
| then the game's editor | 36.44 s | 28.26 s | one run | 1.29 |
| then the game as Play builds it | 1.83 s | 1.42 s | one run | 1.29 |
| then the examples' editor | 49.68 s | 34.80 s | one run | 1.43 |
| then its game as Play builds it | 2.30 s | 1.67 s | one run | 1.38 |
| a function's body changed in the game | 1.05 s | 0.78 s | 0.74 to 1.02 s | 1.35 |
| a function's body changed in `slime-world`, the game's editor | 1.71 s | 2.10 s | 1.29 to 3.79 s | 0.81 |
| then the game as Play builds it, after that change | 0.73 s | 0.57 s | 0.55 to 0.62 s | 1.28 |
| a function's body changed in `slime-world`, the examples' editor | 1.82 s | 1.75 s | 1.41 to 2.93 s | 1.04 |
| then its game as Play builds it, after that change | 0.86 s | 0.69 s | 0.64 to 1.87 s | 1.25 |
| a public function added to `slime-input` | 1.96 s | 1.68 s | 1.45 to 3.16 s | 1.17 |
| the game for shipping from nothing | 86.70 s | 62.49 s | 62.16 to 62.54 s | 1.39 |

### Why the GPU's scenes take longer

`render.unseen.10k` and `render.instances.10k` at `6fc0c78`, at 3840 × 2160, each pass timed apart by a
change not kept, medians of 30 frames:

| Scene | Setting | Shadows | Scene | Sky | Resolve | Bloom | Tone mapping |
|---|---|---|---|---|---|---|---|
| 10 000 cubes | four samples | 56.7 µs | 537.4 µs | 336.5 µs | 460.0 µs | 172.8 µs | 169.8 µs |
| 10 000 cubes | one sample | 59.6 µs | 157.6 µs | 51.6 µs | none | 176.7 µs | 168.8 µs |
| none in view | four samples | 72.0 µs | 172.0 µs | 242.7 µs | 459.0 µs | 179.1 µs | 168.8 µs |
| none in view | one sample | 74.8 µs | 42.2 µs | 60.8 µs | none | 162.9 µs | 167.9 µs |

- **Multisampling is most of it.** With one sample, the passes of the 10 000 cubes sum to 0.61 ms,
  against 1.73 ms with four; the RX 6900 XT took 0.64 ms with four.
- **The resolve is bound by memory.** It reads four samples of 8 bytes a pixel, 265 MB, in 460 µs:
  576 GB/s, what clpeak 3.1.0 measures of the card, 529 to 581 GB/s. With the clock on `auto`, it takes
  402 to 476 µs, while bloom and tone mapping follow the clock.
- **Two differences of the hardware fit that.** RADV gives no FMASK, which spares reading the samples
  of a pixel that are alike, to GPUs after RDNA 2 (`has_fmask` in Mesa 26.3.2's `ac_gpu_info.c`); and
  the last cache holds 64 MB, against 128 MB (AMD's specifications). Their shares were not measured,
  the RX 6900 XT being gone.
- **Ruled out:** the driver, Mesa 26.2.4, the reference's, giving the same times; the desktop, under
  0.2 % of the GPU; the card, which computes 35 TFLOPS at this clock.
- **Not explained:** that bloom, tone mapping and the interface gain nothing. No figure of each pass on
  the RX 6900 XT is left at this commit to compare with.

## M6c.6a1, levels of several files, Ryzen 7 7800X3D

On 2026-12-25, a release build: scene layout 1 at commit `2559dc5`, then layout 2. Other programs loaded
the machine, a load average of 40 to 90 on 16 logical CPUs. The instructions, which a load does not
change, compare the two; the times are the shortest of five runs or more of the same code, longer than
on a machine at rest.

| Instructions, counted by `perf stat -e instructions:u` | Layout 1 | Layout 2 |
|---|---|---|
| `world.placements`: 2 000 then 8 000 placements resolved, three times each | 5.57 G | 6.61 G |
| 10 000 entities created outside scenes, written | 0.36 G | 0.48 G |
| `slime-world`'s measurement of scenes, whole | 23.6 G | 25.6 G |

| Time | Layout 1 | Layout 2 |
|---|---|---|
| 1 000 placements of 10 entities, resolved | 55 ms | 85 ms |
| 1 000 placements of 10 entities, written | 56 ms | 65 ms |
| 1 000 placements of 100 entities, resolved | 296 ms | 392 ms |
| 1 000 placements of 100 entities, written | 478 ms | 519 ms |
| 10 000 entities created outside scenes, written | 20 ms | 25 ms |
| 80 000 entities created outside scenes, written | 271 ms | 371 ms |

The times come from `cargo test --release -p slime-world -- --ignored --nocapture what_resolving`. The
files written take 163 kB for the 1 000 placements, 137 kB in layout 1; 4.7 MB for the 80 000 entities,
4.5 MB in layout 1.

## M7.0b, the trial of physics and of the world's copies, Ryzen 7 7800X3D

On 2026-12-25, for [M7.0b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70b--the-trial): Rapier 0.36.1 (Apache-2.0) and Jolt 5.7.0 (MIT,
through a thin layer of C++ of the trial's own), on code that `main` never takes. It lives on the
branch `m7-0b`, in `trial/`, at commit `67b59e61`; it runs no CI. There, `LIMITS.md` holds each limit
and each question, committed before any run, and what changed since; `answers.txt` and `times.tsv` hold
the results, `review/` further probes. Linux 7.3.9, rustc 1.100.0, both libraries built for
`x86-64-v3`, Rust's code as a game ships, Jolt's without optimisation across its files, and in the mode
that each names for the same bits everywhere.

**The times are disturbed, and no reference.** The first ones measured faults of the trial's own, since
corrected. The second were taken while other programs worked: five rounds, of which each measure keeps
the three with the least load, 0 to 10 cores. They tell what is far from a limit, not what is near it.

How to read them:

- A limit comes from [the minutes of play](minutes-of-play.md#the-limits-that-come-out), given for the
  Ryzen 7 5800X; the tables give it divided by 1.66, the calibration's ratio.
- *Usual* is the median of a run's samples, *worst* their 99th percentile; each is the median of three
  rounds. The worst is judged: a frame is lost by its worst step. **Over** is a usual time over the
  limit too; **over at worst**, the worst alone, in every round taken. Both are a no. *Open* is a worst
  time that the rounds do not agree on: a busy machine lengthens the worst first. In L6, L14 and L15 a
  sample is a mean over the steps or sub-steps of one run, which hides the worst of them.
- What several threads take in L1 and L3, the million things and the game's state alone are from the
  first runs, on a quiet machine, `times-first.tsv`: the corrections made since do not touch them, but
  for Jolt, which they can only make faster.
- Every figure is from a cache of 96 MB: nothing here speaks for a small one.

The words of the trial: a *led* body goes where the game puts it and pushes the others (kinematic); a
*loose* one is moved by forces (dynamic); a *jointed* body is a person of 14 parts held by joints,
whose *motors* turn them towards a *clip*, a recorded movement; a *walker* is a capsule moved by casts,
which forces do not move (a character controller); a *swept* body is followed along its whole path
within a step, so that it passes through nothing (continuous collision).

What it says:

- **The same bits,** on one build and one platform: on 1 to 16 threads and after a restore, for both
  libraries, in single and double precision.
- **Neither library holds a large world's step on one thread,** by 1.4 times with Rapier and 2.4 times
  with Jolt, **nor its copy, nor 1,000 loose bodies.** On 8 threads the step passes with both.
- **A large world's copy is nearest with Jolt,** without the bodies that never move: 0.56 ms against
  0.48. Rapier's takes 2.9 ms: every body is copied, in some 30,000 allocations.
- **Jolt is ahead where the world is copied and run again; Rapier where many bodies are awake on one
  thread.** On 8 threads, that lead shrinks or turns.
- **A body at its own speed, struck by another,** breaks the rules of a blow in every way tried.

### The questions

*Double* is the library with positions in double precision; not named, it answers as in single.

| Question | Rapier | Jolt | Figures |
|---|---|---|---|
| Q1, a car of its own code, 1,020 sub-steps a second, within 10 cm of itself 16 times finer | Yes | Yes | 2.8 cm; 2.9 cm |
| Q2, the same car in a faster world of the library | Yes | Yes | 3.1 cm from its finest run in double precision, 13 cm from the one in single, which drifts by its rounding; double 3.6 cm. Jolt 4.8 cm, double 4.6 cm; but 32 cm from Rapier's finest run, for want of a force, below |
| Q3, the car meets the world once a step: loose bodies pushed, a wall not passed through | Yes | Yes | Launched at 83 m/s, both ways of making the car; it strikes the wall at some 67 m/s, slowed by the loose bodies. In one run in single precision, its farthest corner enters the wall, 1 m thick, by 1 cm with Rapier and 20 cm with Jolt, each turned another way; in the faster world, by 2 cm with both |
| Q4, a jointed body follows a clip, 5 cm and 10° | Yes | Yes | 99.1 % of steps, double 96.5 %; Jolt 99.5 % |
| Q5, struck, it gives way and rises | Yes | Yes | Back on the clip 1.4 s after it starts to rise; double and Jolt 1.1 s |
| Q6, Q17, a copy put back is exact, a body added since | Yes | Yes | Six scenes, each copied at two moments; Jolt also without the bodies that never move |
| Q7, eight steps again within a frame | Yes | Yes | L5 below |
| Q8, a body at a fifth of its neighbours' time keeps its path, 1 cm | Yes | Yes | Run one step in five: 0.9 cm and 0 at most. Its speed and pull written smaller instead: up to 12 cm and 54 cm |
| Q9, struck by a fast one | **No** | **No** | One step in five: momentum off by up to 186 %. Speed written smaller: the slow one leaves 5.8 times too fast. Its mass made five times larger too: 56 % too fast |
| Q10, two bodies held 6 steps go on with the same bits | **No** | **No** | Not one step the same, but 0.1 mm apart at most; the others undisturbed |
| Q11, a weaker pull of a body's own, 1 cm in 1 s | Yes | Yes | 0.2 cm; 0.8 cm |
| Q11, a "down" of its own, 1 cm in 1.5 s | **No** | **No** | 3.1 cm; 12 cm: a pull added step by step is not the exact curve, as in Q19 |
| Q12, one body put back and run again alone, 300 times | **No** | Yes | Touching nothing, the same bits 132 times of 272, 0.1 cm off at most, and 265 of 265. Something within reach, under 5 cm 24 times of 28, 8.4 cm at worst, and 35 of 35. From ten times as many starts and more, 62 of 67, and 396 of 396, 2.4 cm at worst |
| Q12, its time | **No** | Yes | L6 below; with the near ones alone, yes for both |
| Q13, loose bodies beside the copied world leave its hash alone | Yes | Yes | The two worlds share their shapes alone |
| Q13, 1,000 of them within the time | **No** | **No** | L13 below |
| Q13, the walls not held twice | **No** | **No** | Shapes are shared, but 18,000 walls' records take 30 MB more, and 8.9 MB |
| Q14, a large world's step and copy, one thread | **No** | **No** | L1 and L9 below; put back, L12, yes |
| Q15, the same hash on 1, 2, 4, 8 and 16 threads | Yes | Yes | Six scenes of 600 steps, 300 for the largest; 2D up to 8 threads |
| Q16, the same hash at 40 and 240 frames a second | Yes | Yes | Five scenes, presses given to steps: the frames then change nothing that a step reads. Read when a frame falls, 15 presses of 16 land on another step, and the hashes part |
| Q19, a ship at 3,000 m/s for 10 s, 1 cm | **No**; double yes | **No**; double yes | 1.0 m, double 0; Jolt 2.8 cm, double 0.04 cm |
| Q19, the same under a constant pull | **No** | **No** | Double too: 0.20 m and 0.82 m |
| Q19, a wall of 1 m struck at 300 m/s, not passed through | Yes | Yes | Of 50 starts, none; Jolt not swept, 35 |
| Q20, standing and walking on a truck that turns and brakes | Yes; double **no** | Yes | Walking, 3.5 cm from the same walk at rest, double 16 cm; Jolt 0.8 cm. Rapier's walker is carried by the trial: the library's own way leaves it 54 m behind |
| Q21, 2D | Yes | Yes | Rapier's own 2D; Jolt held to a plane, which it never leaves. The trial moves the box with its lift |
| Q22, jointed bodies far from the origin, 1 mm | **No**; double yes | **No**; double yes | Single: 1 cm and 0.7 cm at 10 km. Double: 0.1 mm at most, up to 10⁷ km |
| Q22, a loose heap there | **No** | **No** | At a hundred places from 1 m to 1,000 km, double: over 1 mm at 43 and at 23 of them, 8 mm and 11 mm at worst. A few boxes stand at a tie that any rounding tips |

- **Jolt loses a wheel's ray now and then,** where it meets the edge between two triangles: 1 to 3 in the
  650,000 of a finest run. The car casts it again a millimetre aside.
- **Jolt leaves out the gyroscopic force,** by which a body that spins turns its own axis, unless asked;
  Rapier and the car's own code have it, and the trial did not ask. With it, Q2's car ends 2.3 cm from
  Rapier's finest run, not 32, for 1 to 2 % more instructions. Of Q2, Q4, Q5, Q9 to Q12, Q19, Q20 and
  Q22, asked again, Q12 alone changes: one contact of 393, in 10,000 starts, ends 7.3 cm off.
- **The jointed body** is held at the pelvis and the chest, by 1,000 N at most each, and its feet never
  touch the ground: no balance was tried.

The dense arrays of a million things, which no library holds, answer apart:

- **Q14.** The step passes (L2). A copy kept up to date by what each step changes is exact, and so are
  eight steps run again once it is put back, the number of its step with it.
- **Q15.** The same hash on 2, 4, 8 and 16 threads and on the engine's pool, deferred changes included.
- **Q18, faster on every core.** On 4 cores, yes: 2.5 to 2.9 times, for 2.5 asked. On 8 threads, **no**:
  3.1 to 3.7, for 4 asked. The engine's pool of 16 threads gives 4.5 and 5.1 on the two heavier cases,
  3.2 on the lightest, a step of 0.29 ms.

### The times

In microseconds, usual / worst, on one thread unless said.

| Limit | What | Limit | Rapier | Jolt |
|---|---|---|---|---|
| L1 | A step, 20,000 bodies, 2,000 awake | 1,330 | **Over**, 1,887 / 2,315 | **Over**, 3,189 / 3,886 |
| L1 | The same, 4 threads on 4 cores | 1,330 | 943 / 1,286 | **Over at worst**, 1,206 / 1,460 |
| L1 | The same, 8 threads | 1,330 | 824 / 1,113 | 863 / 982 |
| L3 | A step, 5,000 bodies, 200 awake | 540 | 161 / 213 | 224 / 360 |
| L3 | The same, 4 threads on 4 cores | 540 | 135 / 196 | 101 / 142 |
| L3 | The same, 8 threads | 540 | 159 / 224 | 83 / 110 |
| L4 | A step and its copy, a small world | 180 | 77 / 97 | 51 / 59 |
| L5 | Put back, eight steps again, the present one | 1,750 | 691 / 725 | 436 / 479 |
| L6 | One body again alone, 209 others led | 54 | **Over**, 71 / 95 | 41 / 45 |
| L6 | The same, only those within 10 m led | 54 | 39 / 44 | 39 / 41 |
| L6 | A walker by casts alone, no body | 54 | 5 / 12 | 1 / 3 |
| L7 | A copy, a small world | 18 | *Open*, 11 / 19 | 10 / 14 |
| L8 | A copy, a world tried among thousands | 60 | **Over**, 78 / 236 | 33 / 39 |
| L8 | The same, without the bodies that never move | 60 | not tried | 19 / 23 |
| L9 | A copy, a large world | 480 | **Over**, 2,874 / 10,557 | **Over**, 824 / 2,052 |
| L9 | The same, without the bodies that never move | 480 | not tried | **Over**, 564 / 662 |
| L9 | The game's 8 MB alone | 480 | 283 / 373 | 130 / 270 |
| L11 | Put back, a small world | 30 | 12 / 16 | 10 / 14 |
| L12 | Put back, a large world | 15,000 | 2,814 / 10,112 | 1,056 / 3,734 |
| L13 | 1,000 loose bodies, a frame | 480 | **Over**, 894 / 1,170 | **Over**, 1,688 / 2,376 |
| L13 | 1,000 of them, 8 threads | 480 | **Over at worst**, 370 / 587 | **Over at worst**, 471 / 525 |
| L13 | 500 of them | 480 | **Over at worst**, 426 / 579 | **Over**, 822 / 1,130 |
| L13 | 500 of them, 8 threads | 480 | 242 / 346 | 247 / 280 |
| L13 | 250 of them | 480 | 209 / 306 | **Over at worst**, 394 / 578 |
| L14 | A sub-step of a car, among 31 | 4.2 | 1.3 / 1.9 | 1.4 / 2.0 |
| L15 | A sub-step of a car, alone, its own code | 7.8 | 1.3 / 2.0 | 1.4 / 2.2 |
| L15 | The same in a faster world of the library | 7.8 | 2.9 / 3.5 | 2.5 / 3.4 |
| Q21 | A step in 2D, 300 awake | 1,160 | 69 / 100 | 219 / 230 |
| Q21 | The same, 4 threads on 4 cores | 1,160 | 69 / 93 | 97 / 118 |

- **A library's share.** A game's rules take their part of a step: a library that takes more than half of
  a limit alone is over its share. At worst, both are in L1 on 8 threads, 1,091 and 951, and Jolt in
  L3, 356.
- **What leaves out the bodies that never move** saves here as the scene has them: 18,000 of 20,000. No
  body of the trial may fall asleep.
- **A car's cost** follows its rate: 17 sub-steps of one car take 23 µs a step, 7 sub-steps 10 µs. At
  420 a second the car stays within 9 cm of its finest run; at 240, 13 cm.
- **Rapier built with its threads** hands each step to another thread and waits, even asked for one, when
  it is called from outside its pool: a sub-step of L15's faster world then takes 6.8 µs, not 2.9.
  Called from inside the pool, it does not wait, and that sub-step takes 19 % more instructions.
- **Rapier's worst copies** are partly the trial's, which makes the new one before it drops the old.

A million things, 128 MB, 100,000 that move; the others looked at once in 5 s, or once a second:

| Limit | What | Limit | Once in 5 s | Once a second | Once in 5 s, the movers scattered |
|---|---|---|---|---|---|
| L2 | A step | 1,140 | 286 / 341 | 777 / 973 | 871 / 966 |
| L10 | A copy kept up to date at each step | 1,000 | 217 / 277 | 628 / 792 | **Over**, 1,339 / 1,639 |
| L10 | A copy of what three steps changed, disturbed | 1,000 | *Open*, 577 / 1,154 | **Over**, 1,415 / 2,084 | **Over**, 2,088 / 2,687 |
| L10 | A copy of what a second changed | 1,000 | **Over**, 3,715 / 4,392 | **Over**, 5,133 / 6,326 | **Over**, 6,716 / 7,369 |
| — | A whole copy, 22 GB/s | — | 5,717 / 6,614 | 5,698 / 6,124 | 5,712 / 6,669 |
| L12 | Put back whole | 15,000 | 5,711 / 6,295 | 5,676 / 5,938 | 5,702 / 6,580 |

A copy kept up to date is the last step's alone: once it is set aside, or written to a file, the next one
must catch up on all that changed since. Three steps fill a frame when that game runs at its fastest.

### The memory of a copy

| Limit | The world | Limit | The game's state | Rapier | Rapier, double | Jolt |
|---|---|---|---|---|---|---|
| — | Small | — | 100 kB | 118 kB | 175 kB | 15 kB |
| L16 | Tried among thousands | 1 MB | 600 kB | **1,017 kB** | not taken | 51 kB |
| L17 | Large, 20,000 bodies | 8 MB | 8 MB | **30.1 MB** | **47.1 MB** | **1.36 MB** |

The limit holds the game's state and the library's together: Jolt's large copy, 9.4 MB in all, is
over by the size of what the trial gave the game.

### What the modes cost

- **The same bits everywhere:** some 8 % of the large step with Rapier and 2 to 5 % with Jolt, against a
  build without it, where Rapier takes its wide instructions, which the mode forbids; nothing that
  shows in the small one.
- **Positions in double precision:** the large step takes 21 % more with Rapier, nothing that shows with
  Jolt; the copy, 1.6 times and 1.2 times the memory.

### What it does not say

- Windows, another build or another processor: no hash was compared across them here;
  [M7.0c](#m70c-the-same-bits-on-four-systems-hosted-machines) compared four systems.
- A cache smaller than 96 MB: the times of the copies, first, may be worse there.
- What a quiet machine gives where the table says *open*, and by how much a limit is missed.
- Whether other settings of either library would do better. The scenes, the car, the jointed body's
  motors and the layer over Jolt are the trial's own; a *no* is theirs too.
- Why the game's 8 MB, the same in both columns, take twice as long to copy beside Rapier.

To run it again, in `nix develop` on that branch: `trial/build-jolt.sh single double fast`;
`trial/run.sh single check jolt q6`, for a question; `trial/take-times.py out.tsv 5`, then
`trial/sum-times.py out.tsv`, once `run.sh` has made its four builds.

## M7.0c, the same bits on four systems, hosted machines

On 2026-12-25, for [M7.0c](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70c--the-contracts-decided) and
[ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md): M7.0b's trial, changed and thrown away,
on GitHub's machines `ubuntu-24.04` (x86-64), `ubuntu-24.04-arm`, `windows-2025` (x86-64, MSVC) and
`macos-15` (ARM). Rapier 0.36.1; Jolt 5.7.0 and its commit `cdd8a157201f`; each in its mode of the same
bits, in single and double precision. **No time was measured:** a hosted machine tells none.

Six scenes, on one thread and on four, 600 steps, their hashes compared at several steps, 84 in all. Jolt
5.7.0 did not run on Linux on ARM; its commit ran on the four.

| The mathematics of the simulation | Against Linux on x86-64 |
|---|---|
| The system's functions | Every system differs: 64 to 68 hashes on Windows, 60 to 68 on macOS, 10 on Linux on ARM |
| The crate `libm`'s, with `glam`'s vector instructions | Windows is the same; ARM differs on 10 |
| The crate `libm`'s, with `glam`'s plain arithmetic | **Every hash the same**, by both libraries, in both precisions |

Function by function, over 22 lines of results: the square root and the multiply and add in one operation
are the same everywhere; the 18 lines of the others differ between systems, 4 of them between Linux on
x86-64 and on ARM; those of `libm` are the same everywhere.

Rays cast far from the origin, in double precision, on 20,000 slanted ones for each distance:

| Distance from the origin | Lost by Jolt 5.7.0 | By `cdd8a157201f` | By Rapier |
|---|---|---|---|
| Up to 1,000 km | none | none | none |
| 10,000 km | 1,053 | none | none |
| 10 million km | 14,993 | none | none |

No swept body passed through a wall, at any distance, in any version.

Not said: what `libm` and plain arithmetic cost in time, which
[M7.2b2a](#m72b2a-slime-math-beside-glam) measures first; x86-64 on macOS; a graphics
card's results, which no simulation reads.

## M6d.9a3b3, what a proposal costs

On 2026-12-25, for [M6d.9a3b3](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3b3--previews-in-the-editor), a Ryzen 7 7800X3D, a release
build, medians of 11, by `slime-editor`'s test `proposals_timed`
(`cargo test --release -p slime-editor --lib proposals_timed -- --ignored --nocapture`). **Disturbed:**
other sessions built meanwhile, the machine's load between 19 and 24 on its 16 threads; the times on a
quiet machine are lower.

On the editor's thread, in a level whose entities each hold a name and a transform:

| Entities | `World::copy`, with its release | A proposal of 1 command checked | Of 1,000 or 1,024 | A look tried again, 1 command | 1,000 or 1,024 |
|---|---|---|---|---|---|
| 1,000 | 0.23 ms | 0.22 ms | 9.0 ms | 0.20 ms | 9.4 ms |
| 10,000 | 3.7 ms | 1.8 ms | 11 ms | 1.8 ms | 12 ms |
| 100,000 | 43 ms | 27 ms | 37 ms | 27 ms | 36 ms |

The copy alone was timed first, its memory not touched yet; each proposal checked after it copies the
world too, in memory that the process had already.

A check may take 50 ms past the copy, a look tried again twice that. After each, the next of its kind
waits nine times as long as it took: proposals take a tenth of the editor's time at most, and a look
that follows the level another. The edits wait for neither. Without a look open, a proposal that waits costs nothing.

## M7.2a, the simulation's host apart

*Hunna Wood* before the milestone (`1b75d580`) and after it (`f4b8cb21`, but the corrections of its
review), on 2026-12-25, on the Ryzen 7 7800X3D and the RX 9070 XT, in a headless Yuna on the GPU.
Other sessions built meanwhile, the load between 7 and 50 for 16 threads: **the times are
disturbed**, and only the processor's work compares. The two programs ran in turns.

| What | Before | After |
|---|---|---|
| to the zone drawn, instructions, median of 5 | 5,732 million | 5,735 million |
| 600 frames, the start included, instructions, median of 5 | 8,221 million | 8,216 million |
| the first image, median of 60, disturbed | 142.8 ms | 141.0 ms |
| time to control, the zone drawn, median of 60, disturbed | 396.9 ms | 416.6 ms |
| the same, another series of 60, disturbed | 420.9 ms | 383.3 ms |
| a frame, median of 8 runs' medians, disturbed | 936 µs | 917 µs |
| of it, the fixed step | 14.9 µs | 13.7 µs |
| of it, the update | 1.3 µs | 1.3 µs |

The time to control changed sign between series: by 3 to 39 ms more in three, by 38 ms less in the
fourth, medians compared. Its spread, 270 to 840 ms, is the machine's; the instructions say that the
work is the same.

What a clean build compiles, and how long it takes, disturbed:

| What | Crates | Debug | Release |
|---|---|---|---|
| `slime-sim` | 28 | 7.4 to 13.6 s, 3 builds | 9.2 to 16.8 s, 3 builds |
| `slime-app` | 201 | 53.3 s, 1 build | 59.0 s, 1 build |

Not measured: the time to control and a frame on a machine at rest; the game on Windows.

## M6c.6a2a, a level of several files saved, Ryzen 7 7800X3D

On 2026-12-25, a release build: a level of posts, each a `Name` and a `Transform` under the root, in one
file, then cut in sixteen parts. Other sessions built meanwhile, the load near 30 for 16 threads, and
shared the disk: **the times are disturbed**, each the shortest of two runs of ten or more. A save forces
its journal and its files to the disk, whose wait can be several times the figures below.

| Time | 1 600, one file | 1 600, 16 parts | 16 000, one file | 16 000, 16 parts |
|---|---|---|---|---|
| opened, its journal started | 42 ms | 51 ms | 560 ms | 548 ms |
| a step, journaled | 0.04 ms | 0.04 ms | 0.05 ms | 0.05 ms |
| saved, one entity changed | 13 ms | 12 ms | 164 ms | 121 ms |
| saved, an entity of each part changed | 13 ms | 41 ms | 164 ms | 210 ms |
| saved, nothing changed | 13 ms | 10 ms | 165 ms | 112 ms |

A save writes the whole level in memory to know which files changed, which is most of its time; it then
writes those files alone. A level of one file is written at each save, as before. The entities of one
part moved to another in one step take 0.9 ms for 100 of 1 600, 65 ms for 1 000 of 16 000: the number
moved, times what the root holds.

The times come from `cargo test --release -p slime-editor --test files -- --ignored --nocapture what_a`.
Not measured: a machine at rest, Windows, and the editor before the milestone.

## M7.2b1, input to present, before and after

On 2026-12-25, on the measuring machine, a Ryzen 7 7800X3D and an RX 9070 XT through RADV, its clock at
`auto`: release builds of `main` at `294de1df`, before, and of M7.2b1 at `37ea8c12`, after, each given a
person's input by `scripts/input-to-present.sh --gpu --programs <directory>` in a headless Yuna whose
output refreshes at 240 Hz. **Disturbed:** other sessions built and tested all along; the last column
gives how busy the processor was over the run, what is measured included. The runs were taken in turns,
in the order of the table. Median and 99th percentile, in milliseconds:

| Run | *Hunna Wood*, apart | in a row | The editor, apart | in a row | Processor busy |
|---|---|---|---|---|---|
| before, 1 | 9.1, 34.1 | 14.6, 21.5 | 1.4, 20.3 | 14.3, 55.4 | 13 to 99 % |
| after, 1 | 10.4, 21.9 | 15.0, 20.9 | 1.3, 744.1 | 13.1, 27.5 | 37 to 99 % |
| before, 2 | 6.6, 9.5 | 16.6, 20.6 | 1.0, 17.0 | 11.5, 17.2 | 12 to 95 % |
| after, 2 | 9.8, 26.9 | 16.4, 20.1 | 1.9, 76.2 | 16.1, 19.8 | 38 to 99 % |
| after, 3 | 7.7, 11.7 | 16.6, 17.2 | 1.0, 18.1 | 13.0, 13.2 | 23 to 63 % |
| before, 3 | 11.0, 14.4 | 13.8, 17.7 | 1.1, 3.9 | 16.6, 18.1 | 13 to 88 % |
| after, 4 | 8.2, 83.6 | 15.0, 33.3 | 1.4, 42.3 | 12.6, 19.0 | 19 to 97 % |
| before, 4 | 14.8, 20.2 | 14.5, 24.3 | 1.3, 64.3 | 11.9, 18.4 | 33 to 99 % |

What it says: no difference shows between before and after, whose runs overlap in each column. In
*Hunna Wood*, the medians of the inputs apart go from 6.6 to 14.8 ms before, from 7.7 to 10.4 ms after: an
input every 100 ms falls each time at the same place of a frame, six images later, so that a run's median
is mostly where it began. The 99th percentiles follow the load. A smaller difference than these gaps
would not be seen; to be taken again on a machine at rest before a budget is judged by it.

What it does not say: when a press acts. The interval ends at the next image, whether or not a step read
the press; the steps' wait is worked out apart, in
[ADR-0381](adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md#consequences).

The same day, on the same machine, as loaded: 4,096 entities deleted in one frame from a world of 100,000
where a component type may refer to an entity
(`cargo test --release -p slime-world --test commands -- --ignored`): 9.9 s through `World::apply`, which
records what would undo each, 2.6 ms through `World::carry_out`, which a run uses.

## M6d.8a2, X11's clipboard

A text given to another program, read from one, and copied then pasted within one program, under Xvfb,
on 2026-12-25, on the Ryzen 7 7800X3D: five runs of the release build of `uwui-windowing`'s test
`x11_clipboard`, `a_text_longer_than_the_largest_request_goes_both_ways`, from the request to the whole
text. The other program is the test's. **Disturbed:** other sessions built meanwhile, the load between
32 and 34 for 16 threads.

| What | Size | Time, five runs |
|---|---|---|
| Given, in even pieces of at most 390 KiB | 17,777,212 bytes | 47 to 81 ms |
| Read, in pieces of 1 MB, the other program's | 16,777,216 bytes | 82 to 115 ms |
| The program's own, copied and pasted | 16,777,216 bytes | 49 to 74 ms |

Xvfb's largest request is 16,777,212 bytes. The run's end, once, in a debug build: 206 ms after a fresh
copy, 0.6 ms long after one, 58 ms with a clipboard manager that takes the text, 1.000 s with one that
says nothing.

With programs that people use, by hand, on the same day, under Xvfb: xclip, Tk, GTK 3.24.52 and Qt 6 read
a text of 3 MB whole, and theirs was read whole. GTK 4.24.1, ten times on each of seven
lengths from 399,361 bytes to 16 MiB, the program at rest then drawing: whole 140 times of 140
([ADR-0384](adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)).

Not measured: a graphics card's X server, Xwayland, and a machine at rest.

## Debug builds with line tables only, Ryzen 7 7800X3D

`cargo test --workspace --no-run` from an empty target directory, in the Nix shell, with mold, at
`c2e299e1`, on 2026-12-26; one run of each, the machine otherwise at rest. The two disks are
btrfs without compression.

| Debug information of the workspace's crates | First disk | Second disk | Processor | `target` |
|---|---|---|---|---|
| Whole, as before | 109.5 s | 182.7 s | 1,114 and 1,047 s | 26.8 GB |
| Line tables only | 88.0 s | 135.2 s | 921 and 899 s | 15.4 GB |
| None | 60.6 s | not measured | 881 s | 12.1 GB |

`build-override` kept `debug = true` in these runs; [ADR-0385](adr/0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md)
gives it the line tables too, which was not timed apart.

## M6d.9b2, the declared actions as tools

The start of the engine's MCP server, then of the `editor` example without a window through it, on the
yard, on 2026-12-26, on the Ryzen 7 7800X3D: release builds, 40 runs of each in five series, before
and after in turn, the load between 5.2 and 5.6 for 16 threads. Before is `d3fbc7a5`, whose tools are
`list_operations` and `run_operation`; after is M6d.9b2's tree, with `list_actions` and `run_action`. Each
figure is a median, with the quartiles where they differ from it.

| What | Before | After |
|---|---|---|
| Server started and initialized | 1.36 ms (1.31 to 1.44) | 1.38 ms (1.34 to 1.44) |
| Its tools listed, since the start | 1.67 ms (1.62 to 1.76) | 1.70 ms (1.65 to 1.76) |
| The tools' list | 30,716 bytes | 32,886 bytes |
| The server's memory (Pss) | 4.88 MiB | 5.13 MiB |
| `start_game` answered, the editor listening | 1.94 ms (1.87 to 1.99) | 1.96 ms (1.88 to 2.05) |
| The editor's actions listed | 16.1 ms (15.9 to 16.3) | 16.3 ms (15.9 to 16.5) |
| Their list, as the agent reads it | 3,403 bytes | 1,898 bytes |
| The editor's memory (Pss) | 12.77 MiB | 13.00 MiB |

The start is the same within its spread. The list waits for the editor's next frame, which its run
without a window paces. The tools' list grows by the two tools' results, told in their descriptions,
and by MCP's hints; 100 of its bytes, which say more of what is refused, came after the runs.

The feature `agents` adds 1,026.5 KiB, 6.9 %, to `uwui-desktop`'s `application` example, a release
build stripped: from 15,338,560 to 16,389,728 bytes.

## M6d.8b, a key of an input method, Ryzen 7 7800X3D

Without a window, in a release build, on 2026-12-26: 300 edits of an input method, two that compose
and one that commits in turn, in a field of several lines; the edit with the interface's next frame,
then what the desktop host reads and copies of the field to tell the method. Three runs, the median
one by its median, on a machine that other sessions kept busy (a load of 14 to 18 on 16 threads): the
figures are upper bounds. The program that measured was thrown away.

| Field | Edit and frame, median | 99th percentile | Told to the method, median | 99th percentile |
|---|---|---|---|---|
| 100 bytes | 0.09 ms | 0.16 ms | 1.0 µs | 5.7 µs |
| 8,000 bytes | 1.91 ms | 2.41 ms | 8.4 µs | 12.6 µs |
| 100,000 bytes | 23.3 ms | 47.8 ms | 11.3 µs | 16.4 µs |

The method costs a field nothing to speak of. The edit is the layout of the whole text again, as for
any key ([`debt.md`](debt.md)).

The series' tests of the desktop host, `rest`, take 132 s in Yuna, for a limit of 180 s; the example,
composing in a field, asks no frame and wakes for nothing while watched at rest, in Yuna, sway and KWin.

CI's jobs on 2026-12-26, on the pull request (`faf171d9`) then on `main` (`ad0b9897`), the same code:

| Job | Pull request | `main` |
|---|---|---|
| `check (headless)` | 13 min 18 s | 15 min 3 s |
| `check (windowed)` | 13 min 22 s | 12 min 14 s |
| `check (game)` | 12 min 52 s | 10 min 4 s |
| `check (lint)` | 10 min 16 s | 10 min 17 s |
| `windows (tests)` | 16 min 44 s | 16 min 53 s |
| `windows-release` | 18 min 13 s | 12 min 58 s |
| `macos` | 14 min 36 s | 15 min 6 s |
| `compositors (yuna)` | 18 min 28 s | 18 min 42 s |
| `compositors (sway)` | 20 min 12 s | 16 min 29 s |
| `compositors (kwin)` | 18 min 42 s | 15 min 19 s |
| `compositors (mutter)` | 15 min 30 s | 13 min 49 s |
| `compositors (x11)` | 21 min 7 s | 16 min 54 s |

Two passed the limit of 20 minutes on the pull request, `x11` among them, which runs none of the new
tests: the runners' speed, as before ([`debt.md`](debt.md)). The input method's tests take 16 s in
sway's.

## U1, two faults of uwui: CI's times

The frame's figures are in uwui's own
[`docs/measurements.md`](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#what-a-clip-hides-left-out-of-the-display-list-2026-12-26).

CI's jobs on 2026-12-26, on the pull request (`19234173`) then on `main` (`49153dbc`), the same code:

| Job | Pull request | `main` |
|---|---|---|
| `check (headless)` | 15 min 15 s | 13 min 1 s |
| `check (windowed)` | 13 min 1 s | 12 min 10 s |
| `check (game)` | 10 min 9 s | 9 min 20 s |
| `check (lint)` | 10 min 20 s | 11 min 41 s |
| `windows (tests)` | 16 min 35 s | 18 min 13 s |
| `windows (host)` | 10 min 59 s | 11 min 14 s |
| `windows-release` | 13 min 18 s | 17 min 54 s |
| `macos` | 14 min 29 s | 15 min 16 s |

The others take under 7 minutes; none passed the limit of 20.

## M6d.8c, a key of Windows' input method, Ryzen 7 7800X3D

What the layer keeps of a field for TSF (ADR-0389), alone, without Windows, in a release build, on
2026-12-26: a key that composes, its edit told to the host, then the host's word taken, in a field of
which 8,000 bytes are told. A key takes 16 to 21 µs, 54 µs at worst. The program that measured was
thrown away.

What TSF and the methods take is theirs, and was not measured: a hosted machine tells no speed.

On those machines, the 18 tests of `tsf` take about 2.2 s, and the one that types with Microsoft's
Japanese method 5 to 8 s.

CI's jobs on 2026-12-26, on the pull request (`8841c018`) then on `main` (`7e9e87ff`), the same code:

| Job | Pull request | `main` |
|---|---|---|
| `check (headless)` | 12 min 17 s | 15 min 14 s |
| `check (windowed)` | 12 min 31 s | 13 min 11 s |
| `check (game)` | 9 min 23 s | 12 min 51 s |
| `check (lint)` | 13 min 1 s | 8 min 30 s |
| `windows (host)` | 9 min 42 s | 10 min 52 s |
| `windows (tests)` | 16 min 16 s | 17 min 52 s |
| `windows-release` | 17 min 58 s | 17 min 40 s |
| `macos` | 14 min 32 s | 15 min 30 s |
| `compositors (yuna)` | 16 min 50 s | 19 min 3 s |
| `compositors (sway)` | 19 min 20 s | 16 min 31 s |
| `compositors (kwin)` | 14 min 2 s | 13 min 49 s |
| `compositors (mutter)` | 16 min 25 s | 15 min 12 s |
| `compositors (x11)` | 16 min 39 s | 18 min 3 s |

All within the limit of 20 minutes. The new tests run in `windows (host)`.

## M6d.8d, screen readers in uwui's desktop host

What AccessKit's adapters, always there, cost the `application` example, on 2026-12-26, before the choice
to have them always (ADR-0397): two builds of it, without and with, started twelve times each in turn, in
release.

Linux, Ryzen 7 7800X3D, in a headless sway at 1920x1080 and 240 Hz, drawn by lavapipe, the machine at rest:

| | Start | Memory (Pss) | Threads | Wakes in 5 s at rest |
|---|---|---|---|---|
| No session bus | 35.2 → 35.6 ms | 35.5 → 36.2 MB | 36 → 36 | 0 → 0 |
| A bus, no reader | 35.1 → 35.2 ms | 35.3 → 36.3 MB | 36 → 38 | 0 → 0 |
| AT-SPI on | 35.0 → 35.4 ms | 35.1 → 37.2 MB | 36 → 38 | 0 → 0 |

Windows, a hosted `windows-2025` on WARP, which tells no speed of a real machine: start 110.8 → 112.9 ms,
within runs of 103 to 133; private memory 89.9 → 90.9 MB; threads 13 → 21; no processor time in 10 s at rest.

| Build | Linux | Windows |
|---|---|---|
| Program, stripped on Linux | 15.5 → 19.3 MB | 14.92 → 15.38 MB |
| Crates | 141 → 209 | 128 → 133 |

A very large window, its rows all in the tree, in release on the Ryzen 7 7800X3D, one run: what
`ScreenReaderTree::update` takes to translate, then AccessKit to take in, on the interface's thread:

| Elements | The whole tree, once as a reader comes | One element changed |
|---|---|---|
| 1,000 | 0.57 + 0.37 ms | 1.6 + 1.4 µs |
| 10,000 | 6.6 + 3.5 ms | 3.8 + 3.2 µs |
| 50,000 | 29.3 + 17.6 ms | 7.4 + 6.6 µs |

CI, on GitHub's machines, on 2026-12-27, the milestone's last two runs beside the two of `main` before it:

| Job | Before | After | Of it, the readers' checks |
|---|---|---|---|
| `check (windowed)` | 12 and 13 min | 14 and 14 min | 29 s |
| `windows (host)` | 10 and 11 min | 12 and 13 min | 45 s |
| The series' five, the longest | 19 and 19 min | 23 and 23 min | 14 to 21 s |

The two longest passed the 20 minutes aimed at, on two different jobs. In the first, X11's, 28 crates were built
twice, 74 s, then no more: the next took 16 min. In the second, sway's, the same builds took 40 % longer than in the
run before, on a slower machine.

## uwui's canvas drawn by Vulkan itself, RX 9070 XT

What drawing without wgpu gains (ADR-0400), on 2026-12-27: `crates/uwui-render/tests/canvas_times.rs`, in
release, on a Ryzen 7 7800X3D and an RX 9070 XT under Mesa's RADV. The canvas is a full 4K screen of an
application, 1,960 items in 40 draws, glyphs mostly. Four runs of each path, in turn, each once the processor
and the GPU had been quiet for six seconds. The middle of the four:

| | With wgpu | By Vulkan itself |
|---|---|---|
| First image, from the program's start of the GPU | 29 ms, from 28 to 50 | 22 ms, from 22 to 26 |
| At 120 images a second: recorded and submitted | 500 µs, 99 % within 674 | 312 µs, 99 % within 400 |
| At 120 images a second: the processor's time, an image | 510 µs | 318 µs |
| Eight images at a time: recorded and submitted | 143 µs | 44 µs |
| Eight images at a time: the processor's time, an image | 148 µs | 47 µs |
| Eight images at a time: in all, an image | 162 µs | 87 µs |
| The GPU's time, an image, its pass alone | 50.0 µs | 50.3 µs |
| Memory (resident) | 65 MB | 57 MB |

- The GPU does the same work by both paths. What is gained is the processor's time, a third of it when an image
  is due every 8 ms, two thirds when the queue is kept full.
- On the integrated GPU of the same processor, three runs of each path: the GPU takes 3.02 ms an image by both;
  the processor, at 120 images a second, 189 µs with wgpu and 67 by Vulkan itself.
- An image costs more at 120 a second than without a pause: the processor and the GPU slow down between two.
  The GPU's time is read with the queue full alone, since a GPU that waits lowers its clock.
- Checking each index that the shader reads the store with, which naga does unless asked not to, brought the
  GPU's time by Vulkan to about 65 µs, a fifth more. The canvas writes these indices itself, so the programs
  leave the checks out.

Where the store lies, on a card that has a memory of its own. The same runs, by Vulkan itself alone: written by the
processor straight into the card's memory, as it first was; written in the machine's memory and copied by the
GPU before the pass, as it is; written in the machine's memory and read there by the shader:

| | In the card's | In the machine's, copied | In the machine's, read there |
|---|---|---|---|
| At 120 images a second: the processor's time, an image | 383 µs | 318 µs | 314 µs |
| Eight images at a time: the processor's time, an image | 53 µs | 47 µs | 47 µs |
| Eight images at a time: in all, an image | 76 µs | 87 µs | 86 µs |
| The GPU's time, an image, its pass alone | 52.7 µs | 50.3 µs | 62.0 µs |
| The GPU's time, an image, from before the copy | 52.7 µs | 62.1 µs | 62.0 µs |

- The processor gains 65 µs an image, and the GPU loses about 10: the bytes cross the bus while it waits for them.
- The copy gains nothing on this card: the GPU takes as long to copy the store as its shader to read it across
  the bus. It is kept for the cards that read the machine's memory more slowly, none of which was timed.
- The part of the card's memory that the processor reaches is read more slowly by the shader than the rest: that
  was the 5 % by which the pass took longer than wgpu's, which copies its store too.
- An integrated GPU shares the machine's memory: nothing is copied there, and its figures did not change.

Not measured: a phone, and the GPUs of NVIDIA and Intel.

## uwui's windows drawn by Vulkan itself on Linux

What uwui's desktop host gains without wgpu (ADR-0400), on 2026-12-27: its example `application`, in release, on
a Ryzen 7 7800X3D, in a headless Yuna at 3840x2160 and 240 Hz, the machine quiet. Three rounds of each program
in turn, of ten starts each. The middle, and the range where it is not nil:

| On the RX 9070 XT | With wgpu | By Vulkan itself |
|---|---|---|
| From the program's start to its first image | 48.1 ms, from 45.5 to 49.8 | 42.0 ms, from 41.8 to 42.3 |
| The processor's time, a frame, while its bar moves | 473 µs, from 471 to 484 | 389 µs, from 388 to 394 |
| The instructions of the program, a frame | 554,000 | 432,000 |
| Memory (resident) | 62.4 MB | 55.2 MB |
| Memory (Pss) | 59.1 MB | 51.8 MB |
| Memory of the card | 94.3 MB | 76.0 MB |
| Program, stripped | 19.35 MB | 14.69 MB |

| On the processor's integrated GPU, the host's choice | With wgpu | By Vulkan itself |
|---|---|---|
| From the program's start to its first image | 47.8 ms, from 47.8 to 53.2 | 43.3 ms, from 42.1 to 45.6 |
| The processor's time, a frame, while its bar moves | 240 µs, from 227 to 244 | 151 µs, from 149 to 164 |

- Both show 240 frames a second on the card. The integrated GPU cannot at this size: it shows 194 with wgpu and 191
  by Vulkan itself, of a cause not looked for, the canvas taking it the same time. At rest, over 10 s, neither
  draws a frame nor wakes.
- On the card, most of a frame's time on the processor is a wait for the card. Writing the store into its memory
  took 151 to 254 µs of a frame, and writing it in the machine's takes under 1; yet the whole frame gained 5 to
  13 µs alone, for the driver's own writes of its commands into the card's memory then wait instead. With both in
  the machine's memory (`RADV_PERFTEST=nosam`, a setting of RADV's), a frame takes 162 to 222 µs; with one of the
  two alone, 371 to 424. That fits a card that sleeps between two frames, and that the first write wakes.

Not measured: a phone, and the GPUs of NVIDIA and Intel.

## uwui's windows drawn by Direct3D 12 itself, on a hosted Windows without a graphics card

What uwui's desktop host gains without wgpu on Windows (ADR-0400), on 2026-12-27: `uwui-desktop`'s example
`application`, in release, on GitHub's machine `windows-2025`. It has no graphics card: Windows' renderer, WARP,
draws on the processor. These figures are of a processor that draws, not of a card, on which nothing is measured
yet. The program of `79e844f2`, by wgpu, with DXC beside it, and that of `1090e250` ran in turn, once uncounted,
then five times each. The middle of the five:

| | By wgpu | By Direct3D 12 itself |
|---|---|---|
| First image given to Windows, from the program's start | 150.4 ms, from 146.1 to 156.8 | 80.7 ms, from 78.5 to 85.3 |
| Memory at rest, resident | 49.2 MiB | 33 MiB |
| Memory at rest, the program's own (private) | 90.6 MiB | 11.1 MiB |
| The program | 16,193,024 bytes | 10,051,584 bytes |

Both windows, of 720 × 516 pixels, show the same image to the pixel, each time.
## uwui's windows drawn by Metal itself, on GitHub's virtual Macs

What uwui's desktop host gains without wgpu on macOS (ADR-0400), on 2026-12-27: `uwui-desktop`'s example
`application`, in release, on GitHub's machines `macos-26` and `macos-15`. Their GPU is a virtual one, which
passes the work on to the machine's own: these figures say nothing of a real Mac's speed. The program of
`79e844f2`, by wgpu, and that of `72d92341` ran in turn, once uncounted, then five times each. The middle of the
five:

| | macOS 26, by wgpu | By Metal itself | macOS 15, by wgpu | By Metal itself |
|---|---|---|---|---|
| First image given to macOS, from the program's start | 331.6 ms, from 268.4 to 456.4 | 161.6 ms, from 146.7 to 197.9 | 263.2 ms, from 214.2 to 397.1 | 117.4 ms, from 68.6 to 154.4 |
| Memory at rest, resident | 81.9 MiB | 76.9 MiB | 61.8 MiB | 55 MiB |
| Memory at rest, the program's own (footprint) | 20.9 MiB | 18.3 MiB | 19.5 MiB | 14.6 MiB |

On macOS 26, both windows show the same image to the pixel, each of the five times. On macOS 15, some 1,700
pixels differ, by 5 of 255 at most, and not the same ones each time: all lie on the thin line that macOS draws
along the window's edge and its round corners, where a single image's pixels already vary by as much from one
to the next. Within that line, both images are the same.

## M6d.11a, what the move of uwui needs: CI and the engine's build

CI's jobs on 2026-12-28, in minutes: `main` before the milestone, twice (`b05a737c`, `1529abb2`), then the pull request of
its last part (`e057e8fc`):

| Job | Before | After |
|---|---|---|
| `check (headless)` | 17.8, 15.8 | 19.9 |
| `check (windowed)` | 15.6, 16.0 | 19.3 |
| `check (lint)` | 11.0, 13.6 | 12.4 |
| `check (game)` | 10.1, 12.8 | 11.3 |
| `check (gles)` | 4.6, 6.2 | 6.3 |
| `check (web)` | 4.2, 4.4 | 3.3 |
| `check (uwui)`, uwui's crates copied alone, built and tested | none | 8.5 |
| `windows (tests)` | 18.0, 12.2 | 18.5 |
| `windows-release` | 12.7, 14.2 | 17.9 |
| `macos` | 13.8, 14.1 | 13.5 |

The others took under 15 minutes, but for the compositors' jobs, 16.7 to 21.8. The rise of `check (headless)` is the
runners' speed: all its builds slowed by a quarter, and in ten runs of that day it took
15.4 to 21.6 minutes, over 20 in four, two of them on branches without the milestone.

The engine's build, [`scripts/compile-times.sh`](../scripts/compile-times.sh) before the milestone's second and third
parts (`e7114865`) and after (`e057e8fc`), in turn, twice, on the Ryzen 7 7800X3D. **Disturbed:** other sessions were building, the load average between 7
and 103, so these times prove neither a gain nor a loss:

| Step | Before | After | Packages compiled |
|---|---|---|---|
| the workspace from nothing | 50.5 s, 68.6 s | 114.5 s, 63.4 s | 341, then 341 |
| then the game's editor | 29.4 s, 40.1 s | 65.7 s, 35.8 s | 101, then 102 |
| a function's body changed in the game | 0.95 s, 0.79 s | 1.58 s, 1.36 s | 1, then 1 |
| a function's body changed in `slime-world`, the game's editor | 1.61 s, 1.67 s | 2.12 s, 2.97 s | 9, then 9 |
| the game for shipping from nothing | 127.7 s, 68.7 s | 73.9 s, 89.4 s | 206, then 205 |

## M6d.11b, the engine on uwui's repository

CI's jobs on 2026-12-28, in minutes: M6d.11a's last pull request (`e057e8fc`), whose checks held uwui's own, then this milestone's
twice (`b5601bee`, `bd7cb01f`):

| Job | Before | After, first run | After, second run |
|---|---|---|---|
| `check (headless)` | 19.9 | 19.4 | 15.9 |
| `check (windowed)` | 19.3 | 14.3 | 12.8 |
| `check (lint)` | 12.4 | 9.1 | 7.5 |
| `check (game)` | 11.3 | 17.6 | 12.9 |
| `check (gles)` | 6.3 | 5.6 | 4.8 |
| `windows (tests)` | 18.5 | 13.4 | 14.3 |
| `windows (render)` | not noted | 6.4 | 6.6 |
| `windows (game)` | not noted | 10.9 | 6.2 |
| `windows-release` | 17.9 | 17.0 | 10.5 |
| `compositors`, five jobs | 16.7 to 21.8 | 14.5 to 21.1 | 11.1 to 15.3 |
| the engine built with uwui's `main`, each week | none | 7.2 | 5.6 |

`check (web)`, `check (uwui)` and macOS' jobs are gone. After, the cooked zone's key was new, the cooker's `uwui-kdl` coming from
another source: in the first run, `check (game)`, `windows (game)` and `windows-release` cooked it again. The runners' speed alone varies by some 40 %.
`main`'s own run after the merge (`0e026bc4`) had `compositors (sway)` at 21.2 again, `mutter` at 19.7 and `kwin` at 18.0; its other jobs ended within 15.4.

uwui's own CI took, on its `main` (`cae8b2b0`), 14.1 minutes for its longest job, `macos`, then 12.5 for `windows (host)`, 10.9 for
`windows (tests)`, 8.8 for `check (lint)`, 8.7 for `check (windowed)`, 7.8 for `check (headless)`; its five compositors, 8.1 to 9.8.

The counter of allocations of the look's documents read went from 3 708 to 3 689, uwui's code the same: `editor.documents` reads them for an
interface that holds no element, where `ui.tree.look` read them on 12 487. The new benchmark, run on the engine's last commit that
held uwui (`197dcc0e`), gives 3 689 too.

The engine's build, [`scripts/compile-times.sh`](../scripts/compile-times.sh), was timed on the last commit that held uwui
(`197dcc0e`) alone, on the Ryzen 7 7800X3D, and **disturbed**: other sessions were building, the load average 6 before and 35 after. The workspace from
nothing took 75.0 s (341 packages), then the game's editor 74.5 s (102); a function's body changed in the game 1.75 s, in `slime-world` for the
game's editor 3.27 s; the game for shipping from nothing 117.1 s (205). No quiet minute came in the evening to time the commit
without the copy: nothing says what the move changes for whoever builds the engine. The build after it was timed on a quiet machine [on 2026-12-29](#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d); the commit before never was, and the comparison is given up.

## M6d.12, every budget measured again, RX 9070 XT and Ryzen 7 7800X3D

On 2026-12-29, for the audit that closes Stage 6d, at `19958abe`, on uwui's `d5b0b2b5`: Linux 7.4.0, Mesa 26.3.3 (RADV), rustc 1.101.0, release
builds unless said. The machine was at rest, every other session paused. Where nothing else is said, a figure is the median of three runs of
the benchmarks, and the budget is judged on it times its [calibration ratio](#calibration-rx-9070-xt-and-ryzen-7-7800x3d), or the largest of its
kind where it has none ([the rule](rules/engine/quality-bar.md#the-machines)).

**The calibration itself was not made again**, though the kernel is a new one. On today's code, the scenes' passes on the GPU take 0.98 to 1.01 times
what the calibration found: the GPU's speed did not move. The processor's was not told apart from the code's changes.

The GPU's clock at `profile_peak`:

| Measure | Now | Judged | Budget |
|---|---|---|---|
| 10 000 cubes at 3840 × 2160, the passes on the GPU; `Renderer::render` | 1.74 ms; 1.92 ms | 1.74 ms; 2.2 ms | 14.2 ms; 11.7 ms, at 60 images a second |
| 100 000 cubes, the same | 2.47 ms; 14.06 ms | 2.47 ms; 21.4 ms | the same: over, on the CPU |
| what the interface adds on the GPU, the editor's screen, at 3840 × 2160; 1920 × 1080; 1280 × 800 | 333 µs; 85 µs; 52.0 µs | the same | 500 µs; 250 µs; 50 µs: over by 4 % at the last |
| the same, the game's menu | 233 µs; 62 µs; 32 µs | the same | the same |
| the editor's frame after a step, 90th percentile, at 10 000 and 100 000 entities | 0.43 ms, 0.44 ms | 0.50 ms | 1.5 ms, and a ratio of 1.5 |
| the same on the sample's zone | 0.50 ms | 0.54 ms | 1.5 ms |
| the hierarchy's search, 100 000 entities, 90th percentile | 5.46 ms | 5.6 ms | 1.5 ms: over |
| the hierarchy, 100 000 rows, 90th percentile: still; scrolled by a row | 8 µs; 190 µs | 14 µs; 190 µs | 250 µs |
| its rows made again after a spawn, 90th percentile | 0.82 ms | 1.00 ms | 250 µs: over |
| the world panel, 100 000 rows, after a rename, 90th percentile | 1.50 ms | 1.71 ms | 250 µs: over |
| `ui.tree.list.100k`, a frame scrolled | 35.9 µs | 60 µs at most | 250 µs |

Against the calibration's runs, whose code was older: the hierarchy scrolled takes 0.54 times what it took, the editor's frame after a step 0.75, text
laid out 0.89, `Renderer::render` of 10 000 cubes 0.9. Slower: `world.children` 3.7 times, 225 µs for 10 000 children; the 1 000 lights marked of
`world.changes.100k` 1.55 times, 21.2 µs; `world.placements` 1.08 and 1.16 times; `render.shaders` 1.14 times. None of the four has a budget.
So did `Renderer::render` of the zone once loaded, 0.48 ms where the calibration found 0.32, but the clock was at `auto` now and at `profile_peak` then: why is not known.
Read in the code, not told apart by a measure: `World::set_parent` now also keeps the parent that a save compares with, stamps the structure, and
sets the flags that a child inherits, looking two storages up; `World::get_mut` now reads the entity's node, scattered in memory, to keep the value that a
save compares with.

The GPU's clock at `auto`, each program in a headless Yuna:

| Measure | Now | Budget |
|---|---|---|
| Start, the editor to its first image, median of 20 | 122.9 ms, 204 ms by the largest ratio | 150 ms: over as judged |
| the sample's zone drawn whole in the editor | 465 ms | 300 ms: over |
| *Hunna Wood* to control, its first image at 128.3 ms | 408 ms, 0.68 s by the largest ratio | 1 s |
| Input to present, the editor, inputs apart: median, 99th percentile | 0.92, 2.54 ms, the last 4.22 ms by the largest ratio | 4.17 ms: over as judged, by 1 % |
| the editor, in motion | 11.66, 17.15 ms | a refresh and the frame's work: over |
| *Hunna Wood*, apart; in motion | 0.85, 1.16 ms; 14.18, 14.32 ms | 25 ms |
| The editor on the zone, at most: resident; video memory | 123.4 MiB; 1 030 MiB | 256 MiB; 1.5 GiB |
| what 100 undos and redos, then 10 runs of Play, add to it | 0.0 MiB, 0.8 MiB; the heap stays at 24.4 MiB | no growth |
| *Hunna Wood*, resident; video memory | 137.8 MiB; 1 269 MiB | its tier's |
| The GPU's power: the desktop before; the editor at rest; *Hunna Wood* at 60 images a second; the desktop just after | 5.1 W; 5.1 W; 61.8 W; 23.1 W | nothing added; 50 W added, on another card: 56.7 W above the desktop before, 38.7 W above it after, so not settled |
| Play to control, 90th percentile of 5: the zone; 100 000 entities | 0.54 s; 1.14 s, 1.9 s by the largest ratio | 3 s |
| the zone's loading, its longest frame, the longest of three runs | 2.58 ms | |

The power came from a second run: in the first, the card was just out of `profile_peak`, and the desktop alone drew 39.6 W. In the second, the card had not come back to its rest 30 s after the game: to be taken again after a longer wait.

The first figures of `slime-mcp`'s `answer` test in a headless Yuna, on lavapipe, medians of three passes: `game_state` 16.7 ms, `find_elements`
17.2 ms, `editor_journal` 16.1 ms, a step to the answer that waited for it 0.67 ms, a press to the interface's 17.3 ms; at once, on no frame,
`read_report` 0.062 ms and `list_entities` 0.145 ms. They compare with none taken in Weston.

[`scripts/compile-times.sh`](../scripts/compile-times.sh), in debug builds with mold, the first on a quiet machine since uwui left; each step judged by its own ratio:

| Step | Median | Packages compiled | Judged | Budget |
|---|---|---|---|---|
| the workspace from nothing | 43.1 s | 281 | 59 s | 3 min |
| then the game's editor | 22.4 s | 83 | | |
| a function's body changed in the game | 0.59 s | 1 | 0.8 s, about 1.5 s with Play's time to control but its build | 2 s |
| a function's body changed in `slime-world`, the game's editor | 1.47 s | 9 | 1.5 s | 10 s |
| the same, the examples' editor | 1.58 s | 8 | 1.6 s | 10 s |
| a public function added to `slime-color`, the game's editor | 1.63 s | 15 | | |
| the game for shipping from nothing | 62.8 s | 206 | 87 s | 10 min |

Not measured: a cold start, which needs root; the compositor, the display and the photon; a tier's machine.

## M7.2b2a, `slime-math` beside glam

Commit `a5d127de`, on 2026-12-29, by the `crates/slime-math/reference/measure.sh` of that commit, which built the engine on each of the two: it went with glam.
16 logical CPUs (Ryzen 7 7800X3D), linux on x86_64, GPU `AMD Radeon RX 9070 XT (RADV GFX1201)`, `radv Mesa 26.3.3`, release builds, both sides built with `-C target-cpu=x86-64-v3`.
Quiet machine: the processor was at most 9 % busy for the twelve seconds before the two runs and for those after. The figures are the second run's. For the engine, the first gives the same ratios within 0.04, but for
`render.instances.10k` at 1280 × 800, where two of `slime-math`'s three turns took 1.94 and 1.98 ms, and the third 1.54.

### The engine's benchmarks (median of 3 interleaved turns, CPU work)

"Before" is the ratio at commit `3bee8efd`, before matrices and rotations were multiplied by vector instructions.

| Benchmark | Measure | glam (3 turns) | `slime-math` (3 turns) | Ratio | Before |
|---|---|---|---|---|---|
| `render.instances.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 1.51 ms (1.51 ms, 1.53 ms, 1.51 ms) | 1.49 ms (1.51 ms, 1.49 ms, 1.49 ms) | 0.99 | 1.22 |
| `render.instances.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 1.57 ms (1.57 ms, 1.56 ms, 1.59 ms) | 1.57 ms (1.57 ms, 1.60 ms, 1.55 ms) | 1.00 | 1.21 |
| `render.instances.10k` | CPU of `Renderer::render` at 3840 × 2160, median of 30 | 1.66 ms (1.64 ms, 1.66 ms, 1.66 ms) | 1.67 ms (1.67 ms, 1.69 ms, 1.63 ms) | 1.01 | 1.18 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1280 × 800, median of 30 | 971.4 µs (971.4 µs, 971.0 µs, 978.3 µs) | 977.5 µs (975.0 µs, 977.5 µs, 988.0 µs) | 1.01 | 1.18 |
| `render.unseen.10k` | CPU of `Renderer::render` at 1920 × 1080, median of 30 | 1.03 ms (1.08 ms, 1.03 ms, 1.03 ms) | 1.03 ms (1.03 ms, 1.03 ms, 1.03 ms) | 1.00 | 1.13 |
| `render.unseen.10k` | CPU of `Renderer::render` at 3840 × 2160, median of 30 | 1.08 ms (1.07 ms, 1.08 ms, 1.10 ms) | 1.07 ms (1.07 ms, 1.08 ms, 1.07 ms) | 0.99 | 1.10 |
| `render.instances.100k` | CPU of `Renderer::render` at 1280 × 800, median of 8 | 13.70 ms (13.64 ms, 13.70 ms, 13.70 ms) | 13.79 ms (13.82 ms, 13.79 ms, 13.69 ms) | 1.01 | 1.11 |
| `render.instances.100k` | CPU of `Renderer::render` at 1920 × 1080, median of 8 | 13.93 ms (13.93 ms, 14.92 ms, 13.89 ms) | 14.04 ms (14.13 ms, 14.04 ms, 14.03 ms) | 1.01 | 1.08 |
| `render.instances.100k` | CPU of `Renderer::render` at 3840 × 2160, median of 8 | 14.03 ms (13.86 ms, 14.03 ms, 14.27 ms) | 13.98 ms (13.98 ms, 14.35 ms, 13.92 ms) | 1.00 | 1.07 |
| `world.frame.100k` | `FrameBuilder::build`, median of 20 | 10.73 ms (10.70 ms, 10.73 ms, 10.76 ms) | 9.42 ms (9.39 ms, 9.42 ms, 9.64 ms) | 0.88 | 0.87 |
| `world.transforms.100k` | `World::update_transforms` after 1 000 parents moved, median of 20 | 3.31 ms (3.31 ms, 3.29 ms, 3.38 ms) | 3.45 ms (3.47 ms, 3.44 ms, 3.45 ms) | 1.04 | 0.98 |

Before, the renderer took up to 22 % longer than on glam. In a function alone the compiler found the vector instructions by itself; in `CascadeView::in_light_space`, where the
product of two matrices is inlined and only a part of it is read, it lost them: 1 095 bytes of code against 702 with glam. Written by hand, in `src/lanes.rs`, they stay.

### The mathematics alone

| What | glam, and the system's functions | `slime-math` | Ratio |
|---|---|---|---|
| **A large step, 2,000 bodies** | 2781.87 µs | 2538.14 µs | 0.91 |
| `sin`, `f32` | 2.20 ns | 2.37 ns | 1.07 |
| `sin`, `f64` | 6.43 ns | 5.25 ns | 0.82 |
| `sin_cos`, `f32` | 2.84 ns | 3.41 ns | 1.20 |
| `sin_cos`, `f64` | 7.64 ns | 6.73 ns | 0.88 |
| `tan`, `f32` | 4.66 ns | 3.29 ns | 0.71 |
| `tan`, `f64` | 6.89 ns | 9.25 ns | 1.34 |
| `asin`, `f32` | 3.63 ns | 5.52 ns | 1.52 |
| `asin`, `f64` | 3.28 ns | 14.47 ns | 4.42 |
| `acos`, `f32` | 3.66 ns | 5.47 ns | 1.50 |
| `acos`, `f64` | 3.53 ns | 15.79 ns | 4.48 |
| `atan`, `f32` | 4.09 ns | 3.98 ns | 0.97 |
| `atan`, `f64` | 6.05 ns | 8.06 ns | 1.33 |
| `atan2`, `f32` | 6.43 ns | 4.63 ns | 0.72 |
| `atan2`, `f64` | 8.99 ns | 11.69 ns | 1.30 |
| `exp`, `f32` | 2.18 ns | 2.07 ns | 0.95 |
| `exp`, `f64` | 3.44 ns | 2.76 ns | 0.80 |
| `exp2`, `f32` | 2.00 ns | 2.07 ns | 1.03 |
| `exp2`, `f64` | 2.23 ns | 2.63 ns | 1.18 |
| `ln`, `f32` | 2.00 ns | 2.29 ns | 1.15 |
| `ln`, `f64` | 3.01 ns | 5.20 ns | 1.73 |
| `log2`, `f32` | 2.01 ns | 2.53 ns | 1.26 |
| `log2`, `f64` | 2.84 ns | 6.60 ns | 2.32 |
| `log10`, `f32` | 2.85 ns | 2.47 ns | 0.87 |
| `log10`, `f64` | 5.31 ns | 6.60 ns | 1.24 |
| `pow`, `f32` | 3.47 ns | 5.20 ns | 1.50 |
| `pow`, `f64` | 6.88 ns | 10.04 ns | 1.46 |
| `hypot`, `f32` | 1.98 ns | 1.67 ns | 0.84 |
| `hypot`, `f64` | 3.40 ns | 3.88 ns | 1.14 |
| `Vec3`, a sum of cross products | 0.87 ns | 0.79 ns | 0.92 |
| `Vec3::normalize` | 1.71 ns | 1.72 ns | 1.00 |
| `Quat` by `Quat` | 0.91 ns | 0.94 ns | 1.04 |
| `Quat` by `Vec3` | 2.01 ns | 1.96 ns | 0.98 |
| `Quat::slerp` | 11.30 ns | 27.31 ns | 2.42 |
| `Mat4` by `Mat4` | 2.45 ns | 1.87 ns | 0.76 |
| `Mat4` by `Vec4` | 1.17 ns | 1.01 ns | 0.87 |
| `Mat4::inverse` | 7.70 ns | 8.80 ns | 1.14 |
| `Mat3::from_quat` | 3.94 ns | 3.67 ns | 0.93 |
| `DAffine3` by `DAffine3` | 4.95 ns | 3.34 ns | 0.68 |
| `DAffine3::inverse` | 5.33 ns | 5.53 ns | 1.04 |
| `DAffine3` as a `Mat4` | 1.65 ns | 1.66 ns | 1.00 |

### To build, and in debug builds

On the machine while other programs kept it busy, three turns each: orders of size.

| What | glam | `slime-math` |
|---|---|---|
| The crate alone, a debug build | 7.4 to 9.6 s | 0.6 to 0.9 s |
| The crate alone, a release build | 3.8 to 8.8 s | 0.4 to 0.5 s, and 9.2 s once |
| `slime-render`'s unit tests, a debug build | 3.3 to 5.1 s for 106 | 3.9 to 5.7 s for 108 |
| `slime-world`'s, 99 | 0.31 to 0.57 s | 0.31 to 0.64 s |

`slime-math` therefore has no `opt-level` of its own in `[profile.dev.package]`: the engine's crates stay unoptimised.

## M7.5a2, `slime-physics` beside Jolt, Ryzen 7 7800X3D

Commit `ee66d5b8`, on 2026-12-30, with rustc 1.101.0 and GCC 16.2.0, Linux 7.4.0. The program is
[`crates/slime-physics/reference`](../crates/slime-physics/README.md#beside-jolt), which runs the same scenes on this crate and on Jolt 5.7.0,
its newest release that day. The machine was quiet: other programs took less than half a core in each run that was kept, a desktop at rest among them.

How to read it:

- Microseconds, usual / worst: the median of a run's steps and their 99th percentile, each the median of three rounds in which the two took turns. *Made* is the first
  90 steps, in which the heaps fall and settle; *settled*, the 600 that follow, every body kept awake.
- The *large* world is the trial's: 20,000 bodies, of which 2,000 move, in heaps of five. Boxes alone, where a third of the trial's were balls. The trial
  had put its walls through its heaps, by mistake: here they stand between.
- 4 threads are held to 4 cores, 6 to 6; 8 have the processor's 8 cores, 16 its 16 threads.
- *Double* holds positions as `slime-physics` does and gives the same bits on every machine; *single* gives the same bits too; *usual* is Jolt as it is built unless told
  otherwise, but for the optimisation across files, off in the three: single precision, bits that follow the machine, and the instruction FMA, which the two others do without and `slime-physics` uses.
- Neither copy holds what never moves.
- A limit is given for a Ryzen 7 5800X: 1.1 ms, physics' half of a large step, are 663 µs here, by the trial's ratio of 1.66, the sternest of the calibration's.

The large world:

| Library | Threads | Settled | Made | Copy | Put back |
|---|---|---|---|---|---|
| slime-physics | 1 | 1,602 / 1,894 | 1,868 / 2,432 | 10.1 / 14.6 | 10.2 / 14.3 |
| slime-physics | 4 | 577 / 686 | 680 / 842 | 10.6 / 14.7 | 14.6 / 19.8 |
| slime-physics | 6 | 442 / 535 | 529 / 730 | 10.6 / 15.2 | 15.0 / 19.5 |
| slime-physics | 8 | 415 / 533 | 501 / 684 | 10.7 / 15.3 | 15.2 / 19.0 |
| slime-physics | 16 | 334 / 618 | 448 / 948 | 12.0 / 16.6 | 16.0 / 25.0 |
| Jolt, double | 1 | 2,022 / 2,384 | 2,396 / 3,685 | 388 / 432 | 485 / 552 |
| Jolt, double | 4 | 752 / 796 | 800 / 1,080 | 376 / 409 | 494 / 555 |
| Jolt, double | 6 | 556 / 640 | 575 / 751 | 379 / 444 | 499 / 593 |
| Jolt, double | 8 | 459 / 507 | 478 / 624 | 375 / 469 | 501 / 703 |
| Jolt, double | 16 | 338 / 403 | 346 / 460 | 420 / 464 | 553 / 647 |
| Jolt, single | 1 | 1,988 / 2,234 | 2,459 / 3,649 | 362 / 392 | 480 / 567 |
| Jolt, single | 4 | 742 / 792 | 790 / 1,062 | 373 / 432 | 489 / 559 |
| Jolt, single | 8 | 452 / 484 | 468 / 606 | 376 / 465 | 502 / 672 |
| Jolt, usual | 1 | 1,787 / 2,140 | 2,205 / 3,304 | 361 / 397 | 476 / 561 |
| Jolt, usual | 4 | 682 / 774 | 726 / 979 | 372 / 445 | 488 / 597 |
| Jolt, usual | 8 | 425 / 470 | 444 / 604 | 376 / 462 | 498 / 587 |

The other scenes, `slime-physics` above, Jolt in double precision below:

| Scene | When | 1 thread | 4 cores | 6 cores | 8 threads |
|---|---|---|---|---|---|
| The same, 1,500 in motion | settled | 1,229 / 1,566<br>1,511 / 1,801 | 453 / 530<br>574 / 606 | 335 / 406<br>425 / 484 | 324 / 416<br>357 / 390 |
| The same, 1,500 in motion | made | 1,416 / 1,795<br>1,871 / 2,775 | 521 / 685<br>607 / 816 | 400 / 573<br>445 / 573 | 394 / 594<br>368 / 481 |
| The same, 900 in motion | settled | 773 / 842<br>957 / 1,049 | 283 / 331<br>346 / 370 | 214 / 261<br>259 / 272 | 222 / 287<br>222 / 238 |
| The same, 900 in motion | made | 819 / 1,063<br>1,045 / 1,613 | 324 / 465<br>361 / 494 | 256 / 369<br>268 / 349 | 265 / 388<br>225 / 299 |
| 1,000 loose bodies in that world | settled | 870 / 950<br>1,070 / 1,181 | 308 / 360<br>378 / 402 | 233 / 286<br>284 / 299 | 238 / 308<br>240 / 258 |
| 1,000 loose bodies in that world | made | 919 / 1,194<br>1,165 / 1,798 | 355 / 496<br>396 / 554 | 275 / 404<br>295 / 387 | 284 / 416<br>246 / 313 |
| 2,000 in one pit, a single heap | settled | 2,188 / 2,941<br>2,277 / 3,020 | 742 / 1,043<br>821 / 937 | 616 / 826<br>597 / 671 | 588 / 871<br>502 / 583 |
| 2,000 in one pit, a single heap | made | 2,739 / 3,915<br>3,206 / 4,473 | 1,057 / 1,501<br>963 / 1,263 | 843 / 1,248<br>689 / 882 | 838 / 1,559<br>580 / 742 |
| 2,000 that spin and fall from 300 m, then land | as they land | 583 / 3,422<br>498 / 7,979 | 241 / 1,362<br>303 / 2,168 | 202 / 1,051<br>286 / 1,494 | 236 / 925<br>278 / 1,236 |
| 2,000 that spin and fall from 300 m, then land | in the air | 511 / 623<br>468 / 561 | 202 / 272<br>297 / 382 | 170 / 238<br>281 / 404 | 176 / 250<br>269 / 383 |
| 20 on a floor | settled | 21.3 / 24.7<br>19.1 / 23.2 | 21.3 / 27.1<br>24.4 / 30.9 | 21.3 / 25.7<br>26.8 / 34.2 | 21.3 / 25.0<br>27.8 / 35.0 |
| 20 on a floor | made | 21.4 / 32.3<br>21.6 / 40.0 | 21.5 / 32.3<br>26.6 / 49.7 | 21.5 / 32.3<br>28.9 / 59.6 | 21.4 / 32.3<br>30.2 / 53.0 |

What it says:

- **The budget's three counts pass once settled,** at worst: 900 in motion on four cores take 50 % of the 663 µs, 1,500 on eight threads 63 %, 2,000 on eight threads 80 %. The first two pass as they are made too;
  2,000 made at once are over by 3 % at worst. On four cores, which no tier asks, 2,000 are over at worst by 3 % settled and 27 % made. A single heap of 2,000 is over at worst on every count of threads.
- **On sixteen threads, which `World::step` takes on this processor, the worst steps are longer than on eight:** 618 µs settled, within the limit, and 948 made, over by 43 %. `World::step_on` asks for eight.
- **1,000 loose bodies pass on eight threads,** 416 µs at worst for 480, where both libraries of the trial were over.
- **The large world, settled, takes a fifth less than in Jolt on one to six cores,** at 900, 1,500 and 2,000 in motion, at the same precision and with the same bits everywhere. On eight threads it takes a tenth less at 1,500 and
  2,000, as much at 900. Beside Jolt as it is usually built, 2,000 take 10 to 15 % less on one and four, and 2 % less on eight.
- **The single heap is near Jolt's on one thread and four cores,** 4 and 10 % less, settled, and behind from six: 17 % more on eight threads, 44 % more as it is made. Twenty boxes on a floor take 12 % more on one thread.
- **Jolt gains more from many threads:** on eight, 4.4 times for the large world, 3.9 here. There its worst steps are shorter in the large world and in the heap, and its usual ones as heaps are made. On sixteen the two are level
  once settled, and Jolt ahead as heaps are made. With 900 or 1,000 bodies, eight threads give nothing over six here.
- **A copy takes 11 µs, where Jolt's takes 375,** and is put back in 15 µs, for 500.
- **Bodies in the air** cost 9 % more than Jolt's on one thread, and a third less on eight.
- **Heaps that lose a box within 10 s,** of 3,200: 10 here, 1 with Jolt.

The two milestones, this one and the boxes that pile before it, took one day: some 4,000 lines of Rust, their unit tests among them, and 1,550 of other tests.

## M7.5a3, balls and capsules beside Jolt, Ryzen 7 7800X3D

Commit `5999a9d5`, on 2026-12-31, by the same program, tools and versions as [M7.5a2's](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d), whose way of reading holds: microseconds, usual / worst, the median of three rounds, both in double precision. The machine
was quiet: at most half a core for the others in each run that was kept.

- *A third of balls:* the large world, 20,000 bodies of which 2,000 move in heaps of five, one of three a ball of 22 cm, as in the trial of 2026-12-25.
- *Every shape:* 2,000 in one pit, a third balls, a third capsules.
- *Boxes:* the large world of M7.5a2, run again.
- Nothing is held from rolling, on either side, since Jolt cannot: balls that left their heap go on rolling while the steps are timed as settled. The surfaces of `slime-physics` stop them unless told otherwise.

| Scene | When | 1 thread | 4 cores | 6 cores | 8 threads |
|---|---|---|---|---|---|
| A third of balls | settled | 1,766 / 2,670<br>2,702 / 4,057 | 662 / 921<br>927 / 1,392 | 581 / 716<br>684 / 943 | 566 / 717<br>571 / 783 |
| A third of balls | made | 1,998 / 2,767<br>2,590 / 3,871 | 749 / 952<br>850 / 1,288 | 604 / 758<br>611 / 936 | 594 / 983<br>497 / 748 |
| Every shape | settled | 4,575 / 5,279<br>3,970 / 5,032 | 1,558 / 1,990<br>1,751 / 2,309 | 1,162 / 1,526<br>1,472 / 1,888 | 1,200 / 1,601<br>1,379 / 1,724 |
| Every shape | made | 5,562 / 6,976<br>4,844 / 6,686 | 2,030 / 2,516<br>1,830 / 2,504 | 1,567 / 2,125<br>1,468 / 1,986 | 1,479 / 1,973<br>1,318 / 1,908 |
| Boxes | settled | 1,618 / 1,912<br>2,033 / 2,401 | 594 / 694<br>751 / 796 | 448 / 539<br>556 / 588 | 426 / 572<br>463 / 513 |
| Boxes | made | 1,890 / 2,396<br>2,498 / 3,712 | 678 / 848<br>794 / 1,078 | 524 / 754<br>576 / 761 | 503 / 742<br>483 / 624 |

`slime-physics` above, Jolt below. What it says:

- **With a third of balls, the large world takes a third less than in Jolt on one thread,** settled, 29 % less on four cores, 15 % less on six, and as much on eight threads, where its worst steps are shorter by 8 %. As its heaps are made, it takes 23 % less on one thread, as much
  on six, and a fifth more on eight, where its worst steps are longer by 31 %.
- **It is over physics' budget at worst:** 717 µs on eight threads for the 663 of 2,000 bodies in motion, by 8 %, and 983 as the heaps are made. The counts of the two lower tiers, 900 and 1,500, were not measured with balls.
- **Every shape in one pit takes 15 % more than in Jolt on one thread,** settled, and 11 to 21 % less on four cores and more. As the pit fills, it takes 7 to 15 % more on every count. No count of threads brings it within the budget: 1,601 µs at worst on eight, 2.4 times it.
- **Boxes take what they took, within 3 %** in their usual steps, once settled; their worst step on eight threads, 572 µs, stays within the budget, and as they are made, 742, over it by 12 %, where M7.5a2 had 3 %.
- **A copy takes 13 µs with a third of balls and 45 with every shape in the pit,** where Jolt's takes 425 and 1,030.

## N7, a job of CI for the engine's own Vulkan

CI's jobs on 2026-12-31, on N7's pull request (`3868a263`), beside `main` just before (`ffb34de5`):

| Job | `main` | Pull request |
|---|---|---|
| `check (vulkan)` | none | 8 min 8 s |
| `check (headless)` | 14 min 16 s | 15 min 6 s |
| `check (game)` | 12 min 41 s | 14 min 37 s |
| `check (windowed)` | 13 min 5 s | 10 min 6 s |
| `check (lint)` | 6 min 37 s | 7 min 7 s |
| `check (gles)` | 5 min 4 s | 5 min 7 s |
| `check (miri)` | 3 min 9 s | 3 min 28 s |
| `windows-release` | 18 min 43 s | 17 min 33 s |
| `windows (tests)` | 16 min 18 s | 12 min 28 s |
| `windows (game)` | 6 min 16 s | 7 min 17 s |
| `windows (render)` | 6 min 6 s | 6 min 57 s |

None passes the limit of 20. The renderer's own time by each backend waits for a cool machine (`docs/debt.md`).

## I1, KTX2 and identifiers, Ryzen 7 7800X3D

*Hunna Wood*'s zone, 172 assets of which 65 textures, on 2026-12-31, by the code of before the milestone (`53438988`) and by the new one, on the Ryzen 7 7800X3D and its
Radeon RX 9070 XT. The loads were run in turn, the old then the new. The whole cook was run twice with each, the old first both times, beside other programs that
kept the processor busy the first time: the instructions, which `perf stat` counted then, compare better than the times.

| What | Before | After |
|---|---|---|
| `loading.zone`, first frame that draws the meshes whole, median of 20 (range) | 47.1 ms (39.3 to 134.3) | 43.8 ms (38.9 to 111.1) |
| `loading.zone`, cooked zone opened, median of 20 (range) | 60.8 µs (53.4 to 87.8) | 57.4 µs (53.3 to 81.4) |
| cooked from nothing, instructions | 3,213.64 billion | 3,213.64 billion |
| cooked from nothing, processor time, first run | 324.8 s | 322.9 s |
| cooked from nothing, time, first run, then second | 53.0 s, 35.6 s | 46.2 s, 31.1 s |
| nothing to cook, every cooked file read, instructions, median of 5 | 461.1 million | 461.1 million |

The cooked files are the same, byte for byte, and a game reads them with the reader that it had. Nothing is slower, and no gain is claimed: the same work is done, and
what else runs moves the times by more than the differences above. The Steam Deck was not measured.

## I1, tangents and sRGB's curve, Ryzen 7 7800X3D

*Hunna Wood*'s zone, 172 cooked files, on 2026-12-31, by the code of before the milestone (`146c860b`) and by the new one, on the Ryzen 7 7800X3D and its Radeon RX 9070 XT.
Other programs kept the processor busy throughout, with a load of 15 for its 16 threads: the instructions, which `perf stat` counted, compare; the times only say that nothing
stands out. The loads were run in turn, the old then the new; each cook ran on four cores.

| What | Before | After |
|---|---|---|
| tangents of the 80 meshes of the zone and of the examples, best of 5 for each | 163.1 ms | 70.0 ms |
| cooked from nothing, instructions | 3,213.63 billion | 3,204.36 billion |
| cooked from nothing, processor time, on a busy machine | 275.4 s | 255.2 s |
| nothing to cook, every cooked file read, instructions, median of 5 | 459.7 million | 459.6 million |
| `loading.zone`, first frame that draws the meshes whole, median of 20 (range), on a busy machine | 98.9 ms (39.7 to 939.8) | 100.6 ms (48.6 to 505.3) |
| `loading.zone`, cooked zone opened, median of 20 (range), on a busy machine | 78.1 µs (54.7 to 181.9) | 81.0 µs (59.6 to 101.9) |

What the cooked files hold is the same, byte for byte, under other names for those that a glTF file gives. The examples cooked before the milestone were the same files on Windows,
one of GitHub's machines, as on Linux. sRGB's curve by the system's `powf` and by `slime-math` gave the same byte for each of the 1,065,353,217 `f32` from 0 to 1, on both systems, and
the arc cosine the same `f32` for every one from −1 to 1. The Steam Deck was not measured.

## M7.5a3b, bodies of several shapes beside Jolt, Ryzen 7 7800X3D

Commit `c61e65e9`, on 2026-12-31, by the same program, tools and versions as [M7.5a2's](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d), whose way of reading holds: microseconds, usual / worst, the median of three rounds, both in double precision. The machine
was quiet: at most half a core for the others in each run that was kept, except where it is said.

- *A third of stools:* the large world, 20,000 bodies of which 2,000 move in heaps of five, one of three a stool of the size of a box: a seat on four legs, five boxes, 5 kg in all. Some 4,700 shapes move. For Jolt, a stool is one of its static compounds.
- *A third of balls*, *every shape* and *boxes:* the scenes of [M7.5a3](#m75a3-balls-and-capsules-beside-jolt-ryzen-7-7800x3d), run again.

| Scene | When | 1 thread | 4 cores | 6 cores | 8 threads |
|---|---|---|---|---|---|
| A third of stools | settled | 2,610 / 3,634<br>1,895 / 3,807 | 830 / 1,472<br>632 / 1,231 | 674 / 1,184<br>544 / 889 | 644 / 1,244<br>468 / 706 |
| A third of stools | made | 3,896 / 4,907<br>3,954 / 4,974 | 1,495 / 1,946<br>1,166 / 1,436 | 1,191 / 1,789<br>831 / 1,022 | 1,136 / 2,017<br>690 / 807 |
| A third of balls | settled | 1,829 / 2,442<br>2,747 / 4,152 | 682 / 951<br>879 / 1,355 | 595 / 766<br>690 / 977 (a) | 609 / 734<br>578 / 795 |
| A third of balls | made | 1,895 / 2,817<br>2,765 / 3,928 | 765 / 978<br>864 / 1,299 | 623 / 867<br>601 / 936 (a) | 627 / 1,078<br>495 / 734 |
| Every shape | settled | 4,695 / 5,352<br>3,998 / 5,135 (a) | 1,617 / 2,068 (b)<br>1,815 / 2,592 | 1,263 / 1,647<br>1,505 / 1,889 | 1,206 / 1,681<br>1,408 / 1,735 |
| Every shape | made | 5,466 / 7,087<br>4,822 / 6,598 (a) | 2,126 / 2,712 (b)<br>1,834 / 2,681 | 1,650 / 2,253<br>1,465 / 1,997 | 1,576 / 2,249<br>1,337 / 1,880 |
| Boxes | settled | 1,650 / 1,923<br>2,040 / 2,371 | 585 / 728<br>750 / 860 | 449 / 534<br>554 / 594 | 426 / 543<br>464 / 501 |
| Boxes | made | 1,905 / 2,503<br>2,489 / 3,724 | 673 / 861<br>796 / 1,063 | 532 / 804<br>576 / 747 | 504 / 799<br>481 / 674 |

`slime-physics` above, Jolt below. Other programs took (a) 0.9 to 1.0 core, (b) 0.6.

Since then, feet that four points do not hold are held by up to eight. It was not timed again on a quiet machine: with a third of stools, a run on one thread takes 4 % more instructions (`perf stat`), and with one shape a body, 0.3 % more (Callgrind).

The same boxes, balls and shapes before this milestone (`61c03721`) and after it, in turns on the same quiet machine, by a program that times only `slime-physics`; the change of the usual step:

| Scene | 1 thread, settled | 1 thread, made | 8 threads, settled | 8 threads, made | A copy |
|---|---|---|---|---|---|
| Boxes | −0.6 % | −0.4 % | +0.3 % | −0.2 % | 11 → 14 µs |
| A third of balls | +3.3 % | +1.7 % | +2.4 % | +2.6 % | 13 → 16 µs |
| Every shape | +2.1 % | +2.9 % | +2.8 % | +6.4 % | 46 → 49 µs |

What it says:

- **Bodies of one box cost what they did; with balls and capsules among them, 2 to 6 % more.** Callgrind counts 3 % more instructions with a third of balls and 6 % more with every shape, so that this is the code's, not chance's.
- **With a third of stools, the large world takes 38 % more than in Jolt on one thread,** settled, 24 to 31 % more on four and six cores, 38 % on eight threads. As its heaps are made, as much on one thread, and 28 to 65 % more on the others.
- **It is over physics' budget at worst:** 1,244 µs on eight threads for the 663 of 2,000 bodies in motion, 1.9 times it, and 2,017 as the heaps are made, 3 times it. The usual step, 644, is just within.
- **A copy of the world with its stools takes 30 µs,** where Jolt's takes 460 to 485.

## I1, TOML, Ryzen 7 7800X3D

On 2026-12-31, by the code of before the milestone (`bf83cfcb`), which read TOML with `toml_edit` 0.25, and by the engine's own reader, on the Ryzen 7 7800X3D and its Radeon RX 9070 XT. Other
programs kept the processor busy throughout, with a load of 14 to 20 for its 16 threads: the instructions, which `perf stat` counted, compare better than the times. What is timed was run in turn, the old
then the new, and both cooks at once, on two cores each.

| What | Before | After |
|---|---|---|
| a document of 543 entities, 145 kB, parsed, median of 20 (range) | 4.2 ms (3.7 to 6.7) | 1.4 ms (1.2 to 2.1) |
| the same, parsed and every value read, median of 20 (range) | 10.4 ms (8.8 to 14.7) | 6.6 ms (5.9 to 9.4) |
| the 914 TOML documents of the repository, 1.13 MB, parsed by `toml_edit` alone, then by the reader alone, median of 9 runs, each the best of ten (range) | 23.0 ms (21.8 to 34.2) | 4.8 ms (4.7 to 8.4) |
| the worst documents tried within the limits: 16,900 dotted keys of 62 parts, 2.2 MB, memory taken | 1,509 MB | 218 MB |
| … half a million tables with a key, 7.2 MB | 1,020 MB | 240 MB |
| … a million empty tables whose names hold an escape, 12.5 MB | 597 MB | 412 MB |
| … tables of 33 keys whose names hold an escape, 12.5 MB, the most now | 784 MB | 435 MB |
| *Hunna Wood*'s zone cooked from nothing, 172 files, instructions | 3,204.36 billion | 3,204.35 billion |
| the same, nothing to cook, instructions, median of 5 | 459.1 million | 458.7 million |
| the examples' assets, 27 files, nothing to cook, instructions, median of 5 | 5.86 million | 5.16 million |
| `loading.zone`, first frame that draws the meshes whole, median of 20 (range) | 51.7 ms (41.3 to 110.0) | 48.5 ms (42.2 to 122.7) |
| `loading.zone`, cooked zone opened, median of 20 (range) | 75.2 µs (54.3 to 84.3) | 67.3 µs (54.0 to 89.7) |

The cooked files are the same, byte for byte. A cooked zone holds no TOML, so that its load gains nothing, and the cook reads so little of it that its images hide the gain: what reads faster is a scene
file, a metadata file or a save. The Steam Deck was not measured.

## M7.5a4, rays beside Jolt, Ryzen 7 7800X3D

Commit `90f66a89`, on 2026-12-31, by `slime-physics-reference rays`, on one thread, with the tools and versions of [M7.5a2](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d). The machine was quiet: other programs took a tenth of a core at most. The world is the
large one, 18,000 walls and 2,000 boxes in heaps, after 90 steps. Nanoseconds a ray: the median of 31 times 10,000 rays, then the median of five runs, in turns with Jolt's.

- *A wheel's:* from half a metre above the ground, a metre down. *Level:* 100 m, a metre and a half high, as a guard looks. *Down:* from 100 m above, to the ground and past it. Drawn at random over the 110 m by 110 m where the heaps stand.
- *Double* is Jolt with places in double precision, as `slime-physics` has them; *usual* is Jolt as it is built by default.

| Rays | Asked | `slime-physics` | Jolt, double | Jolt, usual |
|---|---|---|---|---|
| A wheel's | the nearest | 337 | 356 | 350 |
| | whether there is any | 160 | 253 | 215 |
| | all | 369 | 419 | 364 |
| Level | the nearest | 555 | 588 | 580 |
| | whether there is any | 273 | 356 | 348 |
| | all, 4.9 a ray | 1,259 | 1,408 | 1,369 |
| Down | the nearest | 300 | 357 | 351 |
| | whether there is any | 140 | 218 | 211 |
| | all | 327 | 367 | 365 |

| What | Usual | Worst |
|---|---|---|
| A car's four rays, the nearest of each | 0.94 µs | 0.95 µs |
| To look at the 2,000 bodies (`World::look`) | 102 µs | 107 µs |

The worst is here the slowest of the 31 times, each the mean of 960 sub-steps for the car.

The tree of boxes was written anew for the rays, and the steps use it too. The same steps before (`dad20449`) and after, in turns on the same quiet machine, others at 0.4 of a core at most, five rounds, microseconds, usual / worst as M7.5a2 tells them. The heaps are settled, but in the third row, where they fall and land:

| Scene | 1 thread, before | 1 thread, after | 8 threads, before | 8 threads, after |
|---|---|---|---|---|
| Boxes | 1,620 / 1,925 | 1,638 / 1,929 | 420 / 538 | 427 / 537 |
| A third of balls | 1,812 / 2,696 | 1,769 / 2,600 | 576 / 708 | 576 / 715 |
| All in the air, then down | 591 / 3,706 | 603 / 3,434 | 244 / 981 | 231 / 914 |
| One pit | 2,239 / 2,765 | 2,258 / 2,754 | 597 / 907 | 609 / 868 |

What it says:

- **The same rays meet the same things:** of the 30,000, none meets something in one library alone, and the nearest is at the same distance within 0.02 mm, 0.22 beside the usual Jolt.
- **A ray costs 5 to 37 % less than in Jolt with the same precision,** and 4 to 34 % less than in the usual one, but for all that a wheel's ray meets, 1 % more.
- **A car's four rays fit in its sub-step's budget:** 13 µs alone and 7 among thirty others on a Ryzen 7 5800X, some 7.8 and 4.2 here, by the 1.66 between the two that [M7.5a2](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d) takes. They are 12 and 22 % of it. At 960 times a second, 0.9 ms of each second. To look at the world is apart, once a step.
- **A step costs at most 2 % more than it did,** and 5 % less on eight threads where every body changes place at each step.
- Not measured: another processor, rays asked from several threads at once.

## N9, CI's jobs with uwui on the engine's own Vulkan

CI's jobs on 2026-12-31, on N9's pull request (`16e4e0b9`), beside `main` just before (`5d1bc526`):

| Job | `main` | Pull request |
|---|---|---|
| `check (headless)` | 21 min 11 s | 23 min 14 s |
| `check (windowed)` | 14 min 9 s | 15 min 36 s |
| `check (windowed-vulkan)` | none | 13 min 2 s |
| `check (game)` | 14 min 1 s | 13 min 26 s |
| `check (game-vulkan)` | none | 15 min 6 s |
| `check (vulkan)` | 9 min 1 s | 12 min 8 s |
| `check (lint)` | 8 min 58 s | 9 min 16 s |
| `check (gles)` | 4 min 55 s | none |
| `check (miri)` | 2 min 27 s | 2 min 33 s |
| `windows-release` | 10 min 59 s | 19 min 13 s |
| `windows (tests)` | 25 min 33 s | 23 min 1 s |
| `windows (game)` | 6 min 53 s | 8 min 10 s |
| `windows (render)` | 5 min 42 s | 6 min 17 s |

Two pass the limit of 20, as they did on `main`. Of the 23 minutes of `check (headless)`, six and a half build the workspace, eight and a half are its tests, of which those of `slime-physics` take some three and a half, and those of `slime-gfx` half a minute.
The renderer's own time by each backend waits for a cool machine (`docs/debt.md`).

## M6c.Q4b, the journal forced to the disk

On a Ryzen 7 7800X3D, 2026-12-31, a release build, btrfs on two NVMe disks, the machine busy with other work (a load of 20 on its 16 threads): the worst figures are partly that work's.
`cargo test --release -p slime-editor --test files what_a_journal_costs -- --ignored --nocapture`, `TMPDIR` on each disk, before (`b37a1062`) and after. A step renames an entity of a small level; 2,000 of each.

| A step, on the editor's thread | Usual, before | Usual, after | 99th percentile, before | 99th percentile, after |
|---|---|---|---|---|
| First disk, one each millisecond | 20 µs | 21 µs | 44 µs | 123 µs |
| First disk, one each 8 ms | 60 µs | 76 µs | 215 µs | 736 µs |
| Second disk, one each millisecond | 37 µs | 34 µs | 130 µs | 238 µs |
| Second disk, one each 8 ms | 49 µs | 65 µs | 149 µs | 186 µs |

An entry alone, written by a throwaway script that forces it on the thread that writes it, or on another:

| | Usual | 99th percentile | Worst |
|---|---|---|---|
| Not forced, first disk | 0.011 ms | 0.021 ms | |
| Forced on the same thread, first disk | 0.60 ms | 2.9 ms, 47 with one each millisecond | 226 ms |
| Forced on the same thread, second disk | 2.7 to 2.9 ms | 6 to 7.5 ms | |
| Forced by another: what the writer waits, first disk | 0.014 ms | 0.038 ms | 1.1 ms |
| Forced by another: until it is on the disk, first disk | 0.60 ms | 4.7 ms | 9.0 ms |
| Forced by another: until it is on the disk, second disk | 2.7 ms | 5.8 ms | 14 ms |

A level opened from its journal, on the first disk: many steps, saved or not, then one that is not.

| Steps | Saved | Journal, after | Opened, before | Opened, after | Opened again, before | Opened again, after |
|---|---|---|---|---|---|---|
| 1,000 | no | 174 KiB | 7.7 ms | 9.1 ms | 7.5 ms | 8.9 ms |
| 1,000 | yes | 175 KiB | 8.3 ms | 8.7 ms | 8.7 ms | 8.5 ms |
| 10,000 | no | 1.7 MiB | 91 ms | 98 ms | 85 ms | 88 ms |
| 10,000 | yes | 1.7 MiB | 79 ms | 15 ms | 87 ms | 0.9 ms |
| 100,000 | no | 17 MiB | 1.02 s | 0.94 s | 1.02 s | 1.10 s |
| 100,000 | yes | 17 MiB | 0.95 s | 0.21 s | 1.10 s | 0.009 s |

What it says:

- **To force each entry costs the editor's thread at most some 16 µs more at the usual step,** under half a percent of a frame at 240 Hz; on that thread itself, it would miss frames whenever the disk is busy.
- **An entry is on the disk within 6 ms, 99 times in 100:** what a crash of the machine may cost.
- **The seals make the journal 15 % longer.**
- **256 KiB of entries kept before a save** are some 1,500 steps of this kind, played again in some 13 ms.
- Not measured: a quiet machine, a hard disk, Windows.

## M7.5a5, grounds beside Jolt, Ryzen 7 7800X3D

Commit `5add9b41`, on 2027-01-01, by `slime-physics-reference`, with the tools and versions of [M7.5a2](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d). The machine was quiet: other programs took 0.43 of a core at most. Each figure is the median of five runs, in turns with Jolt's, which has
places in double precision, as `slime-physics` has them.

What a ground of 999,698 triangles takes, on one thread: 708 by 708 heights, or the same triangles as a list. The memory is read as the program's `grounds` says.

| Ground | Library | Made in | Kept in | Bytes a triangle |
|---|---|---|---|---|
| Heights | `slime-physics` | 36 ms | 7.4 MB | 7.4 |
| | Jolt | 20 ms | 1.5 MB | 1.5 |
| A list | `slime-physics` | 363 ms | 44.7 MB | 45 |
| | Jolt | 430 ms | 15.7 MB | 16 |

A step of 2,000 boxes in heaps of five, microseconds, usual / worst as M7.5a2 tells them. *Slab* is the large world of M7.5a2, with its 18,000 walls; *level* is the same, its floor a million level triangles; *hills* are a million triangles that rise by 30 cm at most from one corner to the next, without walls, given by their heights, then as a list.

| Scene | Threads | `slime-physics` | Jolt | `slime-physics`, falling | Jolt, falling |
|---|---|---|---|---|---|
| Slab | 1 | 1,622 / 1,693 | 2,010 / 2,079 | 1,676 / 2,115 | 2,161 / 3,203 |
| | 8 | 392 / 493 | 426 / 478 | 444 / 667 | 466 / 595 |
| Level | 1 | 2,204 / 2,319 | 2,071 / 2,205 | 2,489 / 3,110 | 2,266 / 3,474 |
| | 8 | 518 / 597 | 407 / 443 | 531 / 785 | 428 / 572 |
| Hills | 1 | 3,033 / 3,157 | 1,932 / 2,077 | 2,792 / 3,538 | 2,120 / 3,541 |
| | 8 | 769 / 932 | 392 / 424 | 762 / 1,020 | 402 / 579 |
| Hills, a list | 1 | 3,047 / 3,168 | 1,935 / 2,060 | 2,820 / 3,527 | 2,133 / 3,538 |
| | 8 | 765 / 925 | 389 / 426 | 773 / 939 | 401 / 585 |

Rays on the hills, as [M7.5a4](#m75a4-rays-beside-jolt-ryzen-7-7800x3d) asks them, 10,000 of each, nanoseconds a ray:

| Rays | Asked | `slime-physics` | Jolt |
|---|---|---|---|
| A wheel's | the nearest | 510 | 429 |
| | whether there is any | 454 | 317 |
| | all | 498 | 442 |
| Level | the nearest | 435 | 324 |
| | whether there is any | 354 | 294 |
| | all | 554 | 464 |
| Down | the nearest | 512 | 430 |
| | whether there is any | 458 | 317 |
| | all | 504 | 446 |

A car's four rays, the nearest of each, take 1.78 µs on the hills, and 1.09 on the slab.

Worlds without a ground, before (`cd5ea7a1`) and after, microseconds, usual / worst:

| Scene | 1 thread, before | 1 thread, after | 8 threads, before | 8 threads, after |
|---|---|---|---|---|
| Boxes | 1,627 / 1,708 | 1,622 / 1,693 | 395 / 506 | 392 / 493 |
| A third of balls | 1,782 / 2,396 | 1,762 / 2,601 | 526 / 661 | 526 / 649 |
| A third of stools | 2,661 / 3,513 | 2,672 / 3,524 | 680 / 1,122 | 678 / 1,132 |
| Loose | 799 / 844 | 790 / 833 | 223 / 294 | 220 / 280 |

What it says:

- **Bodies on hills take 1.6 times what they do in Jolt on one thread, and twice on eight;** on level triangles, 6 and 27 % more. What holds a body on a ground is found anew at each step.
- **2,000 awake on hills are over their budget:** 1.1 ms on a Ryzen 7 5800X is 0.66 here, by the 1.66 between the two that M7.5a2 takes. They take 41 % more at worst, and 54 % where they fall; on level triangles 10 % less, and 18 % more where they fall.
- **A ground of a list is made in 16 % less time than in Jolt,** one of heights in 1.8 times as much, and they take three and five times the memory.
- **A ray on a ground costs 13 to 45 % more than in Jolt.** A car's four take 23 % of its sub-step alone, and 42 % among thirty others.
- **To look whether a part went into the ground** (`src/crossing.rs`) takes 1 % of a step on hills.
- **Worlds without a ground** cost what they did, within 2 % at the usual step; the worst moves by more from one run to the next, by 9 % for balls on one thread.
- Not measured: Jolt as it is built by default, 900 and 1,500 bodies on hills, balls and furniture on them, another processor.

## M7.5a6, hulls beside Jolt, Ryzen 7 7800X3D

Commit `69ba5d8a`, on 2027-01-01, by `slime-physics-reference`, with the tools and versions of [M7.5a2](#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d). **The machine was not quiet:** other programs kept every core busy throughout. So what judges here is what `perf stat` counts of
the program itself, on one thread, over a whole run: its instructions, which a load does not change, and its cycles, which it changes little. The times are told for their order of size alone. Each figure is the median of three runs, in turns with Jolt's, which has places in double precision.

*Stones* is the large world of M7.5a2, 2,000 bodies in heaps of five, a third of them hulls of 8 to 31 points; *scree* is 2,000 such hulls on the hills of [M7.5a5](#m75a5-grounds-beside-jolt-ryzen-7-7800x3d); *quarry*, 2,000 of them in one great heap in a pit.

| Scene | Library | Instructions, thousand millions | Cycles, thousand millions | A step as it falls, µs | A step settled, µs |
|---|---|---|---|---|---|
| Stones | `slime-physics` | 41.8 | 27.2 | 6,750 | 5,440 |
| | Jolt | 22.0 | 15.5 | 7,900 | 2,860 |
| Scree | `slime-physics` | 129.6 | 86.3 | 17,290 | 19,560 |
| | Jolt | 22.1 | 17.1 | 11,820 | 2,820 |
| Quarry | `slime-physics` | 173.3 | 141.5 | 29,790 | 32,150 |
| | Jolt | 55.4 | 53.0 | 18,100 | 11,640 |

Worlds without a hull, before (`4efa5319`) and after, thousand millions of instructions, then of cycles:

| Scene | Before | After |
|---|---|---|
| Boxes | 24.9 / 12.8 | 25.2 / 13.3 |
| A third of balls | 24.6 / 13.9 | 24.8 / 14.1 |
| A third of stools | 39.1 / 22.8 | 40.2 / 23.7 |
| One great heap | 32.7 / 18.3 | 33.8 / 19.6 |
| Hills | 40.8 / 23.9 | 41.5 / 24.4 |

To make a hull takes 0.1 ms from 20 points, 0.3 from 64 and some 0.1 s from 65,536, 1.9 at worst, as they are refused for being too many: of points all around the edge of a thin lens. To copy the large world takes some 23 µs where it took 18, and 35 to 55 with a third of hulls.

What it says:

- **Where a third of the bodies are hulls, a run takes 1.8 times the cycles that it does in Jolt;** a great heap of hulls 2.7 times, and hulls on hills 5 times. Once all rests, Jolt does nearly nothing for the pairs that did not move, and here each is looked at again.
- **Worlds without a hull take 1 to 3.5 % more instructions,** most in one great heap: what two boxes ask is asked through the same way as what hulls do.
- Not measured: eight threads, a quiet machine, and so the share of the budget. [M7.5a9](plan/m7.5a.md#step-1-shapes-and-queries) measures step 1 whole.
