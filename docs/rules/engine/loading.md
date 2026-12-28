# Assets asked for, loaded, copied and dropped

Concerns: `crates/slime-render/src/cache.rs`, `crates/slime-render/src/loads.rs`, `crates/slime-gfx/src/upload.rs`,
`crates/slime-world-render`

How a program brings its meshes, materials and textures to the GPU while its frames go on, and when it lets them go. The
loads and the *asset cache*, `AssetCache`, are in `slime-render`; the copies to the GPU, in `slime-gfx`; the *bridge* that
asks for what a world draws, in `slime-world-render`. The files come from [the asset pipeline](cooking.md).

## Asking for an asset

- **A world names assets by their IDs, and holds no handle:** its components stay plain data, which saves, scene files and
  reflection read. The cache knows nothing of a world.
  ([ADR-0084](../../adr/0084-what-the-world-draws.md),
  [ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md))
- **A request asks for meshes together,** and brings the materials and textures that they need. It gives a *handle* for
  each mesh, let go of on its own. While one handle of it lives, a mesh stays, or keeps loading.
  ([ADR-0128](../../adr/0128-asset-requests.md))
- **Whoever needs an asset holds its handle:** the bridge, for each mesh that the world names and does not hide; a game, for
  what it fetches ahead; the editor, for its thumbnails and previews, once it has some. A frame keeps what it draws alive
  until it is drawn, but holds nothing in the cache. ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md),
  [ADR-0128](../../adr/0128-asset-requests.md))
- **Three priorities:** `Now`, what a view draws and lacks; `Soon`, what a game fetches ahead; `Later`, the editor's
  thumbnails and previews, and what is far ahead. A load goes by the most urgent of its handles, then in the order in which
  the loads started; so do its copies. A handle may change priority while it lives.
  ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md),
  [ADR-0128](../../adr/0128-asset-requests.md))

## A load

- **It runs in the background,** as background tasks of [the engine's pool](tasks.md), without a thread of its own. The
  program asks at each frame whether it is done.
  ([ADR-0073](../../adr/0073-loading-scenes-in-the-background.md),
  [ADR-0107](../../adr/0107-the-execution-model.md))
- **It arrives whole.** A program takes a scene (`SceneLoad`) once everything is there, never a part of it; the meshes that a
  request loads arrive together. ([ADR-0072](../../adr/0072-stage-4b-live-assets.md),
  [ADR-0128](../../adr/0128-asset-requests.md))
- **Two tasks of loads run at once, at most,** in the whole process, whatever the pool's threads: more competed with the
  thread that draws, and frames came late.
  ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **A load that nothing holds stops,** without making the frame wait. Dropping a `SceneLoad` or the cache, or taking back
  the cache's requests, does wait for the tasks that run: none then holds the `Gpu`, which would keep a lost device alive.
  ([ADR-0073](../../adr/0073-loading-scenes-in-the-background.md), [ADR-0128](../../adr/0128-asset-requests.md))
- **In the cache, a mesh fails alone,** with its error, and the others of its request arrive. It is not asked for again until
  the cooked data changes. A scene's load fails whole, with the first error.
  ([ADR-0128](../../adr/0128-asset-requests.md))
- **A panic in a task** is raised again where the load is taken. In the cache, the meshes of that load count as failed.
  ([ADR-0073](../../adr/0073-loading-scenes-in-the-background.md), [ADR-0128](../../adr/0128-asset-requests.md))

## The copies to the GPU

- **One owner, the renderer's `Uploader`,** makes the copies of all that loads bring. The tasks write into its buffers,
  outside wgpu's locks; its one thread submits the copies after the frame's own work, at most a budget of bytes per frame.
  A load takes longer, rather than the frames. ([ADR-0107](../../adr/0107-the-execution-model.md),
  [ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **The budget holds while frames are drawn.** Before the first one, and once 100 ms have passed without one, the copies go
  whatever it is: they hold up no frame, and a program may wait for a load before it draws.
  ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **The budget and the count of tasks are set by measuring,** against [the quality bar](quality-bar.md), which lets no frame
  be late while something loads. The benchmarks `loading.zone` and `loading.textures` give the longest frame.
  ([ADR-0107](../../adr/0107-the-execution-model.md),
  [ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))
- **What a program makes itself, and draws in the same frame,** is copied at once, outside the budget:
  `Gpu::create_texture`, `Renderer::create_texture`, `Renderer::create_mesh`.
  ([ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md))

## Keeping and dropping

- **What nothing holds stays while there is room.** It is *releasable*: what leaves the screen for a moment is not loaded
  again. Past the budget of its kind, textures or meshes, the cache drops the releasable ones, the least recently held
  first; never one that is held. When that is not enough, it says so.
  ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md),
  [ADR-0128](../../adr/0128-asset-requests.md))
- **Meshes go by page.** They share large buffers, *pages*, whose memory comes back only when a page is empty. So the budget
  counts pages, and the cache drops one whole, once all its meshes are releasable. Its pages are its own, apart from those
  of the meshes that a program makes itself. ([ADR-0128](../../adr/0128-asset-requests.md))
- **A budget decides what to drop, and never refuses a creation.** It counts what the cache creates, without what the
  driver adds. [Memory that runs out](gpu-loss.md#memory-that-runs-out) is another matter.
  ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md))
- **By default,** the two budgets share the video memory that the handheld [tier](tiers.md) has for assets, three quarters
  of it for textures. A game changes them (`AssetCache::set_budgets`).
  ([ADR-0128](../../adr/0128-asset-requests.md))

## New cooked data, a lost device

- **Handles stay valid through both,** as the world's IDs do.
  ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md))
- **After new cooked data,** `AssetCache::reload` [loads again](hot-reload.md) what changed of what handles hold, and drops
  what none holds. A mesh that cannot be made again stays as it was; one that the new data no longer names goes, and its
  handles say it is missing.
  ([ADR-0128](../../adr/0128-asset-requests.md))
- **A cache serves the renderer that it was made with, on its device,** and then loads without it. After a lost device, the
  program makes a new cache with the new renderer, and gives it the requests of the old one (`into_requests`,
  `with_requests`): what handles hold loads again, at its priorities.
  ([ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md), [ADR-0128](../../adr/0128-asset-requests.md))

## Not built yet

- **Requests name images too,** the interface's, at [M6c.7](../../plan/m6c.7.md). Until then, a program
  gives them itself. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md))
- **One budget of memory for every load and every renderer,** at
  [M7.6](../../plan/m7.6.md), part 2. Until then, nothing holds back loads that read faster
  than their copies go, and each renderer has a budget of copies of its own ([known debt](../../debt.md)).
- **Textures streamed by their levels of detail,** at [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012): past
  the budget, the finest levels of a far texture go first, not the whole texture, so that an object shows blurred, never
  missing. ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md))
- **A rank computed at each frame,** then too, among the requests of one priority, from an object's size on the screen and
  its distance. ([ADR-0113](../../adr/0113-asset-requests-residency-and-priorities.md))

## See also

- [What the world draws](world-draws.md): what the bridge does with what is loaded
- [Hardware tiers](tiers.md): the memory of each
