# Known debt

This file holds the engine's known debt that is still open.
Each item says what is missing or wrong, why it stayed, and where it is followed, when it is: a milestone, a stage or an issue.
A milestone to come, a file of its own in [`plan/`](plan), is named here by the items that it settles: whoever begins one searches this file for its name. An item leaves this file once settled.
What the code does by choice, and its documentation says, is not debt.
Items that a contributor could take on alone are also GitHub issues, linked from the item; this file stays the reference.

## Decisions left open

Where two decisions of the past contradict each other, or leave a case out. Each waits for the owner, and is put when a milestone needs its answer: read the code and the decisions it
names again first, since one of them may have settled it. Once answered, it goes on its topic's [page of rules](rules/README.md), and leaves this list.

- **A save that holds a newer version of a type that the program knows:** the whole save refused, or that value alone left out ([ADR-0080](adr/0080-reflection-and-serialization.md), [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).
  Followed at [M7.6](plan/m7.6.md), part 4.
- **A save in parts of which one is refused:** the whole save refused, or the others loaded ([ADR-0096](adr/0096-the-files-the-engine-reads.md), [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).
  Followed at [M7.6](plan/m7.6.md), part 4.
- **The cells of a large world:** computed from a level when it is cooked, or a file each ([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md), [ADR-0208](adr/0208-the-engines-promises-and-systems.md)).
  Followed at [Stage 10a](ROADMAP.md#stage-10a--large-worlds--012).
- **The engine's frames drawn just in time:** on winit, today's windowing library, or once the engine stands on uwui's layer ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md), [ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)); [M6c.Q2f](plan/m6c.q2f.md) needs it.
- **Screen readers in *Hunna Wood*'s editor:** given as in the examples' editor, or left out as in the game ([ADR-0146](adr/0146-screen-readers.md)).
- **The budget of power on the owner's present graphics card,** which was set on the former one ([ADR-0193](adr/0193-first-measures-of-resources.md), [ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).
  On the former one, *Hunna Wood* added 37.6 W to the desktop's, where the budget is 50 W; on the present one, 56.7 W above the desktop before it, 38.7 W above the desktop just after, the card slow to come back to its rest ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)).
  To measure first: `scripts/resources.sh --gpu`, with a longer wait once the game ended.
- **The editor's texts:** through tables of translation from now on, or once uwui reads messages ([ADR-0207](adr/0207-what-slimeengine-is-to-become.md), [ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)).
- **The royalty of a game that uses the services sold around the engine:** from the first sale, or above the threshold of the others ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).
- **What passes from the engine to uwui:** the licence of engine code written again there at the port ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md), [ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)); under which terms `slime-color`, which stays here under MIT OR
  Apache-2.0, takes contributions ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).

## What is missing or wrong

- **The engine's device reserves large blocks of video memory** ([measured at M6d.0a](measurements.md#m6d0a-the-renderer-against-the-canvas-and-a-program-on-uwui)).
  `slime-gfx`'s `Gpu::new` keeps wgpu's default hint, `MemoryHints::Performance`, whose allocator reserves its blocks at their largest.
  A game fills them; a small program that draws only an interface never does, and pays for them in video memory.
  uwui's desktop host opens its own device, by Vulkan, Direct3D 12 or Metal itself, and takes only the memory that its renderer asks for ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)): an application on uwui no longer pays.
  Smaller blocks may cost a game allocations in more pieces: not measured; followed at Stage 7's planning, with one memory budget for every load and renderer, [M7.6](plan/m7.6.md)'s, part 2.
- **What a load reads waits in staging memory until its copies are submitted** ([ADR-0118](adr/0118-the-task-pool-and-the-copies-to-the-gpu.md)).
  The renderer's uploader sends at most a budget of bytes per frame; nothing holds back loads that read faster.
  A load of many hundreds of megabytes keeps them in the CPU's memory while it lasts.
  The asset requests rank loads and stop those that nothing holds, but hold none back ([ADR-0128](adr/0128-asset-requests.md)).
  Each renderer has its own uploader: two renderers send twice the budget.
  The budget, and how many loads' tasks run at once, were measured on the owner's RX 6900 XT alone.
  Followed at [M7.6](plan/m7.6.md), part 2.
- **No test sees that a windowed run answers its channel while its GPU is behind** (`WindowedDriver::next_wake`, `crates/slime-app/src/windowed.rs`), **nor that it draws the prompt again after a drawing that failed.**
  A frame runs for the tool while the GPU is behind, and draws nothing. Lavapipe never falls behind, and `tests/gpu_behind.rs`, which has a GPU that does, runs on Windows alone, without a channel.
  A drawing of the prompt that fails is tested without a window (`Frames::render`, `crates/slime-app/src/app.rs`): in a window, only a hook in the engine for the test would make it fail.
  Followed at [M6c.Q2f](plan/m6c.q2f.md), whose pacing replaces this one.
- **A cancelled `attach_program` leaves its prompt up** ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
  `slime-mcp` gives the call up at once, but the thread that attaches waits on until the person answers or the client's ten minutes pass, its hello still asking; an agent that tries again meanwhile is asked about behind it.
  `uwui_agent_channel::Client::attach` cannot be cancelled yet.
  Followed at what uwui does [beside Pluto](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#beside-pluto-what-stage-1-left).
- **`slime-mcp`'s connections to a program cannot be cancelled while they wait for its welcome** ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)).
  `slime_channel::Client::connect` waits up to a minute for the program's welcome, and nothing cancels it; three of the server's connects take it: `start_game`'s, `drive_played_game`'s, and the one that replaces a connection broken.
  A start given up while it connects kills its program only once the welcome came: a program that said where it listens and then never welcomes runs on that minute once `stop_game`, or the call's cancel, gave its start up; the server's other calls answer meanwhile, and a new start runs.
  The server's end kills the program of a start that connects, and leaves the two others at most ten seconds.
  No test has `stop_game`, or the call's cancel, give a start up after its program said where it listens: that program is killed only after the minute of the welcome.
  Until the audit of Stage 6d, it waited the 600 s of an answer. Followed at [the port](rules/engine/following.md#the-port), which takes uwui's channel as it is then.
- **No measure from input to present has agents at work** ([ADR-0252](adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)).
  `scripts/input-to-present.sh` starts its programs without a channel, and gives no agent: the budget of a frame for the tools' requests is judged by a headless run's frames alone.
  Followed at what uwui does [beside Pluto](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#beside-pluto-what-stage-1-left).
- **A case that uwui's enumerations gain is told to the engine by no compiler** ([ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md)).
  They are `#[non_exhaustive]`: the engine and its examples match them with a behaviour for the cases they do not know, nothing drawn, a plain container read. Who moves uwui's commit follows by hand what it added.
- **An `expect` on what comes from outside is found by review alone** ([ADR-0291](adr/0291-a-panic-says-why-no-bare-unwrap-outside-tests.md)).
  `clippy::unwrap_used` refuses a bare `unwrap()` outside tests; an `expect("…")` names its invariant, and no lint tells an invariant from an input. The tests of damaged files catch what review misses (ADR-0102).
- **Two helpers write an error and its causes on one line** ([ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md)).
  `slime_app::error_chain`, for a program's log, and `slime_channel::why`, for a tool, which `slime-mcp` takes, write the same, the first leaving out a cause whose text the chain holds already.
  The build for shipping links no `slime-channel`, and `slime-channel` lies below `slime-app` and links no logging: neither can take the other's.
  `why` is uwui's now, which `slime-channel` only exports again.
  Followed at [M7.6](plan/m7.6.md), part 1, which gives the log a home below both.
- **Some answers that may grow are not paged** ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
  `editing/history` gives its steps and its selection whole, `world/entity` an entity's components whole, `play/report` a report whole, `play/pick` and `world/entity` an entity's identity and name whole: past the tool's line, each is `TOO_LARGE` for good.
  Followed at what uwui does [beside Pluto](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#beside-pluto-what-stage-1-left).
- **A page of the editor's journal is read on the editor's thread** ([ADR-0265](adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md)).
  Its work stops once its share of the frame has passed, past a floor of 4 KiB of text, the first of its reads, but a read from a slow or remote disk, a NAS, may still take a frame; a file out of the system's cache costs more ([`measurements.md`](measurements.md#m6d9a1b3b2-the-editors-journal)).
  Pages that wait at the journal's end read nothing until it grows; then each page that they ask, those of the same cursor and bytes once, reads its floor in that frame ([ADR-0310](adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)).
  Reading it on another thread needs a `Editing::edit` that answers later.
  Followed at [M6c.Q2f](plan/m6c.q2f.md), which holds the editor's frames to the display's rate.
- **A panicked run leaves the readers of its waits in the interface** ([ADR-0316](adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)).
  `slime-app` clears its waits on elements as its run stops, but not after a panic, which calls no `stop`: a host that keeps its interface past a panicked run keeps those readers, each one of the interface's 64 slots.
  Followed at what uwui does [beside Pluto](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#beside-pluto-what-stage-1-left).
- **No test tells when the editor's window acts** ([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).
  It acts on what the user asked in its `update`, so that it shows in the image of that frame; were it done in `extract`, an image later, no test would fail: `slime-app`'s check the order for a presentation of their own.
  Followed at [M6c.Q2f](plan/m6c.q2f.md), which measures the editor's frames.
- **An answer of the development channel came late once, unexplained.**
  Under a load near 40, a cancelled edit's answer came past the 30 s that `slime-app`'s test waits for it. It was not seen again in 60 runs of the channel's tests under such a load, on 2026-12-30.
  Followed the next time that it is seen, with the log of the run.
- **The development channel scripts keys only, and captures windowed runs only** ([ADR-0122](adr/0122-the-development-channel.md)).
  A tool presses and releases keys, not the mouse nor text; an agent reaches an interface through its elements' actions ([ADR-0143](adr/0143-what-agents-see-of-the-interface.md)).
  A run without a window has no image to capture.
  The channel measures frame times and the reports that a game gives, its views' statistics among them.
  A component's reference to an entity without a persistent identity is read as no entity, `""`, and written back so.
  A window's image carries the copy-source usage wherever the system offers it, at every frame, captured or not; its cost to a driver is not measured.
  Each later milestone exposes its system to the channel ([ADR-0116](adr/0116-stage-6-in-two-halves.md)).
  Followed at [M7.15](plan/m7.15.md).
  A tool reads an interface only in a windowed run too, from its last frame ([ADR-0143](adr/0143-what-agents-see-of-the-interface.md)).
- **The first frame that draws shadows costs more, and more still while a scene loads** ([ADR-0074](adr/0074-uploading-textures-without-holding-up-frames.md)).
  It makes the renderer create its shadow atlas and its frame again.
  During a load, the GPU, busy with the load's copies, presents that frame late: past 33 ms in some runs, measured before M6a.2.
  M6a.2 budgets the copies once a frame is drawn, not those before the first frame, which it waits for; not measured since.
  *Hunna Wood* draws shadows from its first frame.
  Creating the atlases with the renderer would remove it, at a cost in memory for every program, shadows or not.
  Followed at [M7.6](plan/m7.6.md), part 8.
- **The zone costs up to 8 s per frame on lavapipe**, the checks' CPU driver; the RX 6900 XT takes under 2 ms.
  Most of it goes to the sun's four 2048 × 2048 shadow cascades, through which thousands of overlapping leaf cards are drawn with a shader that discards.
  The checks run the game for one frame by day, one at night, two around a lost device and one resumed from the save fixture.
  Smaller oak cards, four times as many (M4b.8), changed it little: the day's shadow pass took 6.0 s instead of 6.2 s, in a release build.
  Leaves that cast no shadow in the farther cascades would lower it; to measure with views of the zone.
- **The engine's frames follow a schedule, not the display's refresh** ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md); issue [#1](https://github.com/Slime-Corp/SlimeEngine/issues/1)).
  With Mailbox, the default, `AppConfig::max_frame_rate` paces frames, 60 a second unless the program changes it, as no program but the `window` example does; on Wayland, a frame also waits for the compositor's frame callback.
  At 60 Hz, an image is now and then shown twice and the next one dropped; at 144 or 165 Hz, 60 frames a second last 2 or 3 refreshes in turn: judder in motion.
  A game can raise the rate to the display's, which the engine does not report, or choose `PresentMode::Fifo`, one image per refresh, which can stall (next item).
  The editor's input to present in motion is over its budget of one frame ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)).
  Decided by [ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md): frames on each platform's signal, drawn just in time, as uwui's desktop host draws; followed at [M6c.Q2f](plan/m6c.q2f.md).
- **A Windows session's end, and a console closed, stop the engine's programs without a clean end** ([ADR-0012](adr/0012-clean-shutdown-on-termination-signals.md)).
  The engine's host leaves a session's end to Windows, where uwui's gives the application its `stop`: winit does not report the messages that tell a window of it, and Windows sends no console event to a process that loaded `user32.dll`, as every engine process has.
  What a game saves in its simulation's `stop` is then lost: for *Hunna Wood*, the run since the last F5 (ADR-0088).
  A program open as the session ends also counts as a crash in [the hours of use](rules/engine/crash-reports.md#the-hours), and its next start says so: on Windows, the share without a crash is told worse than it is.
  Closing the console that the program runs in ends it at once: Windows ends the process as soon as `ctrlc`'s handler returns (`crates/slime-app/src/signal.rs`), and the handler does not tell that event from Ctrl+C. Ctrl+C and Ctrl+Break ask. Asking for the close needs a handler of Windows' own, or a dependency: the owner's to decide.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)), or sooner by the first game given to players on Windows.
- **Without Mailbox, presenting can still stall the loop.**
  Windows that do not offer it, and applications that choose `PresentMode::Fifo`, wait for the display: one frame per second for a hidden window on niri.
  In a headless Weston with lavapipe, `acquire` waits for Weston's frame callbacks as long as the machine's load makes it.
  120 frames of the `window` example took 9 to 25 s on 2026-10-12 (release build; 15 s with waits of 130 ms on average), against 2 s with Mailbox.
  Followed at [M6c.Q2f](plan/m6c.q2f.md).
- **A hidden window keeps drawing on X11, and in the engine's host on Windows when it is covered**, at the scheduled rate (2 to 3 % of one CPU core on the development machine).
  A program run on demand, as the editor (`AppConfig::on_demand`), draws only when woken.
  On Wayland, a hidden window draws when the compositor sends it a frame callback: never in Weston, once a second in niri ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
  On X11 and macOS, a window covered whole holds its frames once the system says so ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)); under a compositing manager, Xwayland included, the X server reports every window visible, and the window keeps drawing. Windows tells no covered window through winit, and DXGI's `DXGI_STATUS_OCCLUDED` never comes under the flip model that wgpu uses; uwui's desktop host holds the frames of a window hidden or covered there; the engine's host, on winit, does not: *Hunna Wood* running, covered whole, drew on (seen on 2026-12-25). Paused, it still draws the images that its window's events ask, as the focus that the cover takes, then rests, covered still.
  On Windows, a minimized window, of size zero, draws nothing and wakes not at all (ADR-0187): seen once on a hosted machine, on 2026-12-24 ([H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)), once the frames already submitted were drawn; no test keeps it.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **The engine's bound on the images that a GPU has not finished was not tried on a graphics card on Windows** ([ADR-0344](adr/0344-images-that-never-queue-up.md)).
  CI checks it on WARP, which the processor imitates; on Linux, it held on 2026-12-24 on the small graphics of a Ryzen 7 7800X3D ([`measurements.md`](measurements.md#f1-images-that-never-queue-up)), which no test keeps: Lavapipe finishes each image as it is presented. CI's test resizes the window from the program; a border dragged with the button held was tried by hand once, on WARP.
- **The main thread still waits for the GPU, for two images at most, in three rare places** ([ADR-0344](adr/0344-images-that-never-queue-up.md)).
  They are the end of a run whose device was given up while it works, for lack of memory or by `Gpu::lose`; a surface made again after its loss (`Surface::make_again`); and a device replaced (`Surface::restore`): wgpu waits as it drops the old one. With images of 3 s, simulated, each held the events and a stop for 5 to 6 s. A driver's own loss returns at once.
- **A surface's configuration that the graphics API refuses may leave another thread waiting for ever** (`Gpu::wait_idle`).
  wgpu 30 then drops, without calling them, the closures of the work that it found finished; the engine's count of images no longer depends on them. Read in `wgpu-core`, not seen; not reported to wgpu yet.
- **A window that holds its frames** ([ADR-0187](adr/0187-a-hidden-window-at-rest.md), [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)), hidden on Wayland, minimized on Windows, covered on X11 and macOS, or while its surface is given up, runs a frame only for what asks from outside.
  A run with a frame limit (`--frames`) does not reach it while hidden.
  A game that must go on while hidden, a server's or a multiplayer game's, cannot.
  A capture asked of a minimized window on Windows, or of a covered one, is never answered, and runs a frame every 100 ms until the window shows; one asked while the surface is given up waits until it is made again.
  A hidden window wakes once at the start of each hold, for a frame that finds a device lost before the run knew it, whose last image never reached the compositor.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **wgpu's errors panic, in release builds too** (ADR-0016): a use of wgpu that it rejects is treated as a bug.
  Logging the error and dropping the frame is to consider before games ship.
  Running out of GPU memory is not such a use: creations return `GfxError::OutOfMemory`; memory that runs out where no caller hears of it gives the device up, which stops the run (ADR-0044).
  The engine avoids the rejections that the environment can cause.
  A window larger than the device's largest image is drawn at that size (`Surface::resize`).
  A shader or pipeline that the driver rejects is an error: `GfxError::Shader` or `GfxError::Pipeline` on Direct3D 12; `GfxError::DeviceLost` on Vulkan, where wgpu takes the driver's failure for a lost device.
  A surface that the graphics API refuses to configure counts as lost (ADR-0025); not tested, as nothing the tests control makes a conformant driver refuse one.
- **A lost GPU device is replaced only for the presentations that say so** (ADR-0075; issue [#2](https://github.com/Slime-Corp/SlimeEngine/issues/2)): the engine's own, `slime-presentation`, and the editor's.
  A program that writes its own without it, as the examples `scene`, `window` and `interface`, stops with an error; winit allows one event loop per process, so carrying on means starting the process again.
  A real driver reset is checked by hand only; on Linux, the game goes on after one only where the compositor survives it, as KDE Plasma's KWin does and niri does not (seen in October 2026, ADR-0075).
  A restore that fails in a windowed run is not tested, nothing making one fail there; so nothing tests that `run` then returns the application's error first (ADR-0103).
  Not followed yet.
- **Three behaviours of wgpu 30 are worked around, and not reported to its authors** ([ADR-0103](adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md)).
  wgpu holds a device invalid before it reports the loss, without a way to ask, and reports the use of objects created in between as a misuse: the engine asks with a buffer of 4 bytes after each creation, and once after each draw of uwui through its door (ADR-0244).
  `slime-app`'s bridge, which draws uwui through that door and cannot ask, fills the buffer of a canvas's items that it grows through its mapping, which a buffer made on a lost device refuses: wgpu would refuse to write it through the queue, a misuse that no loss excuses.
  `Device::poll` panics on a lost device: the engine waits for the GPU by submitting empty work, which wakes later than a poll would (`Gpu::wait_idle` says how much).
  On Vulkan, wgpu panics when it destroys a swap chain whose image work in flight still holds: the engine releases a surface's last image before its swap chain.
  Reporting them waits for the owner's agreement, which P3 asked.
- **In capture tools, the sky pass shows as a second `scene`.**
  A pass is named after its target; the sky pass draws into the scene's high-dynamic-range target, after the scene pass (`declare_frame` in `crates/slime-render/src/renderer.rs`).
  Only its pipeline is named `sky`.
  Seen in RenderDoc on Direct3D 12 (M3b.9).
  Followed at [M7.6](plan/m7.6.md), part 8.
- **Frames pause on Windows while the user moves the window, holds its title bar or a border, or opens the system menu**.
  The system then runs its own loop, where no redraw arrives and the engine's loop does not wake.
  Frames and the check for termination signals pause until it ends (ADR-0020; measured in M2.4).
  Keeping frames going would mean asking for redraws from inside each frame and waiting there for the schedule.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **wgpu-hal logs an error when an adapter cannot present to the window**, even though the engine then uses another one.
  Seen with RADV in a headless Weston, where only lavapipe can present.
- **No title text in client-side decorations.**
  On compositors that do not draw decorations (GNOME), the title bar has no text: winit's text renderer depends on an unmaintained crate (ADR-0011).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **Input not reported yet** (issue [#3](https://github.com/Slime-Corp/SlimeEngine/issues/3)): touch, touchpad gestures, gamepads, dropped files.
  The window cannot go fullscreen.
  On Windows, winit 0.30 reports as raw motion the positions that a virtual machine's tablet or a remote desktop gives ([ADR-0157](adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md)).
  M6c.7 brings files dropped on Windows and X11.
  uwui's desktop host has full screen, which the engine takes at its port onto it, or sooner by the first test game that asks it; gamepads come at [M7.7](plan/m7.7.md).
  Files dropped on Wayland wait for winit 0.31 ([ADR-0155](adr/0155-the-editors-design.md)).
- **A compositor that stops answering blocks the engine.**
  Before the first frame, winit waits for the window's first configuration without a timeout: only a second termination signal ends the process.
  After the `stop` methods, releasing the window or the surface can block too (seen with a Weston stopped by SIGSTOP).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **WARP's shader compiler crashes the process, now and then, when several threads compile shaders at once**, even on separate devices.
  It is an access violation (`STATUS_ACCESS_VIOLATION`) that other projects trace to `d3d10warp.dll`; no test can catch it, and the engine's code is not involved.
  Seen once in the Windows CI job, on 2026-10-13, in `slime-gfx`'s texture tests, after about ten green runs.
  Other projects that test on WARP report it, and that running the tests one at a time avoids it.
  The Windows jobs do so, and `CONTRIBUTING.md` asks it of contributors on WARP.
- **Client-side decorations run `dbus-send` twice when the window is created** (winit's sctk-adwaita, on compositors that do not draw decorations).
  Each waits up to 100 ms when the settings portal does not answer.
  The error they log when no session bus or portal answers is hidden by the default log filter (ADR-0282).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **A mesh made to be slow stalls the cooker:** the time of its tangents grows with the square of the triangles around one vertex, as in MikkTSpace's own code.
  80,000 of them take 10 s, and the importer lets millions through; usual meshes have a few dozen at most.
  Followed by whoever cooks files that others give.
- **A cook reads and hashes every source file at every run, and reads every cooked file it reuses**, and cooked files that no source makes any more stay in the output directory (ADR-0071, ADR-0102).
  Nothing records a source's size and time to skip unchanged ones; to measure on *Hunna Wood*'s zone.
  Nothing cleans the output: each change that `slime-cook watch` cooks leaves the files it replaced (ADR-0076).
  The rustdoc of `slime_cook::cook` measures what reading the cooked files costs.
  Followed at [M6c.7](plan/m6c.7.md).
- **A cooked file damaged within its ranges is not found** (ADR-0102).
  The cooker cooks again a file deleted, emptied, cut short or refused by its reader, and a game refuses such a file with an error.
  Texels or numbers changed within their ranges draw wrong, silently.
  Checksums may come with archives (ADR-0096).
  Followed at [Stage 9b](ROADMAP.md#stage-9b--content-production--011).
- **Two watches repeat the same polling** (ADR-0077).
  `slime_assets::ManifestWatch` and `slime_render::ShaderWatch` each read their files every half second and tell a failure once, with the same dozen lines.
  No crate that both reach suits a type for both yet.
  Followed at [M6c.7](plan/m6c.7.md).
- **What `slime-gfx`'s checks of a pipeline, a pass and a draw cost** was not measured, nor the time of the renderer by the engine's own Vulkan beside wgpu's: the owner's PC overheats.
  The second is told by the benchmarks, [run once by each](../CONTRIBUTING.md#gpu).
  Followed at [N10](plan/n.md#the-steps), or as soon as the PC allows.
- **What lavapipe does not show of the engine's own Vulkan:** it keeps an image's texels whatever layout a barrier names, and reads zeros beyond a buffer without being asked to; and no test sees the barrier before the processor reads a copy missing.
  The sun's shadows alone were drawn so on a graphics card: textures, samplers, blending, several samples and windows never were, and no device was lost there.
  Nor does it show a window's semaphore used again too soon: it finishes each image before it shows it, so that it is never behind.
  Followed at [N10](plan/n.md#the-steps), which judges on cards.
- **Memory may leak at each loss of the device, on the engine's own Vulkan.** On 2026-12-31, `a_thousand_losses_leave_nothing` failed once in CI, on a change that touches nothing of the drawing:
  the last 800 losses added 4.3 MiB, for a limit of 4. Two other runs of that day, one of them of `main`, added 2.4 MiB. On 2027-01-01, on the PC where the engine is written, it failed twice out of two, once by 14.5 MiB, where CI passes on the same code. It climbs from one count to the next, about 3 to 5 KiB for each loss, where memory that settles would
  stop. Whether the engine, uwui's renderer or lavapipe keeps it is not known: ten thousand losses, then a profile of the heap, would say. The limit stays.
- **The shaders compiled ahead for Direct3D 12 were never drawn with** ([their rules](rules/engine/shaders.md)): DXC alone judged the DXIL.
  Followed at [N11](plan/n.md#the-steps).
- **On wgpu, nothing checks that the card filters depth,** as shadows ask: a sampler that blends 32-bit depths, compared or not, which Vulkan leaves optional. The engine's own Vulkan asks for it as the device opens.
  Followed at [N10](plan/n.md#the-steps), when wgpu leaves Linux.
- **On X11, losing the connection to the X server ends the process** with exit status 1, inside the X11 library (Xlib).
  `EventHandler::exiting`, the `stop` methods and the return of `run` do not happen, although ADR-0010 promises them once the `start` methods have run.
  winit installs no IO error handler; installing one (`XSetIOErrorExitHandler`, libX11 1.7 or later) would need a new direct dependency such as `x11-dl`.
  On Wayland, a compositor that dies ends the loop cleanly.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **Without libxkbcommon, the windowing library panics** rather than returning `PlatformError::Connect`.
  On X11 it panics at once, also without libxkbcommon-x11 or the X server's XKB extension.
  On Wayland it panics when the compositor first reports a keyboard, which can be in the middle of a run.
  Turning it into an error would mean probing the libraries before winit does.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **A termination signal received after `run` has returned no longer ends the process by itself** (ADR-0012).
  `ctrlc` cannot remove the handler that `run` installs.
  A first signal then only stops later runs, and logs that the run stops after the current frame; a second ends the process, with exit code 130.
  A program that keeps working after `run`, under a service manager for example, waits out its stop timeout.
  Ending the process at once when no run is active would amend ADR-0012.
  Followed at [M7.6](plan/m7.6.md), part 1.
- **A window frame dropped without being presented keeps one of the window's images on Vulkan.**
  wgpu 30 discards such a frame with wgpu-hal's `discard_texture`, which does nothing on Vulkan.
  The image stays acquired until the surface is configured again; once none is left, `Surface::acquire` waits one second and returns `None`.
  `SurfaceFrame` documents this as a misuse; nothing reports it.
  The engine presents every frame it acquires, but for a panic in `Presentation::render`.
  The surface releases that frame when it is dropped, as it releases an image that a lost device refused to present ([ADR-0103](adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md)).
  A `Drop` that presents was rejected: it would show a black or half-drawn frame instead of skipping it, and present during unwinding.
- **An oversize window's surface is configured again at every frame on X11.**
  A window wider or taller than the device's largest image (the adapter's since M6a.4: 16 384 pixels on lavapipe and the RX 6900 XT) gets images of that size.
  On X11, Mesa's Vulkan drivers mark such a swapchain, and each of its images, suboptimal.
  `Surface::acquire` configures the surface again for each suboptimal image, at the same clamped size: every frame waits for the GPU and rebuilds the window's images.
  The frames are correct and only `debug` logs show it; Wayland and Direct3D 12 are not affected.
  Not setting `stale` in the `Suboptimal` arm of `Surface::next_image` while `oversize` is set is not enough: measured, the `Outdated` branch then configures the surface again.
  Such windows are rare since the device asks for the adapter's largest image; not measured again.
  To measure, before and after a fix: start Xvfb with a screen wider than 16 384 pixels.
  With `WAYLAND_DISPLAY` unset, `DISPLAY` set to it and lavapipe, run the child of the `oversize` scenario of `crates/slime-app/tests/windowed_lifecycle.rs`, its window widened past the largest image, with `SLIME_LOG=wgpu_core=debug`.
  Count wgpu-core's `configuring surface with` records (about one per frame without a fix, one with it) and note the frame times.
- **Termination signals are ignored for the rest of the process when `ctrlc` cannot start its thread.**
  `ctrlc` installs its handlers, then starts the thread that waits for what they catch.
  When that thread cannot start (a limit on threads reached when `run` installs the handler), the handlers stay and SIGINT, SIGTERM and SIGHUP (Ctrl+C and Ctrl+Break on Windows) are ignored.
  Only SIGKILL, or closing the console on Windows, ends the process.
  The engine logs a warning that says so, with the system's error.
  Restoring the default dispositions would need a direct dependency on libc or nix.
  Followed at [M7.6](plan/m7.6.md), part 1.
- **On Windows with Vulkan (`WGPU_BACKEND=vulkan`), an acquire that waits more than one second loses the device.**
  wgpu-hal 30.0.2, on Windows only, waits on a fence after `vkAcquireNextImageKHR` hands out an image, and maps that wait's timeout to `DeviceError::Unexpected`, which wgpu-core treats as a lost device.
  A GPU frame over about one second, or a compositor holding the window's images that long (a covered window, a locked session), then stops the run with `GfxError::DeviceLost`, with a reason that blames the driver.
  On Linux the frame is skipped instead.
  Not reproduced: in the owner's Windows 11 virtual machine with an AMD driver, the `scene` example kept running with its window covered for six seconds and with the session locked (2026-10-13).
  To report to wgpu: that wait's timeout should give `SurfaceError::Timeout`, as its other waits do.
- **Seen from below, the sample scene's walls and crates flicker where they touch the floor.**
  Their bottom faces lie in the floor's plane, and the floor is double-sided: from below both are drawn at the same depth (z-fighting).
  The `scene` example keeps its camera above the floor; another viewer of the asset sees it.
  Lifting them by a few millimetres in `examples/assets/make_scene.py` fixes it, at the cost of rendering the glTF references again.
- **A mouse button can stay down on Wayland when the compositor takes the pointer away during a press without taking the keyboard focus.**
  winit 0.30 then reports only `CursorLeft`, and `Translator` (`crates/slime-platform/src/event.rs`) releases held buttons only when the focus is lost.
  Releasing them on `CursorLeft` would be right on Wayland only: on X11 and Windows the cursor leaves the window during an ordinary drag.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **On Windows, the first of two held Shift keys let go of is released late.**
  Windows sends a single key-up for both Shift keys, so the engine releases the first one only when the second goes up.
  Windows 11 marks the second Shift's press as a repeat, so neither its press nor its release is reported (seen in the owner's virtual machine on 2026-10-13).
  Polling `GetKeyState`, as GLFW and SDL do, would remove the delay and report both keys, but needs `windows-sys` as a direct dependency.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **No test covers the empty submission of frames without a window image.**
  When `Surface::acquire` gives no image, it submits an empty batch, so that wgpu releases the writes a game makes outside `Presentation::render`.
  Without it, 2000 frames of a surface resized to zero, each writing 64 KiB to a uniform buffer, grew the process by about 120 MiB (lavapipe in a headless Weston, 2026-10-13), measured by a program kept out of the repository.
  The `draws-nothing` scenario of `crates/slime-app/tests/windowed_lifecycle.rs` checks frames whose image nothing draws, not frames without an image.
- **Every fragment evaluates every light of the scene** (ADR-0037).
  The scene pass has no light culling: its cost grows with the number of lights, and a light's range saves no work.
  About 20 µs per light for 1920 × 1080 fragments on an RX 6900 XT (2026-10-13), 338 µs for 16, the most a scene holds, and 10 to 20 times more on an integrated GPU.
  More lights would need clustered or tiled culling and a storage buffer, a measured decision of Stage 9a (ADR-0052).
- **Point lights cast no shadows, and light what objects hide** (ADR-0037).
  Only the first directional light that casts shadows (ADR-0038) and spot lights (ADR-0058) cast them.
  The sample's ring light, a point light, reaches 4 m, and gives little beyond a metre.
  The shadows of point lights come with Stage 9a (ADR-0052).
- **Every instance of a scene costs CPU time at each frame** (`Renderer`, [ADR-0117](adr/0117-frustum-culling-and-instancing.md)).
  Frustum culling and instancing make a frame's draws and GPU work follow what each pass sees, but the renderer keeps nothing from one frame to the next.
  At each frame, on one thread, it places and tests every instance's box against the camera's view and every cascade and spot light, ranks every instance's material and mesh, sorts those drawn, and packs and sends their values.
  That is about 0.2 µs per instance of 100 000 cubes on the owner's machine (`render.instances.100k`, [`measurements.md`](measurements.md)).
  A frame that keeps what did not change comes at [M7.6](plan/m7.6.md), part 8; culling and draws decided by the GPU, with Stage 9a (ADR-0097).
- **The tests that run out of GPU memory under a budget depend on the machine's memory in use** (`slime_gfx::MEMORY_BUDGET_ENV_VAR`).
  On lavapipe, the budget is a share of the memory that the whole machine uses.
  Such a test runs out of memory as it means to only within a window a few shares wide, which what else runs moves by a share or two between runs.
  These tests run halfway through the window, which probes find first (`slime-gfx`'s `tests/common/memory_budget.rs`).
  Memory that moves by a third of the window while one runs still fails it.
  On 2026-10-22, `a_view_whose_new_size_does_not_fit_keeps_no_targets` failed twice locally and once in CI, run at the window's lower end; it now runs alone in its binary, `slime-render`'s `tests/oversize.rs`.
  On 2026-12-25, beside other sessions that built, it failed 5 times in 26, on `main` as on a branch, the memory available moving by gigabytes while it ran.
  Each of its probes makes a renderer: about 15 s on lavapipe, a minute or more on WARP.
  On 2026-12-31, the two of `slime-gfx`'s `gpu::tests` failed in some runs on a machine short of memory: at the least budget, wgpu-hal 30.0.2 panics as it drops a device that it could not finish opening. That goes with wgpu, at N10.
  Followed at [M7.6](plan/m7.6.md), part 2.
- **A picking draws all that its view sees, and picking by the CPU ignores masks** ([ADR-0130](adr/0130-picking.md)).
  A picking's pass draws every instance that the view's scene pass draws, not only those of its area, in the frame that it is drawn.
  A view draws one picking per frame.
  Picking by the CPU passes through nothing that a mask cuts out.
  It reads each mesh whole at its first cast in a world that names it, to know its box; a read of the bounds alone would spare it.
  It reads the cooked data that its `Picker` was made with, not again when that changes.
  Lines are not picked.
  Scripted input has no mouse: an agent picks through the MCP server's `pick` tool.
  Not followed yet.
- **What a client draws into a view is lines and instances, in the scene and over the image** ([ADR-0129](adr/0129-drawing-for-the-editor.md), [ADR-0161](adr/0161-the-open-step-and-the-handles.md)), and **an outline around instances** ([ADR-0159](adr/0159-picking-and-the-selection.md)), for which a frame resolves the scene's depth.
  Over the image, only the unlit kind's instances are drawn; the others are left out without a warning.
  They are drawn with a depth target as large as the view's output, whichever rectangle the view draws into.
  The outline's cost is not measured at 3840 × 2160 with many entities selected: at its widest, each pixel of the view reads its mask 289 times.
  A line that lies on a surface may be hidden by it in places.
  Blended surfaces are drawn in no particular order until Stage 9a sorts them.
  The `world` example selects with Tab from the keyboard alone: scripted keys reach a game's input, which its simulation reads, not its presentation's events.
  `Renderer::set_shaders`'s time was measured before the unlit kind's pipelines and the lines'.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **A page of meshes keeps the ranges of dropped meshes until new ones fill them or it empties** ([ADR-0117](adr/0117-frustum-culling-and-instancing.md)).
  Nothing moves a mesh to pack its page, and dropping a mesh frees no GPU memory until its page empties.
  A game that drops half its meshes keeps their pages' memory while one mesh stays in each.
  The asset cache counts its pages, and a held mesh keeps the releasable meshes of its page ([ADR-0128](adr/0128-asset-requests.md)).
  Capture tools name a page's buffers, not its meshes.
  Followed at [M7.6](plan/m7.6.md), part 2.
- **The asset cache's requests leave work and memory behind** ([ADR-0128](adr/0128-asset-requests.md)).
  Two batches loading at once that both read a texture the cache does not hold yet upload it each; the cache keeps the first.
  The copies that a stopped load handed to the uploader still go to the GPU, at its rank.
  A texture is dropped whole, finest and coarsest levels together, until textures stream by their levels at Stage 10a ([ADR-0113](adr/0113-asset-requests-residency-and-priorities.md)).
  *Hunna Wood* has a frame builder for each time of day, each with its sky's environment; the one that does not draw keeps the handles of its last frame until it draws again.
  The tests drop meshes from one page only, which the squares they load share: no test drops the least recently held of several.
  Followed at [M7.6](plan/m7.6.md), part 2.
- **Cascades are fitted to spheres around slices of the view** (ADR-0064).
  Each covers its slice whichever way the camera looks, which keeps its texels steady, but a wide view makes the spheres large.
  By ADR-0064's study, against the single 30 m shadow map of the first game, *Nightwatch* (deleted at M4a.7), the texels near the player would be about half as wide, not a quarter.
  Fitting the cascades to what the camera sees at each frame, or virtual shadow maps, is left to Stage 9a.
- **Shadows shift, and thin objects close to a surface lose theirs (peter-panning)** (ADR-0050).
  The normal offset that keeps surfaces from shadowing themselves looks a point up 4.5 texels × the sine of the light's incidence off its triangle (ADR-0063, ADR-0065).
  At the default distance, under a light 45° from the normal, that is 1.2 cm in the first cascade and 18 cm in the last, and 26 cm there at grazing.
  A shadow shifts by up to that much, and a sheet lying closer than that above a floor casts nothing on it.
- **Every draw of the scene pass runs a shader that can discard fragments** (ADR-0035).
  The `MASK` alpha mode discards in the one fragment shader that every material uses, opaque materials with a cutoff of 0.
  Some GPUs then test depth after the shader rather than before, for opaque draws too, which costs overdraw.
  On lavapipe, opaque materials drawn without `discard` did not make the scene pass faster ([ADR-0106](adr/0106-the-measured-quick-wins.md)); on a GPU, not measured.
  To measure: compare the scene pass's GPU time on a scene with much overdraw against a build whose opaque materials use a fragment entry point without `discard` (six pipelines instead of three).
- **Edges that a masked material cuts inside a triangle stay aliased** (ADR-0059).
  Multisampling smooths the edges of triangles, but the scene shader runs once per pixel, and the `MASK` alpha mode keeps or discards all of a pixel's samples at once.
  Alpha to coverage would smooth those edges, but behaves differently from one driver to the next, which image tests would see.
  The leaf cards of *Hunna Wood*'s trees and its ferns are masked.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **The sky's light is neither shadowed nor occluded** (ADR-0039).
  A surface under an object, or inside a box, receives the whole sky, but for its material's occlusion texture.
  No ambient occlusion, no reflection probes: mirrors reflect the sky, never the objects around them.
  An interior is lit by the whole sky through its walls: Khronos's Sponza (M3b.9) lights its arcades as its open courtyard, in the same blue.
  Meanwhile, draw an interior without an environment, or with a sky of lower radiances, and light it with point and spot lights.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **Glass is drawn opaque.**
  The importer leaves out glTF's `KHR_materials_transmission` and `KHR_materials_volume`, with a warning.
  The renderer neither lets light through a surface nor blends one (Khronos's FlightHelmet and ABeautifulGame, M3b.9).
  Transparency is left to Stage 9a (ADR-0052).
- **Three AMD GPUs and two CPU drivers have run the engine.**
  The image tests' tolerances (ADR-0030), the measurements up to 2026-12-14 and the samples' looks come from an RX 6900 XT (RADV on Linux, AMD's driver on Windows), lavapipe and WARP; the owner's machine is an RX 9070 XT since 2026-12-18, beside a Ryzen 7 7800X3D's own.
  NVIDIA's and Intel's GPUs are untried, and stay so for now, the owner having no other machine (ADR-0097).
  The Steam Deck is measured at [N10](plan/n.md#the-steps); the owner rents no GPU for that work (2026-12-31), so contributors would end the rest.
  The ratios that scale the hardware tiers' budgets to the RX 6900 XT are estimates from public benchmarks until the tiers' machines are measured ([ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md)).
  The owner's GPU also draws the owner's desktop, whose work moves its figures ([`benches/README.md`](../benches/README.md#reading-the-figures)).
- **The scenes' passes take an RX 9070 XT 1.4 to 2.7 times what they took the RX 6900 XT, multisampling most of it** ([its measure](measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d), [ADR-0060](adr/0060-resolving-the-samples-weighed-by-their-brightness.md)).
  At 3840 × 2160, resolving four samples of 8 bytes a pixel takes 0.46 ms, bound by the GPU's memory; the passes of 10 000 cubes sum to 1.73 ms, and to 0.61 ms without multisampling. Every GPU of RDNA 3 and RDNA 4 is probably concerned, the RX 7800 XT of the high tier among them: only the RX 9070 XT was measured, and NVIDIA's and Intel's are not known.
  A colour of 4 bytes a pixel would halve what is read; temporal anti-aliasing, at Stage 9a, would replace the samples. Neither was tried.
- **The calibration of the measuring machine is partial** ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md), [ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md)).
  A change of `slime-world` built for the game's editor came out slower than on the Ryzen 7 5800X in a disturbed run, and counts as 1 until it is taken again. `world.deep`, `render.frame`, `loading.batch`, Play's times, starts and inputs have no ratio of their own.
  It was not made again on Linux 7.4, a new kernel, as [its rule](rules/engine/quality-bar.md#the-machines) asks: today's code says that the GPU's speed did not move, and nothing of the processor's ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)). Why bloom, tone mapping and the interface gain nothing on the RX 9070 XT is not known.
- **The environment is computed on the CPU, in every process that draws a sky** (ADR-0039).
  It takes 23 ms in a release build on the owner's 16 threads, 162 ms on one core, and the BRDF table once (15 ms).
  It takes about eight times longer in a debug build, which every test that draws a sky with a gradient or a sun pays.
  Most of that goes to `slime-render`'s `tests/environment.rs` and the examples' `tests/gltf.rs`, whose every load of a file computes the sample's sky.
  They took 9 s and 13 s, timed by hand at P5, of the workspace's 79 s of tests on lavapipe, on a machine of 4 logical CPUs ([measurements](measurements.md) holds the total).
  A sky that changes needs a new environment: no time of day.
  To measure: `cargo test --release -p slime-render --lib -- --ignored --nocapture`, against the budget of M3b.6.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010), which computes the sky on the GPU.
  If the tests' time matters first, building `slime-render` optimized in debug builds would shorten it, at the cost of stepping through it in a debugger.
- **The sky's sun is described twice in the renderer's own API** (ADR-0039).
  A game that draws with it gives the same `DirectionalLight` to `Sky::sun`, for the disc and the glow, and to `Scene::lights`, for its light and its shadows.
  Two different lights show a disc where no light comes from.
  The `scene` example takes both from the file's first directional light.
  A world gives it once ([ADR-0084](adr/0084-what-the-world-draws.md)), as *Hunna Wood*'s does.
- **A node renamed in Blender loses what saves held of it** (ADR-0079, ADR-0087).
  A scene's entity is known by its node's name: loading a save made before the rename sets aside what it held of the node, and reports it.
  *Hunna Wood*'s zone script names every node and fails when Blender numbers one, so only a change of the script renames a node.
  Saves made before such a change set aside what they held of the node, or are saves of another layout.
  Identities that a scene file keeps for a former name wait for a game that has players (ADR-0089).
  Followed at [M6c.7](plan/m6c.7.md).
- **Some meshes of *Hunna Wood*'s zone are named with Blender's numbers** (`wooden_lantern_01.001` in the lantern, `capital.004` in the land).
  The script checks the names of its objects, not of their meshes.
  The cooker derives a mesh's ID from its name: a later change of the script that numbers a mesh otherwise changes the mesh's ID.
  Naming the meshes changes the export, and waits for the next release of the mirror.
- **Blender's exports differ from one run to the next**: the hero's, the four textures that Blender renders, and the sample scene's sphere.
  Blender computes the tangents of a mesh of more than 10 000 faces in parallel, in an order that changes.
  Its renders write their date and duration in the PNG files' text.
  Its UV sphere orders its faces otherwise in each process.
  The hero kept on the mirror is the one the game reads.
  Running the scripts on one thread, with `--factory-startup` and a pinned version of Blender, and removing the PNG files' text, would make them reproducible.
  Followed at [M6c.7](plan/m6c.7.md).
- **A file written during play or editing stops the frame while it is written** ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
  `slime_files::write` syncs the file, then its directory, on the caller's thread: *Hunna Wood*'s save on F5, a command of its own between two steps, and the editor's level, its speeds at the end of each flight and its layout, on the editor's main thread.
  The directory's sync more than doubles a small write ([`measurements.md`](measurements.md#s1a-safe-files), measured under load), against ADR-0297's assumption that it is cheap beside the write; whether it costs a game's main thread or the editor's frame of 4.17 ms is to be measured again at rest, then put to the owner, as ADR-0297 says.
  Followed by that measure; a save is written in the background by [M7.6](plan/m7.6.md), part 4.
- **A save cut short may load in part** (ADR-0087).
  A save is a document of sections: one cut at a section's boundary is still a document, and loads what it holds without an error.
  *Hunna Wood* writes its saves whole or not at all (ADR-0088), as every game that writes saves must.
  A layout of saves that ends with a marker would refuse it; left out of S1 by the owner ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)), for the next layout of saves,
  that of [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md), which [M7.6](plan/m7.6.md) builds, part 4.
- **A load that warned drops what it did not know, if the game then saves** ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
  `World::load` leaves out a component or a field it does not know with a warning (`crates/slime-world/src/document.rs`); scene files refuse them.
  *Hunna Wood* refuses to resume such a save and sets it aside; a game that saves after a load that warned loses that data without a word.
  Refusing by default was left out of S1 by the owner. [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) keeps what is unknown and writes it back: followed at [M7.6](plan/m7.6.md), part 4.
- **A save is text, of limited size** (ADR-0087, ADR-0102).
  Saving refuses a save larger, or of more values, than what `slime-serialize` reads: about 22 000 entities that have a name and a transform.
  A value is counted for each `=`, `,`, `[`, `{` and `.` of the text, a float's point included.
  Loading costs more than saving, much of it parsing the text; the rustdoc of `World::save` and `World::load` has the figures.
  *Hunna Wood*'s saves are far below the limit.
  A larger world needs saves that are compact and read in parts, which [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) decides: followed at [M7.6](plan/m7.6.md), part 4.
- **An entity that a run created, wrote into its level and destroyed since comes back when the run is carried into the file cooked again** ([ADR-0124](adr/0124-driven-components-keys-and-created-entities-in-levels.md)).
  The save no longer names it, and the file holds it.
  A save that names the written identities of what the run destroyed would settle it.
  "Keep this value", a value of the running game that the editor keeps, settles it with the inspector, M6c.5f ([ADR-0155](adr/0155-the-editors-design.md)).
- **A game's preparation of a scene that a save spawns may change only the scene's entities** ([ADR-0125](adr/0125-saves-per-scene.md)).
  What it creates, under a key or as a placement, is the run's: a save holds it, and loading the save creates it before it prepares the scene.
  So a preparation that creates an entity under a key fails, and one that places a prefab places it twice.
  *Hunna Wood* and the examples prepare without creating.
  Followed at [M7.6](plan/m7.6.md), part 4.
- **What a run created under a scene's entities outlives the scene when it is unloaded** ([ADR-0125](adr/0125-saves-per-scene.md)).
  It is moved to the world's root, rather than kept with what the world keeps of the scene, as an item dropped in a level would be.
  Followed at [M7.6](plan/m7.6.md), part 4.
- **What cannot be applied of what the world kept of a scene unloaded is logged, not reported** (`World::settle`).
  For example when the scene changed since it was unloaded: it is logged at the `warn` level, where a save's load reports it to the game (`Loaded::set_aside`).
  Followed at [M7.6](plan/m7.6.md), part 4.
- **Files stay beside *Hunna Wood*'s save**: `save.toml.lock`, which locks the save while a copy of the game runs, and `save.toml.<process id>.part`, when the game is killed while it writes.
  Neither is read again, nor removed.
- ***Hunna Wood*'s lock holds a save by its path** (ADR-0101).
  Two copies that reach one save by two paths, one through a symbolic link, take two lock files and do not exclude each other.
  On a file system without locks, the game neither resumes nor saves, and says so.
  A copy of 0.4, which takes no lock, still writes a save that a later copy holds.
- **A save that removes a component of a type that the program does not know sets it aside** (ADR-0101).
  `removed.components` names it; loading reports that the entity holds no such component, where a value of an unknown type is a warning.
  Writing the save back loses the removal, which a later version that knows the type would have applied.
  *Hunna Wood* sets aside the saves of later versions by the version that they say, which covers it for the game.
  Followed at [M7.6](plan/m7.6.md), part 4.
- **Spawning a large scene makes each component from its value** (ADR-0091 holds the figures).
  On the game's zone, at M5b.6, reading and resolving its scenes took 1.24 to 1.75 ms in a release build, twice what 0.3's one scene took.
  A scene resolves and spawns far slower than as many entities spawned with `World::spawn` (ADR-0083): each component is made from its value, and each entity's identity is a list of texts, held twice.
  ADR-0089 orders the remedies, inside the world: typed components copied rather than made from values, identities that share their parts, scenes prepared on another thread.
  Followed at [M7.6](plan/m7.6.md), part 5.
- **A world written back writes what it holds of what spawning set aside** (ADR-0092).
  A reference, or a parent, that a scene file wrote into a placement whose prefab no longer had its entity is written as the world holds it, no entity or the root: what it named is lost, as a save loses it.
  M6c.6a3 keeps the text ([its plan](plan/m6c.6a3.md)).
- **The place of an entity inside its prefab cannot be changed by the file that places it** (ADR-0092, [ADR-0362](adr/0362-levels-of-several-files.md)).
  An entity of a placement moved, or put in another order, while a world runs is written at its prefab's place, and reported.
  What the level put under it may so come in another order once read again, or under the root if its place is removed, without a report of its own.
  Followed at [M6c.6a3](plan/m6c.6a3.md).
- **A node renamed in a glTF file has nowhere to say its former identity** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  Overrides, links and saves that name it lose it, unless each placement says it under `former`.
  Its metadata file could hold it; followed at M6c.7, which cooks from the editor.
- **An error in a scene file of layout 1 names no line** ([ADR-0362](adr/0362-levels-of-several-files.md)): it is read as the layout now, whose places are not the text's.
  `slime-cook upgrade` converts the file.
- **The conversion of a scene file of layout 1 writes a type's version in each record that holds it, and loses some comments** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  A file of thousands of entities whose types have versions grows, and one that comes to hold more values than a reader reads is refused, left as it was.
  Comments inside an array of tables, or inside a value written on several lines or after its end, are lost, and those of the list of removed entities go before the first entity; the copy beside keeps them all.
- **A journal of the editor's kept on a level of scene layout 1, written since it started, is refused once the level is converted** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  The writer now gives other bytes than the one of then. The journal and the copy of the old file stay, which the editor before opens.
- **The editor's palette offers the parts of other levels as prefabs** ([ADR-0362](adr/0362-levels-of-several-files.md)), which the cook then refuses.
  The cooked data does not say which scene files are parts. M6c.6a2b.
- **A level of several files opens whole or not at all, and a part is refused alone** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  Two people change one level by its files; neither can keep the other's from changing under their hand. M6c.6a2b opens some files, the others locked.
- **A step not saved in a file that a merge changed stops the save** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor writes no file over another's changes, and merges none: the steps stay in its journal, and the file is put back by hand first, then merged after the save. M6c.M merges the two.
  A merge that moves such a file, or takes it out of the level, stops the save the same way: the level's own file is put back too.
- **A merge that adds a file placing a prefab not cooked yet stops every save** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor reads the level with that file before it saves the others, and reads prefabs from the cooked data alone. Cook, then start the editor again: the steps come back from its journal. M6c.7 cooks from the editor.
- **A save given up may leave an entity in two files, or in none** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor says it, and where the record is kept, but not which entities: they are found by comparing the texts of the record by hand. M6c.M, which merges, can name them.
- **A power cut just after a save may bring back the old text of one file, where the system refuses to sync its directory** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The file counts as written, with a line in the log, and the record goes: a level of several files may then be of two saves. File systems that say they cannot sync a directory do the same without a word.
- **A part whose level is neither in the sources, nor beside or above it, opens alone** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  A scene file does not say that it is a part, and `Editor::level_of_part` looks nowhere else: an entity deleted there that another file names leaves a level that opens no more.
  Followed at [M6c.6a2b](plan/m6c.6a2b.md).
- **A file of a cut save that the system never lets be written stops the opening** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor names it: read-only, or held by a program. It opens the level once the file can be written, and `--discard` changes nothing to it.
- **No operation takes a file out of a level but the undo of the step that added it** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  One emptied stays, an empty scene file. By hand: its table `[parts.<ID>]` and its asset taken out of the level's file, once the editor is closed.
  Followed at [M6c.6a2b](plan/m6c.6a2b.md).
- **Moving entities to another file costs their number times that of the root's children** ([measured at M6c.6a2a](measurements.md#m6c6a2a-a-level-of-several-files-saved-ryzen-7-7800x3d)).
  Each command puts one entity at its rank among the children, which stay in the order of the files. A command that moves several would do it in one pass; none is asked for yet.
- **Two costs grow as the square of what one file holds** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  Loading a save of 8 000 adopted placements takes 16 s in a release build; writing back 20 000 overrides that a file gives one placement, 0.6 s.
  Both are older than scene layout 2, and far past what a level or a run holds today.
  Followed at [M7.6](plan/m7.6.md), part 4.
- **A level loaded again with `--watch` changes in parts.**
  Its entities change at once; the meshes, materials and textures that the cache holds, when its reload ends; new meshes, once their batch is loaded.
  The rules take the scenes, and the presentation the rest, each by its own watch: changing them together asks the rules to wait for the renderer, which a run without a window does not have.
  It shows for a few frames, while a developer edits.
  Not followed yet.
- **The open world's one line of text wears the tools' look** (`games/open-world/src/line.rs`): its build for shipping holds `slime-look` and its fonts, which a game's should not.
  Followed at [M7.13](plan/m7.13.md), which draws the game's own interface.
- ***Hunna Wood* keeps its own copy of two things now written once:** the dev overlay's panels (`slime_devui::WithPanels`), and the test that edits every leaf of every component (`slime_world::testing`).
  It leaves the repository at [M7.4](plan/m7.4.md), part c, with both.
- **Rough metals reflect the sky with multiple scattering compensated, the lights without** (ADR-0039, as the Khronos glTF Sample Viewer).
  A white metal of roughness 1 reflects all of a uniform sky.
  Its lights keep glTF's single-scattering BRDF, under which it would reflect 31 % of that sky.
  Rough metals are darker in the sun than in the shade, relatively.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **The image tests use up to 75 of the 131 pixels that RADV may have off by more than 8** (ADR-0030, ADR-0054).
  The glTF scene's front view uses 75, on the wall's mortar joints seen at a grazing angle.
  `shapes` uses 28, on edges and the metal spheres' reflections of the sky.
  A change that adds fine or reflective detail may exceed it; measure it again then.
- **Sixteen passes per submission is a number measured on one machine** ([ADR-0158](adr/0158-the-viewport.md)).
  On the owner's RX 6900 XT (RADV), the memory that the CPU can map is a 256 MiB window, which the desktop's programs filled whole.
  There, a whole bloomed frame in one submission cost the CPU least, without the occasional stall in the kernel that ADR-0041 measured at M3b.8 and kept four passes against ([`docs/measurements.md`](measurements.md)).
  The owner chose sixteen on 2026-10-28.
  Other GPUs are not measured; Direct3D 12 waits for a [check by hand](checks-by-hand.md) on a Windows PC with a graphics card.
  A stall that came back would show as spikes in `render.instances.10k`'s 90th percentile.
- **An orthographic camera's shadows reach the sun's shadow distance from its eye** ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).
  A map drawn from higher above the ground than that distance shows none.
  Its four cascades are nearly as large, the image's width and height setting them more than their depths (`slime_render::Projection`).
  Fitting an orthographic camera's cascades to what it sees is to decide when a game draws such maps with shadows.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **The views of a frame draw the same lights** ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).
  Beyond the 16 that the renderer draws, `slime-world-render` keeps those nearest one point that the game gives.
  Views far apart, as two players' halves of a split screen in two places, share the lamps of one of them.
  Stage 9a's method for many lights decides how a view gets its own.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **A view whose frame changes shape at every call reports no tone-mapping or bloom time** (ADR-0041, ADR-0126, ADR-0127).
  Each change of shape (the size of its targets, its anti-aliasing, a pass starting or stopping, by the scene or by its settings) builds the view's frame again with new timers.
  The last submission's times come back during the next call, by then read from newer timers.
  A window's edge dragged no longer does it: its size is held until it is let go.
  Nor does a view drawn into rectangles of two sizes in turn, which draws one of them stretched: use one view per size.
  Followed at [M7.6](plan/m7.6.md), part 8.
- **A render scale reads the scene's light bilinearly** ([ADR-0127](adr/0127-the-settings-of-a-view.md)).
  Below 1 the image is blurred; between 1 and 2 each pixel averages the four texels nearest its centre, missing others.
  Stage 9a's temporal upscaling is the sharper way; a pass of a sharper filter was rejected.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **No wireframe of a whole scene** ([ADR-0127](adr/0127-the-settings-of-a-view.md), [ADR-0159](adr/0159-picking-and-the-selection.md)): a view shows its normals, its shadows, its base color or its light alone.
  The editor draws the wireframe of what is selected as lines over the image, a line per edge of its meshes, which a large mesh makes many.
  A wireframe of the whole scene waits until `PolygonMode::Line` is measured against lines along a mesh's edges ([ADR-0155](adr/0155-the-editors-design.md)).
- **Tiny, very bright sources blink in the bloom** (ADR-0040).
  Without a firefly filter, a highlight smaller than a pixel blooms as its coverage of the pixel changes from frame to frame.
  Karis's average, a firefly filter, dims the sun's halo and makes it flicker, measured.
  Temporal anti-aliasing, or a cap on the light a pixel brings to the chain, belong to Stage 9a (ADR-0052).
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **A pixel whose light is not a number spreads through the bloom** (ADR-0040).
  The renderer refuses values that are not finite in meshes and materials, and the skies' radiances.
  It leaves out a light that it cannot draw, as the frame builder does a sun, and bounds the light that each light and the sun's disc give a point (ADR-0102).
  Not all that reaches the shaders is checked: a normal of zero length, which `MeshData` asks callers not to give, can make its pixels NaN in the high-dynamic-range target.
  So can, at an exposure of 0, an emission so strong that, added to the scene's light, it is not finite.
  The bloom averages them into its levels, and from there into every pixel within reach of their halo: a blot where one surface was wrong.
  Dropping such light before the bloom would keep it to its pixels.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **The bloom has one shape** (ADR-0040): every level the same weight, down to a side of 8 texels.
  No radius, threshold or tint for a game to set.
  A window resized across a power of two adds or removes a level: the glow's reach changes a little while the edge is dragged.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **Light near the right and bottom edges blooms a little more or less** (ADR-0040).
  Where an output's side is not a multiple of 2^levels, the coarse levels' last texels straddle the edge.
  A pixel's halo there holds 0.83 to 1.37 of its light at ten sizes measured, up to 1.9 at the far corner (1023 × 1023, 2047 × 1151).
  It holds within 1.011 at 1280 × 720 and about 1.1 at 1920 × 1080.
  Inside the image and at the top and left edges, it holds its light exactly.
  To measure: the CPU model of `tests/bloom.rs` at the size in question.
  A fix would pad the chain beyond those edges.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **A restored entity that had a base takes its values as its base** ([ADR-0134](adr/0134-the-editors-core.md)), as every entity that a scene spawned has.
  What a run changed of it before it was deleted is no longer told apart from what its scene gave it, and a later save does not hold it.
  The editor never saves its world; a game that deletes and restores such an entity through the world's commands loses that difference.
  Followed at [M7.6](plan/m7.6.md), part 5.
- **The editor does not follow the prefabs that change on disk while it edits** ([ADR-0134](adr/0134-the-editors-core.md)).
  Its library holds the cooked scenes as it opened them.
  M6c.6a3 follows them.
- **The editor's viewport shows every light that a level places** ([ADR-0158](adr/0158-the-viewport.md)).
  Which lights shine is a game's rules', which the editor runs none of.
  *Hunna Wood*'s zone shows its night's lanterns lit by day, and its moon, the one light in its sky, as the sky's sun.
  Its meshes come from the cooked data as the core read it when the level opened: a mesh cooked again while the level is open is read only by a level opened later.
  The world's cameras, which the world does not have yet, have no icons.
  Followed at [M7.12](plan/m7.12.md).
- **Picking in the editor's viewport** ([ADR-0159](adr/0159-picking-and-the-selection.md)).
  A click and a marquee draw the whole view again for their picking, which a frame answers a frame or two later.
  Alt and a click cast a ray against meshes alone: it goes through a light's icon, which a click selects.
  What the window marks of the selection is worked out again at each frame that draws the viewport, walking up from each instance drawn.
  The wireframe's lines, one per edge of the meshes selected, are rebuilt at each such frame, which makes flying with a terrain selected dear.
  The wireframe and a ray read the meshes that they first meet from the cooked data on the window's thread, which waits for them.
  Alt and a click are told from an orbit by the mouse moving less than 4 units of its raw motion, which a mouse of a fine resolution may pass.
- **Two viewports build their frames apart** ([ADR-0160](adr/0160-two-viewports-and-blenders-way.md)).
  They share the level's meshes, but each that draws builds the world's frame for itself: twice one's CPU work when both draw at a frame, as when an agent changes the world.
  Blender's way gives Blender's buttons and a few of its keys, not its modal keys, its pie menus or its numeric pad's views.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **The editor's handles** ([ADR-0161](adr/0161-the-open-step-and-the-handles.md)).
  A drag sends a command per entity moved at each move of the pointer, which the core undoes and applies again, and the viewport draws the level again for each.
  No drag of a large selection, nor of a placement of many entities, is measured.
  Snapping is ticked in the Edit menu, not held under a key.
  In the world's axes, snapping moves the pivot onto the world's grid, never by steps from where the drag started.
  Scaling along an axis stretches along the entity's own axis nearest it, which is not the handle's axis when the entity is turned in the world's axes.
  The pivot is the middle of the origins, not of the bounds.
  A drop meets meshes only, not colliders nor the ground's grid, and refuses when nothing lies below.
  A drop moves each entity on its own: two selected one above the other land as if the other did not move.
  While a person drags, an agent's requests that change the level wait, and its reads are answered meanwhile ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)).
  Escape during a drag is tested through the model, not through a key of the window; it waits for a [check by hand](checks-by-hand.md).
- **Creating and arranging in the editor** ([ADR-0162](adr/0162-creating-copying-and-arranging.md)).
  What is duplicated and pasted goes last among its parent's children, in place.
  A copy's root that its original named after its ID is named after its new ID, `lamp 2-r39l`.
  Nudging moves along the world's axes, whichever way the viewer looks.
  Repeating runs the last operation that made a step, not a drag of the handles.
  Grouping refuses an entity that a placement holds but for its root.
  A copy carries every component of what it creates but placements, of which it carries what differs from their prefabs, and the entities that saves leave out too.
  Pasting reads any text in the system's clipboard, and refuses what is not a copy or changes what it does not create.
  A copy keeps an ID's last word of four or six letters, and drops one that holds a digit, as the editor's IDs end.
  So an ID of six letters that the editor made stays, `torch-abcdef`, and grows a suffix at each copy.
  A shortcut that a field of one line does not take reaches the editor while the field holds the focus: Ctrl and the up arrow in a number of the world panel nudge what is selected, and Ctrl+D duplicates it.
- **What an agent proposes** ([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).
  It is kept or refused whole; ticking some of its changes waits for the agent's tile ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)).
  While the person looks at one, a level that changes is copied again on the editor's thread, a tenth of its time at most: a few frames lost at each at 100,000 entities ([`measurements.md`](measurements.md#m6d9a3b3-what-a-proposal-costs)).
  The two sides show one after the other, not across a border dragged over the view as in the editor's [mock-ups](mockups/editor/README.md).
  An entity counts as in view by the point where it stands, not by its meshes, and one behind another counts as in view.
  A button that waits its half second looks as one that takes a press: a click made too early seems lost, where the agents' prompt greys its buttons.
  No reference image holds the bar nor the pink boxes: tests read the elements, the marks and the lines.
  `read_proposal` with `wait` answers at once while the level refuses the proposal, so an agent that asks in a loop never waits.
  No test holds the figures of its limits of time, nor that the window asks its viewports whether they drew: the tests give their own limits, and `slime-mcp`'s `attach` test sees *Keep* come, not wait for the meshes.
  The bar shows in the viewport's panel alone: with that panel closed or behind its tab, only the status bar says that a step is proposed.
  Followed at [M7.17](plan/m7.17.md).
- **Placing prefabs and the history panel** ([ADR-0163](adr/0163-placing-prefabs-and-the-history-panel.md)).
  A prefab placed takes a transform of its own at its root, which replaces the turn and the scale that its prefab gives its root.
  The palette names the prefabs by their source files, without thumbnails, which wait for the asset browser.
  A prefab placed again by Repeat goes where the last one stands, on it.
  The history panel builds a row for each step that the history keeps, again as the steps change: many in a long session, three elements for a step that names its author ([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)).
  With 10,000 steps of an agent, one more makes the next frame take some 210,000 allocations, against 31,000 for the person's (counted on a debug build, 2026-12-24); no time was measured.
  A list that builds only the rows in view, as the hierarchy's, waits for a label of uwui cut to one line: its rows have one height, and a long name wraps.
  Going to a step journals each undo or redo between.
  Followed at [M6c.8](plan/m6c.8.md).
- **The hierarchy** ([ADR-0167](adr/0167-the-hierarchy.md)).
  What is folded is lost when the level closes.
  A change of the world's structure makes the rows of the whole tree again, on the editor's thread.
  The search runs over the whole world at once, on the editor's thread: some 5 ms at 100 000 entities, which `editor.hierarchy.100k` measures with the rows; M6c.Q3 spreads it over frames.
  The arrows move the selection only while a row holds the focus.
  A press of a row reads Ctrl and Shift as the frame finds them held, not as the press found them: the press of a button of uwui's carries no modifiers.
  No double click renames; F2 does.
  An agent's session through the MCP server drops one of its rows and picks one, no more; the window's tests read and use its elements as agents do.
- **Rearranging the hierarchy** ([ADR-0168](adr/0168-rearranging-the-hierarchy.md)).
  A drag shows where it drops, not what it carries.
  It drops on a row only, not below the last.
  It does not scroll the list as it nears its edges; the wheel does meanwhile.
  Alt and the arrows run only while a row holds the focus, as the arrows do.
  Between two steps of a game, after a change of parent or a teleport, a frame's interpolation walks each entity's ancestors again until the next step ends.
  Followed at [M6c.8](plan/m6c.8.md).
- **Layouts kept, floating panels and closed panels** ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).
  With every panel closed or floating, the regions show nothing, and nothing says that *View* > *Panels* opens one.
  *View* > *Panels* does not mark which panels are closed.
  Two editors of one program running at once, or two checkouts whose programs share a name, share a layout file: the last to write wins, and different defaults set aside each other's layout at each start.
  A layout set aside, `.replaced` or `.unreadable`, is never read again: the user brings it back by hand.
  An editor from before 0.7 keeps its layout in TOML, `<program's name>.layout`, and a later one in KDL, `<program's name>.layout.kdl`, migrated once from the first: what one changes afterwards the other never sees ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  The editor reads the file of TOML a last time through copies of the layout's types, reflected, in `slime-editor`; they stay until a release drops the migration, which no milestone plans yet.
  A layout of a later format is left as it is: the editor that cannot read it shows the default and keeps none of its changes for the run; and one that started before a later editor wrote the file writes over it, as two editors of one program running at once do.
  The layout file is written on the frame's thread, in the frame that wakes half a second after the layout's last change; a slow disk shows as that frame late, which no one measured on Windows.
  A program that a tool drives through a server without a state directory of its own writes the user's layout.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **The eye and the lock** ([ADR-0169](adr/0169-the-eye-and-the-lock.md)).
  What is hidden or locked is lost when the editor stops or another level opens.
  A click on what is locked selects nothing, rather than what lies behind it, which Alt and a click reach.
  No shortcut hides or locks what is selected; only the rows' buttons do.
  A row below a locked entity shows its own lock open, nothing marking that an ancestor locks it; a row below a hidden one reads dimmed.
  An entity selected, then hidden, stays selected, its handles drawn where it stands.
  An agent presses the buttons of a row that shows, its ancestors unfolded.
  Each change of the world's structure copies the set of what is hidden four times, for the hierarchy, the level, its frame builder and its picker: a large subtree hidden, a terrain's, makes that a cost of each step.
  A drop onto what is hidden or locked is tested through its casts alone, not end to end; it waits for a [check by hand](checks-by-hand.md).
- **Play** ([ADR-0164](adr/0164-play.md)).
  A game that makes its library of scenes before `slime_app::run` starts its log, as the `world` example does, logs neither the scenes that Play gave nor a file of Play's directory that it left out.
  The console builds a label for each line that it keeps, 500 at most, again as lines come.
  It scrolls to the last line whenever lines come, even while the user reads older ones.
  *Hunna Wood* has no run without a window: an agent's editor without one plays it in a window all the same.
  Play sees the game's end as its connection closes, and checks the game's process each second besides: a game that runs on without its connection is seen to end a second late at most.
  Three paths of Play are checked by reading and review alone, no test reaching them: a control that the game refuses, told the last time received again; a connection closed while its game runs on; a game whose welcome lists no `play/time`, which Play ends.
- **Building the game again** ([ADR-0166](adr/0166-building-the-game-again.md)).
  A change of the game's sources is seen by polling the files that cargo lists, and cargo's manifests and locks above them, until notify comes with M6c.7.
  A source that the last build did not list, a new file, is seen only with a change of one that it did.
  A new build that builds but does not start, or crashes as it starts, ends Play, and the run's save goes with Play's directory.
  Cargo stopped during a build leaves its compilers to finish the crate under way.
  A process that cargo started and that holds its output open after cargo ends delays the build's end until it lets go of it.
  On Windows, the copy that runs left the build free to replace the program, and no console window opened, on a hosted machine on 2026-12-24 ([H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)); no test keeps it.
- **Play's time to control** ([`docs/measurements.md`](measurements.md), M6c.4d).
  A level of 100 000 entities gives control far over ADR-0110's budget in a debug build: the editor writes the level, and the game reads and spawns it, without optimizations.
  Such a level fits one scene file only with entities that hold little (`slime_serialize::MAX_VALUES`), which a level cut in several files does not have to.
  The owner chose, on 2026-10-29, to leave it until M6c.6b measures it again.
- **Compiling** ([ADR-0221](adr/0221-compiling-within-its-budgets.md), [`measurements.md`](measurements.md#c1-after-ryzen-7-5800x)).
  A change of a game's code runs again in a debug build within [ADR-0215](adr/0215-the-engine-measured-against-the-market.md)'s budget by a tenth of it, and only with mold, in the Nix shell on Linux: rustc's own lld, outside it, misses the budget, and Windows is not measured.
  The figure is a sum of the build's time and Play's time to control, not one interval timed end to end.
  `cargo build --workspace`, a game with its editor, and the examples with the tests each resolve a set of features of their own: the first build of one after another compiles the engine again, once.
  Followed by cargo's `resolver.feature-unification`, [rust-lang/cargo#14774](https://github.com/rust-lang/cargo/issues/14774), once it is stable.
  A game's Rust code reloaded hot, its state kept, does not exist yet: Stage 8.
  CI builds the profile for shipping on Linux only; it built and drew the zone on a hosted Windows on 2026-12-24.
  Unreal's, Unity's and Godot's compiling is not measured: Stage 6e.
- **Editing while playing** ([ADR-0165](adr/0165-editing-while-playing.md)).
  An undone deletion does not reach the game, which plays on without what it restored until Play starts it again.
  A step that the game refuses stays applied in the game up to the command refused.
  A step that sets what the game's run changed overrides the run without a word.
  A gesture reaches the game once it ends, not as it drags.
  Followed at [M7.12](plan/m7.12.md).
- **Every multisampled depth target can be read by a shader** ([ADR-0159](adr/0159-picking-and-the-selection.md)), so that the outline's frames resolve the scene's depth.
  Every view of four samples makes its depth so, whether it outlines or not, which some GPUs may compress less; nothing has measured it.
- **A comment within a value written on several lines is lost** when the editor writes the level again, but for the end of the value's first line (`slime_serialize::keep_comments`).
  Followed at [M6c.6a3](plan/m6c.6a3.md).
- **A few pixels of uwui's drawing come out otherwise on an integrated GPU now and then.**
  On a Ryzen 7 7800X3D's under RADV, in about one image in thirty of hundreds of small shapes, in the engine's drawing through wgpu as in uwui's own, and never on an RX 9070 XT nor on lavapipe: the tests that compare such images to the byte, `slime-app`'s `canvas_wgpu` and `drawing_wgpu`, may fail there. The cause was not looked for.
- **`render.canvas` and `ui.draw.menu` measure what the interface adds only where the device gives timestamps** ([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md)).
  Elsewhere, they give nothing but its passes' count, where ADR-0245 takes the difference on the wall time of a loop that the GPU bounds.
  Their frames with and without the interface alternate in blocks of three, the times of a block's second frame kept, rather than frame by frame as ADR-0245 writes: a frame's times come back at the next frame, so that a block reports a frame of its own kind.
- **The video memory that uwui takes on the engine's own Vulkan is outside the engine's budget.**
  uwui's renderer allocates by itself on the device that it is lent: `SLIME_GPU_MEMORY_BUDGET` refuses it nothing, and `Gpu`'s count leaves it out. It is small, 16 MiB of glyphs at most for each painter and what a frame's items take.
  A program that fills the budget to the brim would meet the driver's refusal instead, which the painter answers as any lack of memory. uwui takes no allocator of its host's yet: a need to put to it.
- **The engine draws uwui through wgpu, whose error scopes it reads at once** ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).
  On every backend that the engine builds, Vulkan, Direct3D 12 and Metal, wgpu answers a scope before the call returns; through a browser's WebGPU it answers later, and `slime-app`'s bridge (`crates/slime-app/src/drawing.rs`) panics there: the engine runs in no browser.
  uwui itself, which calls the browser's WebGPU by `uwui_render::webgpu`, has no such fault: it gives the refusal at a later draw.
  Ends with that bridge's half, when the engine leaves wgpu ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
- **No cooked image reaches an interface yet** ([ADR-0139](adr/0139-text-drawn-and-the-display-list.md)).
  uwui's images are textures that the program gives; those cooked, which the asset cache holds, come with their first user, M6c.7's asset browser.
- **The editor's window reads the system's list of fonts as it starts** (`Fonts::with_system_fonts`, [ADR-0133](adr/0133-font-files-under-the-open-font-license.md)).
  It falls back on them for the writing systems that the editor's look does not ship.
  fontconfig's list took some 55 to 75 ms on a Ryzen 7 5800X, measured once in a release build; the first text in a writing system found that way, some 4 ms more.
  Reading the list in the background, or at the first character that no font registered has, would take it off the start.
  Followed as uwui [draws text on phones](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#stage-5-pluto-on-android-phones), whose fonts are found another way, then by the editor's port onto its host.
- **CI's jobs and their limit of 20 minutes** ([ADR-0123](adr/0123-the-linux-checks-in-two-jobs.md), [ADR-0144](adr/0144-the-cooked-zones-key-in-ci.md), [ADR-0155](adr/0155-the-editors-design.md), [ADR-0175](adr/0175-the-quality-bar.md), [ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md)).
  Each job of CI must end within 20 minutes, and every milestone adds to the checks.
  Since ADR-0228, Linux jobs run `scripts/check.sh`'s parts side by side, eight since N9, and the Windows tests run in three jobs beside `windows-release`; each builds the workspace from nothing, which no cache keeps.
  `check (headless)` has the least room: the runners' speed varies by about 40 % from one day to the next, the same code included, which would take it near its limit on the slowest day seen ([ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md)).
  The cooked zone is cached, keyed on the packages that the cooker is built from: a change of the cooker's sources or packages cooks it again, which adds about 3 minutes to `check (game)`, `check (game-vulkan)`, `windows (game)` and `windows-release`.
  `check (game)` also runs the benchmarks' counters, about 2 minutes ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)).
  `compositors (yuna)` passed it twice on 2026-12-24, by less than a minute, on a slow runner or with the zone to cook again ([`measurements.md`](measurements.md#m6d9a3a2d-the-author-kept)).
  The series' jobs, `mutter`'s apart, passed it in three runs of the ten read on 2026-12-25, by up to 3 minutes, on `main` and on two branches; the same steps take 13 minutes on a quicker runner ([`measurements.md`](measurements.md#m6d7d2b-macoss-sizes-and-several-windows)).
  On 2026-12-28 `check (headless)` passed it in four runs of ten, by up to 1.6 minutes, `check (windowed)` once, by 2.7, and `compositors (x11)` in both runs read, by up to 1.8, uwui's own checks still in them ([`measurements.md`](measurements.md#m6d11a-what-the-move-of-uwui-needs-ci-and-the-engines-build)). Without them, the first run of that day had `compositors (sway)` over it by 1.1 minutes and `compositors (mutter)` by 0.2, `check (headless)` within it by 0.6; `main`'s, after the merge, `compositors (sway)` by 1.2 ([`measurements.md`](measurements.md#m6d11b-the-engine-on-uwuis-repository)).
  On 2026-12-31, `check (headless)` passes it on `main` and on N9's pull request, by 1 to 3 minutes, since `slime-physics`' tests take some three and a half there, and `windows (tests)`, by 3 to 5 ([`measurements.md`](measurements.md#n9-cis-jobs-with-uwui-on-the-engines-own-vulkan)).
  Each milestone records its jobs' times in [`measurements.md`](measurements.md); a job that nears its limit again brings back the choice of ADR-0228: split again, or a cache of the compiled dependencies, rejected there.
  Run over the workspace, `--ignored` would also run the measurements that other crates ignore, meant for release builds.
  How the jobs grew and were split: [`history.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/history.md#ci-and-its-limit-of-20-minutes).
- **The quality bar's budgets are checked by hand, or not measured yet** ([ADR-0175](adr/0175-the-quality-bar.md)).
  CI keeps the benchmarks' counters and the ratio of the editor's interface ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)), on Linux only; every time is measured by hand.
  A game hidden is checked at rest in a headless Yuna in CI, minimized ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)), and was on the owner's compositor by hand; minimized on Windows, seen once on a hosted machine ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
  Starts and input to present are measured on the owner's machine only, their times absolute, in a headless Yuna and a headless sway: a person's path through the desktop's compositor and display is not measured ([ADR-0189](adr/0189-first-measures-of-time.md)).
  The editor's start is over its budget on the reference pair, its steps run one after the other: the GPU opened, the system's fonts read, the renderer's pipelines made ([`measurements.md`](measurements.md#m6cq2d-ryzen-7-5800x-and-rx-6900-xt)).
  On the owner's machine it takes 123 ms, under the figure, but no ratio of its own says what that is on the reference pair: the largest one gives 204 ms ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)).
  The editor's input to present at rest is the same case: 2.54 ms there, 4.22 ms by the largest ratio, over its budget by 1 %.
  What the interface adds on the GPU is over uwui's budget at 1280 × 800 alone, by 4 %, on the editor's screen, on the RX 9070 XT, whose passes take longer than the RX 6900 XT's.
  The zone opened in the editor is over its budget too ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).
  Cold starts need root: a person measures them ([ADR-0192](adr/0192-the-budget-of-a-cold-start.md)).
  Memory, video memory and power are measured on the owner's machine alone, by hand, the GPU's power by amdgpu's sensor; no other tier's machine, nor another GPU's driver, is measured ([ADR-0193](adr/0193-first-measures-of-resources.md)).
  The editor's interface is over its budget on the owner's machine once other programs fill the memory that its GPU, without resizable BAR, lets the CPU map: the canvas's draw then meets [ADR-0041](adr/0041-render-graph.md)'s stall, whose fix is out of Stage 6c ([`measurements.md`](measurements.md#m6cq2b-ryzen-7-5800x-and-rx-6900-xt)).
  That was the RX 6900 XT; the RX 9070 XT lets the CPU map all of its memory, so the stall does not show there, and stays to check with resizable BAR off ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).
  A frame of the interface standing still allocates, which `benches/counters.txt` counts without a budget, with its bytes.
  The editor's window does too; `editor.window` counts its allocations alone, not yet its bytes, which no longer follow the length of the repository's path.
  The benchmarks' allocator does not run under Miri ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)); nor do `slime-app`'s three calls that read Windows' clocks, of which Miri gives the performance counter and its frequency, not the unbiased interrupt time ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)): CI runs `slime-tasks` and `slime-math` there, not `slime-app`.
  The benchmarks that load in the background report their longest frame, judged against no figure.
  The hierarchy's search is over the editor's interface's budget; M6c.Q3.
  Packages are neither signed nor built reproducibly, until Stage 11 ([ADR-0177](adr/0177-audits-and-releases.md)).
- **The message on a processor without AVX2 is in the programs that link `slime-app`, and tried by hand** ([the rule](rules/engine/tiers.md#the-processor)).
  `slime-cook` and `slime-mcp`, tools of whoever builds the engine, which takes such a processor already, hold no check: the system ends them on their first such instruction.
  No check in CI runs a program on an older processor: `qemu-x86_64 -cpu Nehalem` did on Linux, on 2026-12-29, for a debug build and one for shipping; nothing did on Windows.
  A system that turns AVX off on a recent processor is asked for too, by the code alone.
  On Windows, a game started by a double click shows it in a console that closes at once: a window should say it, once a game is packaged for players.
  A game built outside the engine's workspace takes no flag from it: it runs on any `x86-64`, slower, with the same bits, until its own cargo configuration names the processor.
- **A caster of shadows very far along the sun's direction takes the shadows of nearer ones in its cascade:** from about 300 km under the ground, and 30,000 km towards the sun (found as M7.2b2a closed).
  A cascade's depths range over all its casters (`CascadeView::view_projection`), and the bias, counted in their last bit, grows with that range: the shadows of what stands lowest go first, those of a box 10 m above the floor at 10,000 km under it.
  A body that fell through the floor is 300 km down after some four minutes. Its own shadow, that of a small thing farther than 100,000 km, falls beside its place, or nowhere.
  Leaving out what lies farther from the light's square than any shadow is worth would mend it.
  Followed at Stage 9a, with large exteriors.
- **Nothing has run nor measured `slime-math` on ARM** ([the crate](../crates/slime-math/README.md#what-keeps-the-bits-the-same)).
  Its vector instructions are written for `x86-64` alone; elsewhere the same code computes the numbers one after the other. The same bits are expected there, by the standard, and no golden hash has shown it.
  Followed when a system on ARM is taken up ([the platforms](rules/engine/tiers.md)).
- **The lock file holds `blocking` at 1.6.2** ([ADR-0185](adr/0185-rest-checked-in-ci.md)).
  1.7.0, the latest release, keeps an idle thread of its pool waking forever, which would wake the editor at rest through AccessKit's adapter.
  `deny.toml` bans 1.7.0 and later.
  It goes once a release of `blocking` ends its idle threads again.
- **Text edited in the engine's windows** ([ADR-0145](adr/0145-text-edited.md)).
  winit turns the input method off and on again as each field's input starts, and applies an edit whatever input it was for: on GNOME, a syllable left by the focus, kept in its field, may be written in the next one too. uwui's desktop host waits instead ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)); followed as the engine moves onto its platform layer ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).
  On Wayland, the clipboard needs a compositor that gives the protocol of the clipboard's managers, wlroots', niri's and Hyprland's among them, and falls back on X11 through XWayland elsewhere: in Mutter without XWayland, fields copy and paste nothing ([`compositors.md`](compositors.md)).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **The editor's look has no italic faces, and its fonts hold no Greek** ([ADR-0148](adr/0148-widgets.md)).
  It is built into the program, not cooked: the dev overlay carries it into a game's development build, and the game's build for shipping leaves it out.
  Followed at [M6c.L](plan/m6c.l.md).
- **The engine's windows do not follow all of the system's preferences** ([ADR-0149](adr/0149-the-looks-foundations.md)).
  On Linux, the system's dark or light preference is not read: winit reads no desktop's settings, and the portal of the desktop's settings would need a new dependency; Windows reports it.
  The system's size of text and less motion are given on neither: the editor follows neither, and gives no setting of its own ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).
  Followed by uwui's reader of the system's preferences, which the engine's platform layer calls once the editor is ported to it ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **The user's size of text is checked on the `widgets` example alone, and the look has one set of high contrast** ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)).
  At 200 %, a test finds no text of the `widgets` example cut, with the statistics, the sheet of shortcuts and a notification open; it reads labels, buttons, toggles, segments, tabs without a count and check boxes, not a field's text, a menu item's, a section's or a floating panel's title, a tab's count nor a list to choose from: menus, the palette of commands and the colour picker are not checked.
  The editor at 200 % is not checked: its boxes of fixed size that hold a text may cut it.
  The look's high contrast is dark alone: a user who asks for light and more contrast gets dark.
  Light or dark and more contrast choose the look's themes by hand (`slime_look::themes`), not from uwui's `Preferences`.
  Settled where the look becomes a value whose sets the interface chooses from `Preferences`, and the themes' test kit renders every look at 200 %; the editor, once ported to it.
  Followed at uwui's [1.30](https://github.com/Slime-Corp/uwui/blob/main/docs/plan/1.30-uwuis-look.md).
- **The engine gives uwui the frame's start and each event's reception, and nothing tells it of a resume** ([ADR-0227](adr/0227-the-time-that-motion-reads.md), [ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)).
  `slime-app`'s windowed loop gives uwui each frame's start (`FrameSource::Started`), not when the frame shows, and stamps each event as winit hands it over (`EventSource::Received`): winit gives neither time.
  Motion therefore steps with the loop's wakes and lags by the frames in flight, and a fling's speed would be read from stamps that cluster behind a busy frame.
  The loop's own waits end late by the length of a suspend, though what they wait for was due on the host's clock: on Linux, winit's `WaitUntil` waits on `std::time::Instant`, which stops during one; on Windows, winit waits by a relative time, which since Windows 8 does not count one. The loop measures the time suspended and logs it, but only once something wakes it.
  On macOS, the engine's host clock is `std::time::Instant` itself, which stops during a suspend; uwui's desktop host reads there the clock that goes on.
  The engine gives no root a clock of its own: no game's root runs on uwui yet, and the dev overlay and the editor follow the host's clock.
  The frame's time comes at M6c.Q2f ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)), and the clocks of games by the layer of games' interfaces, which feeds a game's clock to its roots ([`uwui-needs.md`](uwui-needs.md#slimeengines-own)).
  Followed at [M6c.Q2f](plan/m6c.q2f.md).
- **The engine gives the pointer's moves of a frame as one** ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md), [ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md)).
  The engine has one window: it holds one move of the pointer, without a target, the owner's choice; a host of several windows holds one for each.
  The engine holds the pointer's last move until another event or the frame: what the editor's viewport measures along the path, a drag's threshold and an orbit's length, sees one move for each frame, so a move out and back within a frame counts for nothing.
  The outputs tell the window only what changed since the run last read them: a presentation must give the same interface at every call once it gave one (`Presentation::ui`), or the window keeps the cursor and the input method that the interface asked before; no presentation gives another, and the contract stays until one does ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).
  A host that gives every move pays a hit test for each. The cost of a move on the lowest machine that the quality bar names is not measured: that machine is not set up yet ([`checks-by-hand.md`](checks-by-hand.md)).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **No check hears the notifications of the engine's windows** as a screen reader does; uwui's desktop host's does, on Linux ([ADR-0151](adr/0151-rich-widgets.md)).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **What the log says of agents' changes has limits** ([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)).
  The tools read its last 1,000 lines (`slime_channel::MAX_LOG_LINES`), and each change of an agent is one: a thousand values set push out what the program said of itself.
  Followed at [T1](plan/t1.md).
- **The dev overlay** ([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md), [ADR-0153](adr/0153-tab-and-f6-in-a-games-interface.md)).
  A frame after an entity is spawned or despawned makes the world panel's list again, every name read and filtered: past the budget of a list's frame at 100 000 entities.
  A frame after a rename reads again the names that changed and filters the list: over that budget too, 1.7 ms there ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)).
  The frames standing still, scrolled, or after the selection changed stay within the budget.
  Its panels keep the size that they open at, their content scrolling, where egui's fitted theirs.
  It holds its interface's tables of shortcuts, which a game's interface would share.
  A game loses F6 while its interface shows a root that holds an element that can take the focus, and F6 gives a panel's bar the focus first.
  Its look, the editor's, is built into the program: its themes are files of `slime-look`, read as the program starts, not from the disk while it runs.
  No check of CI runs a screen reader on it.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **Screen readers in the engine's windows** ([ADR-0146](adr/0146-screen-readers.md)).
  No check of CI runs a screen reader itself.
  CI reads and uses the `interface` example through AT-SPI on Linux ([ADR-0147](adr/0147-the-screen-readers-check-in-ci.md)); no check reads the engine's windows on Windows.
  The owner checks Orca and Narrator by hand, on the `interface` example and on the `world` example's dev overlay.
  A window's title set while the program runs does not reach its node: `slime-app` keeps the title it opened with.
  Where Windows refuses an event, AccessKit panics ([912](https://github.com/AccessKit/accesskit/issues/912)): the engine's windows, through winit, do not catch it, where uwui's layer does.
  `deny.toml` ignores three advisories of unmaintained crates that the adapter on Linux brings through zbus 5, zvariant, zbus_names and zvariant_derive, which zbus 6 holds: they go once AccessKit's adapter moves to zbus 6.
  Followed as the engine moves onto uwui's platform layer. What AccessKit's adapters and uwui's meaning lack on every host is in [uwui's debt](https://github.com/Slime-Corp/uwui/blob/main/docs/debt.md).
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **A game tells of its last crash in its log alone** ([rule](rules/engine/crash-reports.md#the-report)).
  A player who starts it from a desktop sees no log: the report is written, and nothing on the screen says where. What a game shows is its look, the owner's to decide.
  Followed when a game is packaged for players.
- **A program stopped by a signal while it loads counts as a crash** ([rule](rules/engine/crash-reports.md#the-hours)).
  Its reports are kept from the start of `main`, and termination signals are handled from its run on: a Ctrl+C in between ends it at once, and its next start tells of it. The share without a crash is told worse than it is, never better.
  Whoever makes the handling of signals start with the program says what a program without a run does with them.
- **On Windows, a home folder whose accented letters are written in another case stays in a report** ([rule](rules/engine/crash-reports.md#what-leaves-the-machine)).
  `without_the_person` (`crates/slime-app/src/crashes/report.rs`) compares ASCII's letters alone whatever their case: `c:\users\élodie` is not found where the system says `C:\Users\Élodie`. The system writes a path in one case, so only one that a person typed is concerned, and they read the report before giving it.
  Followed before reports are sent from the program, at 0.14.
- **What is lost when the machine crashes is not tried by cutting its power** ([rule](rules/engine/editor-journal.md#what-it-holds)).
  The tests cut the journal at every byte, leave zeros in it, and check that each entry is asked to be forced to the disk, which the system and the drive are trusted to do.
  Whoever has a virtual machine whose disk can drop what was not forced tries it.
- **A save that takes a level back to what an earlier save held may be taken for one that a crash undid** ([rule](rules/engine/editor-recovery.md)).
  A step saved, undone, then saved again, and a crash in the milliseconds between that save's files and the journal's mark of it: the level is right, but its history starts anew,
  and the person is told that steps are lacking, which a journal beside it keeps. Whoever changes `read` (`session/opening.rs`) compares the files with the level played.
- **A journal of version 3 or before whose last mark of a save is cut is taken for a level saved** ([rule](rules/engine/editor-recovery.md)).
  Were the save's files undone by the same crash, the level would open from them without the steps, which `<journal>.version-3` keeps and the log alone tells. This version's journals have no such case.
  It asks for a journal of an earlier editor and that crash together. Whoever changes `read` (`session/opening.rs`) compares the files with what the journal last knew of them.
- **An editor's journal keeps all that was never saved, and does not shrink while the editor runs** ([rule](rules/engine/editor-recovery.md)).
  A level edited for months, stopped each time without a save, has a journal that grows with that work, and takes longer to open. Followed if one is met.
- **A selection made just before a crash is lost** ([ADR-0134](adr/0134-the-editors-core.md)).
  The journal writes a selection made apart from a step with the entry that follows it.
- **A lookup reads Cargo's build directory, whose layout Cargo keeps internal** ([R1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#r1--rust-1100), [ADR-0304](adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)).
  ADR-0304 asks that a test or script find its programs through Cargo; Windows CI does (`scripts/test-directories.sh`), this one does not.
  Play's `profile` in `slime-editor` reads a test program's profile from `<profile>/build/<package>/<hash>/out/`: Cargo tells no program its own profile; a test fails if the layout moves.
- **A mesh that a passing error failed is not tried again** ([M6c.7](plan/m6c.7.md)).
  A mesh of an asset cache's request fails alone ([ADR-0128](adr/0128-asset-requests.md)), and is not asked for again until the cooked data changes, even after a passing error such as GPU memory running out.
  A scene's load still fails whole.
  Trying a passing error again is to decide with the editor's asset browser.
- **The world's storage keeps 4 MB per component type and per million slots, and gives nothing back after destruction** (Stage 10a).
  Each type keeps an index of 4 bytes per slot up to the highest slot that held it.
  Neither the index, the nodes nor the slots shrink ([ADR-0082](adr/0082-the-worlds-storage-and-handles.md)).
- **Masked foliage loses its coverage in its smaller mip levels** (Stage 9a).
  The cooker averages alpha from one level to the next: the share of texels above the cutoff falls in the levels drawn far away, down to none, and trees fade in the distance.
  Preserving coverage per level for textures that a masked material reads is to do before large exteriors.
- **Between two fixed steps, the children of a turning parent cut the arc's chord while their siblings stay on it** ([M7.8](plan/m7.8.md), part 2).
  A child moved by its parent is drawn in a straight line between its two positions.
  Interpolating through the hierarchy is to decide before skeletal animation turns many hierarchies.
- **After a glTF file is moved with its `.meta`, the cooker's cache keeps the old path** (the audit of version 0.6): the manifest names it, and warnings blame tables that are right.
  Followed at [M6c.7](plan/m6c.7.md).
- **Two `.meta` with one ID, one of them without a source, make the cook stop without saying which is the orphan** (the audit of version 0.6).
  Followed at [M6c.7](plan/m6c.7.md).
- **With `--watch`, after the cooked data is cleaned, a reload that the game refuses leaves it unable to save** ([M6c.7](plan/m6c.7.md), with cooking from the editor).
  `SceneLibrary::reload` forgets the changed scenes before the game accepts them, and the files of the old manifest are gone.

## Physics

What [`slime-physics`](../crates/slime-physics/README.md) lacks since M7.5a1. No game uses it yet; [M7.5a](plan/m7.5a.md)'s steps follow each.

- **A fast body passes through a thin wall.** What touches is looked for once a step, where the step begins: a contact foreseen stops what comes straight at a wall,
  and nothing holds a body that spins or slips past its edge, or that another wall turned aside within the same step; near a rim, the 2 mm by which two boxes may pass each other add to it. Each alone in a closed room, for 2 s, bounced from wall to wall from 83 m/s:
  no ball leaves through 10 cm, of 80,000; through 2 cm, 8 of 40,000 do whose radius is 2 cm, and none whose radius is 10 cm. Of 3,000 capsules, struck by one end while the other swings through, 8 leave through 10 cm that are 24 cm long, of a radius of 2, and none that is 40 cm long, of a radius of 5. With 250 balls to a room, 30 of 10,000 leave through 2 cm. Followed at step 2.
- **A contact foreseen may stop a body that would have passed beside.** Two boxes that go by each other corner to corner, in one step, are held apart by the plane between them; a crate
  that comes fast to a step of more than 2 mm is stopped by it before it is there. What is round passes, nearly always. A part that swings at the end of an arm is foreseen straight ahead, where it goes around:
  it is stopped by what is beside its way by up to half the arm by the square of the turn in a step, 3 cm for 2 m at 10 rad/s, and a box by a few centimetres more. Followed at step 2.
- **Very slender rods touch where they are not.** Two capsules that cross at less than 0.02 rad (`ALONG`, `src/round.rs`) touch at both ends of what they share, however far aside those are: a rod of 10 m by 2 cm, 2.5 m off its balance, stays up on nothing.
  Below 0.01 rad, two that cross are pushed out a little too far: by 1.5 cm for 20, 2 m long. Between two rods of 2 km by 2 mm, the direction is lost in the roundings. No game asks for either yet.
- **A turned crate still stops now and then where four slabs of a floor meet:** of 400 aimed near the crossing, 7 with slabs of 4 m and 72 with slabs of 50 m (`widest_gap`, `src/collide.rs`). Neither box alone says
  both that they are apart and that they are level. The widest gap of the six faces, against any level face of either box, was tried: 7 at every size. A floor laid as a [ground](rules/engine/physics-grounds.md) stops none. Followed at step 2.
- **A mass that goes down and up again lets a body creep:** what holds it lessens with its mass and is not raised with it (`State::weigh_again`). By a tenth at each step, a crate on a slope of 25 degrees goes down 3 cm in 30 s.
  No game asks for it yet.
- **Parts that are round are not joined** (`src/joined.rs`): each foot of a table on four balls is a contact of its own, held apart. It stands, and slides a little otherwise than one foot would. No game asks for better yet.
- **A body whose parts are many costs by its parts:** each pair of parts near each other is looked at by itself, and a body cut in a thousand parts that lies on another so cut has a block of contacts that one thread takes.
  Followed at step 4.
- **Walls are built whole, and one changed makes every body look again for its neighbours** (`Search::update`, `src/near.rs`). A door that moves is not a wall yet, and pushes nothing. Followed at step 1, with shapes changed while running.
- **The tree of the bodies is built whole, on one thread, as soon as one leaves its range** (`src/near.rs`), once a step or nearly so in a world that moves: one sort of 2,000 bodies. Followed at step 1.
- **A pile rocks as it is made, and what is heavy sinks in what is light.** Set down face on face, the top of ten crates sways by 2.5 to 4 mm in the first half-second and that of twenty by up to 17 mm; both then
  come to rest. A crate sinks by 8 mm in all under another a hundred times heavier, by 8 cm under one a thousand times heavier, and leaps by 30 cm once that one is taken off, higher if it is made light in its place. Followed at step 5.
- **What bears far more by some points than by others may walk,** though nothing pushes it. A body of 213 kg, 200 of which are in a cube of 20 cm between three legs a metre from its middle, goes up to 11 cm in 10 s, and 2 cm with 80 kg close to
  the side between two legs. Of 4,774 tables put on another, each with a load, 17 go more than 1 mm in 10 s, one of them 9 mm a second. A table of 14 kg,
  each of whose four legs is on a slab of its own, goes 1 cm in 10 s under a crate of 80 kg and 33 cm under one of 200; so does a box of 14 kg. The pushes swing from one step to the next, at 240 steps a second too. Followed at step 5.
- **Small boxes do not pile.** The sway and the sinking are the same for every size: ten cubes of 4 cm fall in some seconds, those of 6 cm stand, at 60 steps a second. Shorter steps help. Followed at step 5.
- **What gives all back may gain energy:** a cube with a restitution of 1, alone in a closed room, has up to one and a half times its energy after a minute, and less than it had later. No game asks for it yet. Followed at step 5.
- **A bounce shorter than a sub-step gives nothing back,** under a pull a hundred times the Earth's or more with steps of 10 ms, and a long step gives back less: 5 % less height at 0.1 s, 0.3 % at a sixtieth.
  A blow is sent back once a step (`Batch::end_bounce`). Followed at step 2.
- **A bar hundreds of metres long and a few millimetres thick never rests,** and enters the floor by some of its thickness: 500 m by 10 by 1 mm, by half-sizes. Lengths up to fifty times the thickness are tested. Followed at step 5.
- **A box with three unlike sides gains energy past some 30 radians a step,** 2,000 rad/s at a sixtieth. No game asks for it yet.
- **A hundred crates put at one place are thrown apart at 100 m/s,** each contact opening at 3 m/s at most, and through a floor of a metre. Followed at step 5.
- **On a wall two kilometres thick, a pile moves by up to 2 mm in a minute:** the way to the wall's centre is an `f32`. Triangles are seen in `f64` from the body, and one of 1,800 km holds as a small one: lay a [ground](rules/engine/physics-grounds.md)
  there.
- **Bodies that touch while they fall together go down a little faster than calculation says,** by 1 cm in the first second: the pull is added sub-step by sub-step.
- **More heaps fall than in Jolt.** Of 3,200 loose heaps of five crates born apart and dropped, over eight draws, 10 have lost a crate after 10 s, 1 in Jolt 5.7.0
  (`slime-physics-reference standing`). Followed at step 5, with the pile that rocks as it is made.
- **Eight threads give 3.9 times one, where Jolt has 4.4,** and one great heap 3.7 for 4.5 ([measured](measurements.md#m75a2-slime-physics-beside-jolt-ryzen-7-7800x3d)): the solver, cut in over a hundred
  stages, gains least. `World::step` takes every thread, two a core, on which the worst steps are longer than on one a core.
  On a loaded machine, a thread that the system takes away holds the others: steps of 7 to 20 ms were seen, longer than Jolt's. Followed at step 4.
- **2,000 bodies in motion, a third of them balls, are over physics' budget at worst,** by 8 to 11 % on eight threads once settled and by 48 to 63 % as their heaps are made ([measured](measurements.md#m75a3b-bodies-of-several-shapes-beside-jolt-ryzen-7-7800x3d)); a pit
  of every shape takes 2.4 to 2.5 times the budget at worst on eight threads, and 15 to 17 % more than Jolt's on one. Followed at step 4.
- **Bodies of several shapes take up to 65 % more than in Jolt:** 38 % settled, on one thread and on eight, with a third of 2,000 bodies stools of five boxes, whose worst steps take 1.9 times physics' budget on eight threads, 3 times it as their heaps are
  made ([measured](measurements.md#m75a3b-bodies-of-several-shapes-beside-jolt-ryzen-7-7800x3d)). Jolt keeps the contacts of two bodies that did not move beside each other; here each is worked out again at each step. Followed at step 4.
- **Balls and capsules cost 2 to 6 % more since bodies may hold several shapes,** and a copy of the world 3 µs more; bodies of one box, nothing. Followed at step 4.
- **To look at a world goes through every body,** on one thread, whatever moved: [some 0.1 ms for 2,000](measurements.md#m75a4-rays-beside-jolt-ryzen-7-7800x3d) (`World::look`), of which most is to put them in order again. Followed at step 4, with bodies at rest that cost nothing.
- **A ray may pass between two walls laid side by side.** Their places are on a grid of 2 µm, and a turned slab's sides are where an `f32` puts them, up to a tenth of a millimetre aside for one of a kilometre: a gap as thin may be left where they meet. The triangles of one [ground](rules/engine/physics-grounds.md) that share a side leave none; two grounds side by side may, as two walls.
- **A ray that begins in the seam of two boxes goes along it and meets neither:** more than 10 µm under their top and less from their sides. A crate at rest on tiles sinks by some 40 µm, so that a ray down from a corner of it that stands over a seam meets nothing.
  Begin it above, or lay the tiles as one ground, which has no seam.
- **Thousands of kilometres from the origin, a ray that goes on from less than 10 µm of an edge may meet the same box again,** where its place is rounded, by up to 2 µm: 11 of 283,000 made for it at 10,000 km, 538 of 273,000 at 10 million; none at 10 km.
- **On steep hills, a body may sink for a few steps,** by up to 14 cm at 5 m/s and 19 cm at 15, of 9,000 thrown on slopes of up to 60 degrees: most are thin rods or planks that fall across a crest or in a hollow while they spin. They come out by themselves.
  A box wedged by two slopes as it falls may leap out of them, by 56 cm at 5 m/s. Followed at step 2.
- **In a steep ravine, a thin thing often stops dead for a step,** its speed along the ravine lost too: wedged between two slopes less than a right angle apart, it is put where the step found it (`src/crossing.rs`). Of 1,000 arrows thrown between slopes of 60 degrees, 138 do at 5 m/s and
  257 at 40; of swords, 3 and 26; of planks, tables and crates, 2 at most; between slopes of 45 degrees, none. To keep the speed along the line where the two slopes meet would end it. Followed at step 2.
- **A thin rod that spins fast around itself may glide with an end under what it touches,** a ground or a slab: thrown at a ground at 5 m/s, 188 arrows of 80 cm in 1,000 stay more than a centimetre deep for six steps, and the worst for 146, by up to 35 cm.
  It turns by radians a step: the end goes up by its speed, so nothing pushes it, and is carried around instead, for what something touches is turned by one spin for the whole step (`spin_held`, `src/step.rs`). On a ground its middle stays over; through a slab, 390 go. To turn it
  sub-step by sub-step would change every world. Followed at step 2.
- **A very wide body over fine triangles takes a whole step to itself:** a plate of 200 m that spins on hills of 1 m cells takes 0.3 s a step, and up to 4 s. It touches tens of thousands of triangles, of which each is looked at, then kept only if it pushes. No game has any. Followed at step 4.
- **The bodies on a ground cost more than on a slab, and [than in Jolt](measurements.md#m75a5-grounds-beside-jolt-ryzen-7-7800x3d):** 1.6 times on hills on one thread, twice on eight, for they find what holds them again at each step (`src/footing.rs`), even at rest. 2,000 awake on hills are over the budget by 41 %.
  Followed at step 4, with bodies at rest that cost nothing; what still moves then is to be measured again.
- **A ray on a ground costs 13 to 45 % more than in Jolt** (`src/ground.rs`): each triangle is asked in `f64`, one after the other, so that none passes between two. A car's four still take under half of its sub-step. Followed at step 4.
- **A list of triangles takes three times the memory that it does in Jolt,** 45 bytes a triangle for 16, and heights five times, 7.4 for 1.5: Jolt packs corners and boxes in fewer bits, and heights in 8, which moves them by up to half a millimetre in hills of 30 cm. No game asks for better yet.
- **Hulls cost more than in Jolt:** 1.8 times the cycles on one thread where a third of 2,000 bodies are hulls, 2.7 times in one great heap of them, and 5 times on hills ([measured](measurements.md#m75a6-hulls-beside-jolt-ryzen-7-7800x3d), on a loaded machine). Most of it is to find again at each step where two that did not move touch (`src/faceted.rs`, `src/facet/hulls.rs`), which Jolt keeps.
  Worlds without a hull take 1 to 3.5 % more instructions since. The times beside Jolt on a quiet machine, and on eight threads, wait for M7.5a9.
  Followed at step 4, with bodies at rest that cost nothing.
- **A few stones never rest:** of 1,440 in heaps, 1 still moves after 40 s, and of 960 bodies made of several stones, 3 after 30 s; the same bodies made of boxes all rest. Of 1,920 each alone on hills, held by friction, 5 creep by 0.1 to 0.4 mm in 2 s. Followed at step 5.
- **On hills, a hull sinks as a box does where its centre passes behind the plane of a triangle,** which then holds it no more: by up to 8 cm, of 3,000 dropped, half of which go in by less than half a millimetre. Of 3,000 thrown at a slab at 15 m/s, the deepest goes in by 9 cm, and at 40 m/s by 29;
  none goes through, and they come out by themselves. Followed at step 2.
- **The corners that bear are chosen for hulls alone** (`src/bearing.rs`). Boxes keep the widest four of their corners below, which are all in a plane; on hills, where a box stands on crests, to choose as for a hull may hold it better. It was not tried: it changes every world of boxes.
- **A hull of more than 64 corners is refused, and nothing makes it simpler:** a game that takes the points of a model chooses among them itself. Followed with what makes hulls out of a model, in [physics in games](rules/engine/physics-in-games.md#not-built-yet).
- **No check builds the reference beside Jolt** (`crates/slime-physics/reference`): it asks for C++ and a download by Nix. A change of the public API of `slime-physics` may break it until someone measures;
  its scenes are built by `tests/threads.rs`.

## The first test game's street

What the street of [`games/open-world`](../games/open-world/README.md) costs and lacks, since M7.4a. Its figures were read on a machine that built other work at the same time.

- **By night, it takes about 21 ms of the RX 9070 XT at 3840 × 2160, about 9 by day** (the wood and the town around it counted, 2026-12-30), where 240 images a second leave 4. Its lamps are near one another, so that each pixel is lit by most of the sixteen lights drawn; the vertices
  of what is far are all drawn. Followed at [M7.4b](plan/m7.4.md), which sets the place's budgets, then at Stage 9a.
- **It is past four of the five budgets of *Hunna Wood*'s zone** ([the bar](quality-bar.md)): 9.1 million triangles for 1, 2,560 pieces placed for 800, 57 spot lights for 6, and 656 MiB cooked for 320; its textures, 146 MiB, are within. Every triangle has corners
  of its own, as it is flat, and no piece has a lighter version for far away. Followed at M7.4b.
- **Of its 66 lamps, sixteen light at once,** the nearest: one that comes among them, or leaves, shows as one walks. Followed at Stage 9a, whose method takes many lights.
- **Fine things shimmer as one walks:** leaves, wires, lines on the ground seen at a slant. Nothing smooths what moves from an image to the next, and textures are read without anisotropic filtering. Followed at Stage 9a.
- **Three things stand in for light that the engine does not carry yet:** the ceilings glow a little; metals are half metal at most, as they would reflect a sky that is not there; and a bare lamp is one or more spots, as its light would cross walls. They leave at Stage 9a.
- **The wood behind the filling station is all but black at night:** the moon alone lights it, as the sixteen lights drawn are the street's. Followed at Stage 9a.
- **The things of the place are named by their count** (`door in 3`, in `scene_files.py`), and a save finds them by these names: once one is added before others, a run saved earlier gives each its neighbour's state, a door open for another. Nothing worse, as what
  moves the story, the fuse and the panel, is one of its kind, and the side to which a door opens is the place's, not the save's. Followed at M7.4b, which places by hand.
- **A run saved where the place is changed since may hold its person:** they are pushed out of a new wall, but not from between several (`person.rs`). Seen from 12 places of the club, filled in M7.4a before anyone had the game; any later change of
  the place can do the same. The nearest place with room, found as the run is resumed, would settle it. Followed at M7.4b.
- **Twelve black slats hang in the street before the club**, nine metres from the sign that they belong to (`club_bulbs`, in `street.py`). They leave when its pieces are next published, as a piece built again must match the release that the game fetches. Followed at M7.4c.
- **The ground ends behind the buildings at a limit that stops the person and that nothing shows** (`Bounds`). A fence or a bank would say why. Followed at M7.4c.
- **The scripts that make it are long and terse** (`games/open-world/place`, 19,000 lines): a piece is a run of measures under short names. Only its pieces' looks were judged. No check runs them: a piece built again is judged by eye.
- **The editor draws the place's day, night, lamps on and lamps off at once,** as it does not know what `ShownWhen` hides; it says so by two suns. It also opens on all that is drawn, the town beyond too, where the street is a speck. Followed at [M6c.7](plan/m6c.7.md).

## Left by the review of the architecture before M6d.10

A review of 2026-11-16 read the code against what contributors, a change and a failure ask of it; it built and ran nothing, and its counts come from searches.
Each item below is costlier the longer it waits: more code written on it, or more files in the wild.
How the engine follows uwui is [ADR-0276](adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md); its crates and their names are [ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md) and [ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md); the rest of uwui's boundary with the engine is M6d.10b's ([`PLAN.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/PLAN.md#ideas-waiting-for-their-milestone)).

- **The simulation is written for one thread, and draws identities from the system's randomness.**
  `Simulation::fixed_step` takes `&mut World`, as every system of the engine and its games.
  `World::new_id` draws from `RandomState::new()` (`crates/slime-world/src/scene.rs`); queries walk in no particular order, which changes as components come and go.
  *Hunna Wood*'s rules work in `f32` on the world's `f64` translations, and transforms compose their rotations in `f32` (`crates/slime-world/src/transform.rs`): the same inputs do not give the same world on every machine.
  [ADR-0208](adr/0208-the-engines-promises-and-systems.md) promises a simulation that runs in parallel and replays bit for bit, its randomness seeded by the engine.
  Each system written before these rules is one more to change; meanwhile a simulation reads no clock and no randomness of the system ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).
  Decided by [ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md) and [ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md); followed at [M7.2b2](plan/m7.2b2.md) for identities, randomness and order, at [M7.6](plan/m7.6.md) for the cores.
- **Entities that an editor deletes one by one walk the world once each.**
  Once a component type may refer to an entity, each deletion that can be undone looks for who refers to it among every entity (`crates/slime-world/src/deletion.rs`): 4,096 of them took 9.9 s in a world of 100,000, on a loaded machine.
  A run's deletions record nothing to undo, and walk nothing (`World::carry_out`). One walk could serve all the deletions of a step of the editor's.
  Recording a deletion also copies every component, of every entity of the world, of a type that may refer to an entity ([ADR-0134](adr/0134-the-editors-core.md)); `world.undo.1k` measures the world's commands alone.
  No component of the engine's refers to an entity yet.
  Followed at [M7.12](plan/m7.12.md), or sooner by the first level whose deletions a person waits for.
- **A game's own kinds of assets need a cooking program of their own** ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).
  The program `slime-cook` and the editor, which cooks its data when it is missing (`crates/slime-editor/src/session/opening.rs`), run the engine's importers alone.
  A game that adds an importer calls `slime_cook::Cooker` from a program of its own, and cooks before it opens its editor.
  Of its own cook, the editor tells the error alone, neither the warnings nor the files that no importer reads.
  No game has a kind of its own yet; followed by the first milestone that gives one to a game or to an official module.
  Followed at [M7.5b](plan/m7.5b.md).
- **An importer from outside the engine's crates derives by itself the IDs of the several assets that it makes of one source** ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).
  `slime_cook::ids::sub_asset_ids` derives those of what a glTF file holds, for the four kinds of `SubAssetKind`; an ID derived once can never change, so the rule for other kinds waits for the first importer that needs it.
  Until then such an importer writes the IDs in its source, or derives them; a cook refuses two assets under one ID, and does not see an ID that changes from one cook to the next.
  Followed with the item above.
  Followed at [M7.5b](plan/m7.5b.md).
- **No check of CI loses a device on Direct3D 12 with a window,** which opens no device while a removed one lives in the process.
  `slime-gfx` logs an error when a clone of the old `Gpu` remains; an object that wgpu alone holds is not seen.
  Not followed yet.
- **The renderer's lane of loads looks for its next task among all that wait.**
  `drain` (`crates/slime-render/src/loads.rs`) scans every waiting task under one lock of the process, and a load makes a task per mesh and per texture: a cost that grows with the square of the tasks waiting, inferred, not measured.
  The lane and the task pool are the process's: tests that load take turns.
  Followed at [M7.6](plan/m7.6.md), part 2, before Stage 10a, whose cells load thousands of assets.
- **The whole check needs Nix** ([ADR-0292](adr/0292-a-quick-check-without-nix-when-contributions-open.md)).
  `scripts/check.sh` stops without `SLIME_LAVAPIPE_ICD`; images of reference are strict for any adapter named llvmpipe (`examples/common/reference_image.rs`), so another Mesa's lavapipe may fail them (not tried); on macOS, the engine's examples draw only with `WGPU_BACKEND=metal`.
  A contributor without Nix runs cargo's commands by hand, as `CONTRIBUTING.md` says.
  A quick check with rustup alone, and images strict for the pinned lavapipe alone, come when contributions open.
- **Outside contributors have no files of their own** ([ADR-0289](adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md)).
  `SECURITY.md` and a template of pull requests exist; a code of conduct and templates of issues come when contributions open.
  Contributions' terms are decided ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)), without the agreement's text or anything that checks it; source files carry no SPDX line.
  The names' policy that ADR-0207 promises before 0.14 is not written.
  Decisions for the owner; the agreement waits for the lawyer.

A review of uwui's architecture of 2026-11-17, read-only too, added these:

- **The editor's rename shows the entity's name for a frame as its row moves.**
  When rows added above a rename move its field to the next row, the field built there holds the entity's name for one frame, until the commit of the field that went gives back what the person typed (`crates/slime-editor/src/hierarchy.rs`).
  The text comes back before any key reaches the new field; only the frame shows.
  Followed at the editor's port onto uwui's host, on [items keyed by what they show](https://github.com/Slime-Corp/uwui/blob/main/docs/plan/1.17-one-list.md), which keep the field itself ([ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)).
- **What an agent's levels leave to a played game, and to the tools of `slime-mcp`** ([ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md), [ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
  Two sessions of one name are one agent to the game that an editor plays: what the person takes away from one in the editor's mark is taken from both there.
  An agent detached in the editor, then allowed again, enters the game that it plays only once the game is played again.
  The levels bind a program, not `slime-mcp`'s own tools (`start_game`, `cook`, `run_tests`), which the agent's client allows or not.
  Followed when a program shows agents what a person must be able to withhold, or when agents prove who they are.
  Followed at [M7.15](plan/m7.15.md).
- **What agents run by name in the editor has limits** ([ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).
  An operation that works on the editor's window is answered `given`: whether it failed shows in the window alone.
  `editing/undo`, `editing/redo` and `editing/write` do what the actions `edit.undo`, `edit.redo` and `file.save` do, under the same rules: two ways, one of which goes when the family next changes its version.
  What the person put below an entity that an agent saw selected goes with it when the agent deletes it, unseen: the selection did not change. *Undo* gives it back. Followed when agents and people work on the same entities at once.
  Followed at [M7.17](plan/m7.17.md).
- **A windowed run that panics is checked under Wayland alone** ([ADR-0298](adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md)).
  `slime-app`'s windowed driver catches a panic in each call that the event loop makes of it (`crates/slime-app/src/windowed.rs`); `windowed_lifecycle.rs` checks it in a headless Yuna.
  On Windows, while the user resizes or moves the window, the loop does not ask the driver whether to end until the user lets go: a panic then leaves the window on screen, undrawn, until that moment, which nobody has seen.
  No program makes a windowed run panic, so no check by hand covers Windows or macOS.
  Followed as the engine moves onto uwui's layer, which catches the panics of Win32's and AppKit's callbacks.
  Followed at the editor's port onto uwui's host ([uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#then-slimeengines-editor-and-yuna)).
- **A panic's message is read from its payload in two places** (`crates/slime-reflect/src/support.rs`, `crates/slime-app/src/error.rs`), and uwui's desktop host makes a third.
  The three crates share no dependency where one helper could live; the standard library gives none for a payload that `catch_unwind` caught.
  Followed by whoever changes how a panic is told.
  Followed at [M7.6](plan/m7.6.md), part 1.

A review of the engine's architecture of 2026-11-17, read-only too, added these:

- **The process's threads and queues have no end and, most, no bound.**
  `slime-tasks`' pool starts its threads once for the process and never stops them, its count fixed, its two queues unbounded (`crates/slime-tasks/src/lib.rs`); the renderer's lane of loads and the asset cache's loads are unbounded too.
  The threads that read standard input, the system's dialogs and Play's log are not joined, nor are those of `uwui-agent-channel`, which serve the development channel.
  Followed at [M7.6](plan/m7.6.md), part 2, for the pool, its queues and the loads. No milestone holds the threads that are not joined yet.
- **Four public functions return their errors as text.**
  `SceneLight::check` in `slime-assets` and three of the editor's window return `Result<_, String>`, against [ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md); a caller cannot tell their cases apart.
  Followed by each milestone that touches one of them; a check once none is left.
  The editor's three draw its window without a window of the system, for the images and the benchmarks: followed by [the editor's port onto uwui](rules/engine/following.md), which rewrites them.
- **The cooker never removes what no source makes any more.**
  The directory of cooked data grows with every change of a source (`crates/slime-cook/src/cook.rs`).
  Followed at [M7.6](plan/m7.6.md), part 2.
- **The editor's look misses two criteria of WCAG 2.2, one by choice** ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).
  A field is told from its panel by a shade alone, about 1.1 to 1, where 1.4.11 asks 3 to 1: the owner's choice; the theme of high contrast draws the edge.
  In the compact density, rows are 22 px high and fields 20, under the 24 px of 2.5.8; the balanced one, the default, meets it.
  Decided, not built: followed at [M6c.L](plan/m6c.l.md), and at the owner's trial, [Checkpoint B](plan/checkpoint-b.md).
- **A level whose own file is a link inside its directory loses that link at the first save** (low).
  The save puts a new file in the link's place (`crates/slime-editor/src/saving.rs`), and the steps made after it are not recovered at the next start. A link out of the directory is refused.
  Followed by nothing: the editor makes no such link; if a person asks for it.
- **A level's file written by another program leaves the editor with no way on.**
  Writing the level is refused from then on (`Level::write`, `crates/slime-editor/src/level.rs`), so that nothing is lost, but neither version can be chosen in the editor; after a restart, `--discard` alone opens the level, the steps not written set aside.
  An agent that edits files, or a change of branch, is enough. Followed at [M7.17](plan/m7.17.md), with the agent's tile, which asks the person ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)).

## Left by the audit of Stage 6d

What the audit of 2026-12-29 found and did not correct; what it corrected is in [its record](audits/2026-12-29-stage-6d.md).

- **In the hierarchy, a screen reader hears a button, not the item of a tree.**
  The row's `TreeItem` has the level and whether it is open, and takes no focus; the button inside it takes the focus and tells neither (`crates/slime-editor/src/hierarchy.rs`). The eye and the lock are read without their entity's name.
  Followed at the editor's port onto uwui's host, on uwui's [one list](https://github.com/Slime-Corp/uwui/blob/main/docs/plan/1.17-one-list.md).
- **No key moves a viewport's camera** (WCAG 2.1.1).
  `view.frame_selection` alone brings it before what is selected, always from the same side. Orbiting, panning and flying need the pointer (`crates/slime-editor/editor.keys.kdl`).
  Followed at [M6c.L](plan/m6c.l.md).
- **Some contrasts of the editor's look are under WCAG AA, and a notice's kind shows by a colour alone** (`crates/slime-look/look/editor.style.kdl`).
  A menu's item that has the keyboard stands on its menu at 1.4 to 1 in the dark theme and 1.2 in the light one, where 3 is asked. In the theme of high contrast, the filled part of a slider or of a progress bar is at 1.08 to 1 on its track. In the light one, links to entities are at 3.1, where 4.5 is asked.
  Followed at [M6c.L](plan/m6c.l.md), whose themes replace these and whose check of contrasts holds these pairs.
- **The operations on a letter alone run anywhere in the editor's window, and cannot be turned off** (WCAG 2.1.4).
  With Blender's keys, `X` deletes the selection even while a tab has the focus; undoing brings it back. The person chooses between two tables of keys and changes none.
  Followed at [M6c.L](plan/m6c.l.md).
- **The help of a component's field shows to the pointer alone** (`crates/slime-devui/src/values.rs`).
  Followed at [M6c.5f](plan/m6c.5f.md).
- **A refused step that added a part keeps the short name that it gave the part** (`World::add_part`, `crates/slime-world/src/parts.rs`).
  The next part takes another name in this run, but not when the journal is played again. If the editor crashes between writing the level and noting it in its journal, it then says that the level changed apart from it, and asks for `--discard`; the level's file holds everything.
  Dropping the entry when the refused step is rolled back corrects it. Followed at [M6c.6a3](plan/m6c.6a3.md).
- **A text from the system's clipboard is read whole, whatever its size** (`crates/slime-platform/src/clipboard.rs`).
  arboard gives no way to bound it: another program can have the editor hold as much memory as it offers. Followed as the engine moves onto uwui's layer, which reads the clipboard itself and bounds it.
- **Programs hold the paths of the machine that built them.**
  `slime-render` holds the directory of its shaders' sources (`crates/slime-render/src/shaders.rs`), which every program takes with it, from `CARGO_MANIFEST_DIR`, which the shipping profile's `trim-paths` leaves as it is: a program given to others tells where it was built. *Hunna Wood* holds that of its cooked data too, until it leaves.
  Followed before any program is given out.
- **A test of the bloom fails on a real graphics card.**
  `light_beyond_the_largest_half_keeps_its_halo` (`crates/slime-render/tests/bloom.rs`) asks for 0.6 % at most and gets 0.7 % on an RX 9070 XT, under Mesa's RADV; it passes on lavapipe, which the checks use. The tolerance or the shader's precision is to find.
  Followed at [Stage 9a](ROADMAP.md#stage-9a--production-renderer--010).
- **A cache of assets past its budget of textures looks for what to drop at each frame.**
  While what the frame draws holds more than the budget, `AssetCache::keep_within_budgets` lists every mesh's textures again and drops nothing (`crates/slime-render/src/cache.rs`).
  Followed at [M7.6](plan/m7.6.md), part 2.
- **The editor's list of prefabs costs the square of their number** (`prefabs`, `crates/slime-editor/src/session/opening.rs`), as the cooked data loads: each source is compared with all the others. Not seen below thousands of files.
  Followed at [M6c.7](plan/m6c.7.md).
- ***Hunna Wood* reads its cooked materials on the thread that draws, and tells its log alone that its last save failed.** `games/open-world`, which replaces it at [M7.4](plan/m7.4.md), does neither.
- **Emptying a parent, and marking scattered values, cost more than they did** (`World::set_parent`, `World::get_mut`): 22 ns a child where it was 6, 21 ns a light where it was 14 ([measured](measurements.md#m6d12-every-budget-measured-again-rx-9070-xt-and-ryzen-7-7800x3d)).
  What they do for saves since is the cause, as the code reads; no measure tells its parts apart. No budget holds them, and no frame was seen to suffer.
  Followed at [M7.6](plan/m7.6.md), part 5, which makes identities compact in memory.
- **Files too long have no plan of their own.**
  `scripts/lengths.txt` lists them, and they may only shrink. `document.rs` of `slime-world` is cut at [M7.6](plan/m7.6.md), part 4, with saves in parts; its `write_back.rs` and `scene_file.rs` at [M6c.6a3](plan/m6c.6a3.md); `compose.rs` of `slime-serialize` and the editor's `play.rs`, whose `drive` has 359 lines, at [M6c.6b](plan/m6c.6b.md).
- **Some public functions are called by tests alone.**
  `read_file`, `read_partial` and `write_partial` of `slime-serialize`, `Gpu::create_index_buffer`, `Placement::override_count` and `World::transforms_are_computed`. Each milestone that touches one removes it, or gives it a caller.
- **Code written twice.**
  `footprints`, the weights of a smaller mip level, in `slime-gfx` and `slime-cook` (`src/texture.rs` of each), which `slime-color`, below both, could hold: one corrected alone would give a cooked texture other small levels than one made in code, and no test compares them. The start-up options of two examples; the builder of glTF files of the tests.
  Followed at [M6c.7](plan/m6c.7.md) for `footprints`, by whoever changes the others.
- **Sentences of more than a hundred words** remain in the documentation of public items: 41 on the day of the audit. Whoever changes one cuts it.
- **Some promises are held by no test**, as mutants made by hand showed; the code keeps them today.
  That the scenes a watched game cannot play leave it as it was, in *Hunna Wood* alone (`take_assets`, `games/hunnawood/src/simulation.rs`);
  the ID of the default material, on which references rest (`crates/slime-cook/src/ids.rs`); that a link to nothing is not written over (`aside.rs` of `slime-files`, `upgrade.rs` of `slime-cook`).
  The first leaves with that game at [M7.4](plan/m7.4.md), the others by whoever changes these files.
- **No tool finds a line that could be dropped without a test failing.** `cargo-mutants` changes operators and bodies, never drops a lone statement: the calls that force a file to the disk were found by hand. The render crates, `slime-tasks`, `slime-mcp` and `slime-channel` were not tried so. Followed at the next stage's audit.
