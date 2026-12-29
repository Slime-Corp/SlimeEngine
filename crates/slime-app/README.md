# slime-app

Running a game's program: its rules, which the simulation's host of `slime-sim` steps, and what the
player sees, a presentation; the window, the GPU and the interface around them; the main loop,
starting and stopping.

## Status

Games run headless or with one window that receives keyboard and mouse input and that they draw
into with the GPU; the main loop, exit requests, errors at
startup, clean shutdown on Ctrl+C and other termination signals, profiling spans and diagnostics
work; a windowed run that asks for it goes on with a new GPU device after a lost one; a run
built with the `development` feature and started with a token answers the tools that drive it
through the development channel, and one whose person turned listening on answers the agents that
the person allows; a run built with the `accessibility` feature gives its
presentation's interface to screen readers. What is
missing is listed in `docs/debt.md`, the known debt.

## Role

- Runs a game as a *simulation*, its rules, and a *presentation*, what the player sees
  (`docs/adr/0121-a-game-as-a-simulation-and-a-presentation.md`), through the phases of a frame
  (`docs/adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md`): the
  simulation changes the world in its fixed steps; between two of them, commands change it, which
  either part sends and whose effect shows in the image of the same frame. All else reads it.
- Drives the simulation's *host* (`slime-sim`), which owns the game's world, its two times, its
  input and the commands queued for it: decides when a frame runs and how much time it represents.
- Turns the window's keys and mouse buttons into the values of the game's *actions*, by a table that
  the game gives (`Controls`): the simulation never sees a key.
- Ends the program with a plain message, before `main`, on a processor older than
  [those it is built for](../../docs/rules/engine/tiers.md#the-processor).
- Runs with or without a window. Running without one (headless) is a normal configuration, which
  automated tests use. This crate builds the window, the GPU and uwui all the same: a server or a
  tool that must not builds `slime-sim`, and drives a host itself.
- Passes on to every run in progress what the whole process hears, a termination signal and the end
  of the tool that started the program: runs share nothing else (`src/runs.rs`).
- With a window, opens the GPU that draws into it, and gives each frame an image of the window to
  draw into, which it then shows.
- With its `development` feature, which a game turns on by default and a build for shipping leaves
  out, answers the tools that drive a run started with a token, through the development channel
  (`slime-channel`, `docs/adr/0122-the-development-channel.md`). It makes the pages of the world's
  entities and of its log, and has uwui make those of the interface's elements, each page within
  its share of the frame
  (`docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md`).
- With its `accessibility` feature, which the examples turn on, and the editor once it has a window,
  and games leave out until Stage 7, gives screen readers what the presentation's interface means,
  through AccessKit's adapter of the window (`docs/adr/0146-screen-readers.md`).
- Draws uwui's display lists and canvases over the engine's targets, with its images: the engine's
  bridge to uwui (`InterfaceRenderer`,
  `docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`).
- Gives again `uwui` and `uwui_render`: a game takes them from here, never by a dependency of its
  own, since a second copy, from another commit, would be of other types
  (`docs/rules/engine/following.md`).
- Sets up the engine's diagnostics.

## Entry points

A game implements `Simulation`, its rules, and hands it to `run` with its `Presentation`, or `()`
for none:

```rust
use slime_app::{AppConfig, Simulation, SimulationContext, StepContext};
use slime_world::World;

#[derive(Default)]
struct Game {
    fixed_steps: u32,
}

impl Simulation for Game {
    fn fixed_step(&mut self, _ctx: &mut StepContext<'_>, _world: &mut World) {
        self.fixed_steps += 1;
    }

    fn update(&mut self, ctx: &mut SimulationContext<'_>, _world: &World) {
        if ctx.time().real().elapsed().as_secs() >= 1 {
            ctx.request_exit();
        }
    }
}

let mut game = Game::default();
// The default configuration runs headless, and never calls the presentation; set `window` to open
// one.
slime_app::run(&mut game, &mut (), &AppConfig::default()).expect("this game starts");
assert_eq!(game.fixed_steps, 60);
```

With a window, the presentation draws each frame. This one clears the window to a color; the
`window` example (`examples/window.rs`) also creates GPU objects in `start` and draws a triangle:

```rust,no_run
use slime_app::{AppConfig, Context, Presentation};
use slime_color::LinearColor;
use slime_gfx::{RenderPassDescriptor, RenderTarget};
use slime_platform::WindowConfig;

struct Sky;

impl Presentation for Sky {
    fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
        let gpu = ctx.gpu().expect("windowed runs have a GPU");
        let sky = LinearColor::rgb(0.1, 0.3, 0.8);
        let pass = RenderPassDescriptor {
            target,
            clear: Some(sky),
            depth: None,
            timer: None,
            resolve: None,
        };
        gpu.render(&pass, |_pass| {});
    }
}

let config = AppConfig {
    window: Some(WindowConfig::default()),
    ..AppConfig::default()
};
// A failed run has been logged, with each of its causes: the caller only reports the failure.
if slime_app::run(&mut (), &mut Sky, &config).is_err() {
    std::process::exit(1);
}
```

- `Simulation`: a game's rules, which change its world on game time from the input given as data,
  without a GPU or a window: `start` once, then for each frame `fixed_step` once per fixed step
  of game time due and `update` once, then `stop` once. `fixed_step` receives the world, to change,
  and a `StepContext`: the input of the step's own span of time (`Input`, the values of the game's
  actions, each change with its place in the step), the step's number and game time. `update`
  receives the world to read alone, and a `SimulationContext`: both times, commands to send and
  inputs to set for the next steps. Both ask the run to stop (`request_exit`), or fail it
  (`exit_with_error`), and its host decides what stopping means. `command` applies a command of the
  game's own, such as a restart, and `arrived` takes, as a step begins, what another thread made
  for the run. A game that saves its runs implements `save` and `load` too, to a file given, which
  the development channel asks for (`docs/adr/0125-saves-per-scene.md`); by default they refuse.
  `apply` applies each command on the world, from the presentation, the dev overlay or
  a tool: by default to the world, while the editor makes steps of them; `scenes` gives the game's library of scenes, through which the commands that an editor sends the
  game that it plays place prefabs (`docs/adr/0165-editing-while-playing.md`). It is `slime-sim`'s,
  given again here, as all that a game names of its host.
- `Editing`, with the `development` feature: what the simulation of an editor answers besides, which
  `run_editor` runs in place of `run`. A game implements none of it: its run refuses what a tool
  asks of an editor. `edit` answers the requests (`docs/adr/0135-the-editors-program.md`);
  `actions` tells what it declares and may run now, and `run` runs one for an agent and says what
  came of it, where a game's are its interface's
  (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`);
  `edits_wait` says when those that change the level or the selection wait, with the values that
  tools set and the commands that they apply, as while a person drags a handle, the channel keeping
  them meanwhile (`docs/adr/0161-the-open-step-and-the-handles.md`); `wait` answers a request that
  waits for a change, a page of the journal from its end or a proposal, which the channel asks again
  in each frame that runs, once its phases ran, without running one for it; `apply_for` applies a
  tool's command,
  given its agent, which the editor keeps with the step; `limit_agent` hears what the person took
  away from an agent; `sessions` tells it, at each frame, which agents are still there, whose
  proposals go with them, and `proposals_wait` says until when the next proposal waits, in a line of
  their own behind the edits
  (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
- `Presentation`: what the player sees, which reads the world and never writes it: every method
  receives it as `&World` or not at all, so that a presentation that writes the world does not
  compile. `start` once the window and the GPU are open; `on_event` for each event of the window
  that its interface did not take, which returns whether the presentation takes it for itself, as a
  key that it alone reads: no action then hears a key or a button put down, and always hears one let
  go; for each frame, `update`, once the steps ran, where its menus act: a command that it sends
  there shows in the image of the same frame, while one sent later waits for the next; then
  `extract`, which reads the world and makes what the frame
  draws, then, when the window can show a new image, `render`, which draws it into the window's
  image without the world (`docs/adr/0111-the-frame-contract.md`), and `views`, which names the
  views that it drew there, each with its rectangle (`ShownView`), so that a tool captures one
  through the development channel (`docs/adr/0126-views-apart-from-the-renderer.md`), with
  `view_settings` and `set_view_settings`, which hand a tool a view's settings as reflection
  describes them (`Reflected`), and take them back changed
  (`docs/adr/0127-the-settings-of-a-view.md`), and `reports`, the named values, as described, that
  it gives tools, an asset cache's and its views' statistics (`docs/adr/0128-asset-requests.md`),
  and `pick`, which picks the entity at a pixel of a view for a tool and gives it to a `PickAnswer`
  once it knows it (`docs/adr/0130-picking.md`), and `ui`, its interface, if it has one, which a
  tool reads, acts on, captures element by element and waits on, framed in `extract` or `render`,
  after each of which its waits are checked
  (`docs/adr/0143-what-agents-see-of-the-interface.md`,
  `docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`),
  which the presentation draws in `render`
  itself (`InterfaceRenderer`, below), and to which the dev overlay adds its panels as roots
  (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`); the run connects it to the window:
  before each frame, it gives the interface's target the size of the window's images, which the
  device may limit below the window's, and the window's scale (`Ui::set_target_size`,
  `docs/adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md`),
  none while the window has no area; each event goes to the interface first, as uwui's host event (`Ui::event`), the window's focus
  included, which reaches it before the keys and buttons that the platform releases as the focus
  leaves, but the pointer's moves, which the game sees first and the interface as one, the last
  of a frame; and to `on_event` and the game's input only when the interface did not take it,
  but a key or a button let go, which always reaches the input; the interface, once given, must
  be the same one at every call; the interface gets the run's waker, and the times of the host's
  clock, which counts a suspend: each event's reception and each frame's start, uncapped
  (`docs/adr/0227-the-time-that-motion-reads.md`,
  `docs/adr/0251-the-engines-host-clock-and-its-times.md`); after each frame, an image drawn or
  not, and right after each event that the interface took, the run does what the interface's
  outputs ask (`Ui::outputs`): the pointer's shape, the input method allowed while one of its
  fields takes text, a text written on the system's clipboard, then each read of it answered,
  at once unless the program that copied is slow or hung (`docs/adr/0145-text-edited.md`,
  `docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`,
  `docs/adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md`); and,
  with the `accessibility` feature, screen readers get
  what changed in what it means; `gpu_lost` and `gpu_restored` when the run replaces a lost GPU
  device, which a game asks for with `AppConfig::restore_lost_device`: it drops its GPU objects in
  the first, before the new device opens, and creates them again in the second
  (`docs/adr/0075-recovering-from-a-lost-gpu-device.md`); `stop` once. Only windowed runs call it.
  - A `start` can fail: it returns `Result<(), AppError>`, where `AppError` is any boxed error (`?`
    converts errors into it). After a failed `start`, no frame runs, neither `stop` is called and
    `run` returns the error. `gpu_restored` can fail too, which stops the run with the error. The
    other methods return nothing: one that hits an error it cannot handle passes it to
    `exit_with_error`, which stops the run as an exit request does, both `stop` methods included,
    and makes `run` return it (`docs/adr/0043-application-errors-during-a-run.md`).
  - A panic, in the game's code or in the engine's that the run calls, ends the run at once:
    neither `stop` is called, nor any other method of the game's, and `run` returns
    `RunError::Panicked`, so that the state that panicked is never saved over the last good save;
    a panic inside the windowing layer itself is not caught
    (`docs/adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md`).
  - `render(ctx, target)` is not called in frames where the window cannot show a new image: while
    it is minimized, while the GPU has more than one image left to finish, or when its next image is
    not ready in time on Vulkan (on Direct3D 12, wgpu waits up to one second for it, then the frame
    is drawn late; on Windows with Vulkan, wgpu treats a wait of more than one second as a lost
    device, and the run stops).
- `run(&mut simulation, &mut presentation, &config)`: the host of a game's program. It sets up
  diagnostics and a handler for termination signals, then runs the game until it requests an exit,
  another thread stops it (`Stopper`), the window is closed, the process receives SIGINT (Ctrl+C), SIGTERM or SIGHUP, or
  `AppConfig::frame_limit` is reached. In every case the frame in progress finishes and both `stop`
  methods run, the presentation's first, and a windowed run waits one second at most for the GPU to
  finish its last images (`docs/adr/0344-images-that-never-queue-up.md`); a second signal, half a
  second or more after the first, ends the process at once (exit code 130) for a game that no longer
  finishes its frames; one that comes sooner, as when a closing terminal sends SIGHUP twice, is
  ignored
  (`docs/adr/0012-clean-shutdown-on-termination-signals.md`).
  - Headless: frames run back to back with simulated time: each frame represents one fixed step,
    so runs are deterministic. Neither the windowing system nor the GPU is touched, and the
    presentation is not called.
  - With a window, `run` must be called from the main thread (it panics otherwise). The window and
    the GPU exist before the `start` methods. Frames represent the real time between them. The
    engine asks for a frame on average at most `AppConfig::max_frame_rate` times per second (60 by
    default) and sleeps in between; a frame runs each time the windowing system lets the window
    draw, which also happens on its own initiative, for example during a resize
    (`docs/adr/0020-rendering-in-the-main-loop.md`). The images are shown as
    `AppConfig::present_mode` says: by default, each one replaces the image waiting to be shown, on
    windows that offer it, the others falling back to `PresentMode::Fifo`,
    so the display never makes a frame wait (`docs/adr/0021-frame-pacing.md`). On Wayland, a frame
    also waits for the compositor's signal that the window can show a new image, which comes in
    step with the display while the window shows. Everywhere, a frame waits until the GPU has one
    image at most left to finish, the loop handing on events and stopping meanwhile, so that on a
    GPU that falls behind, fewer images come, each showing the latest input; what a thread or a tool
    asks of the run meanwhile is answered in frames without an image
    (`docs/adr/0344-images-that-never-queue-up.md`). The window *holds its frames* while that signal
    has not come, as for a hidden window, while its size is zero, as a minimized window's on
    Windows, while the system says that it is covered whole, on X11 without a compositing manager
    and on macOS, or while its surface is given up: the loop then wakes on no schedule of its own,
    but to make the surface again, and runs a frame only for what asks from outside, an event, a
    wake or the development channel, after a short wait, and once, at the start of a hold that
    waits for the compositor's signal, to check that its last image reached the compositor; each
    such frame, and the one that ends the hold, represents one period of the schedule at most
    (`docs/adr/0187-a-hidden-window-at-rest.md`). With `PresentMode::Fifo`, every image is shown
    in step with the display, which can block a frame: up to one second when the compositor
    rarely shows a hidden window.
  - On demand, with a window or without: `AppConfig::on_demand` runs a frame only when something
    asks for one, the loop waiting meanwhile, as the editor's program does
    (`docs/adr/0156-the-editors-window-and-its-operations.md`): an event of the window, a request of
    the development channel, the presentation's interface while it moves, holds a change to draw
    after a frame that drew an image, or once its next frame is due (`Ui::needs_frame`,
    `Ui::next_frame_due`, of `TargetId::MAIN`), the program through `Context::request_frame` or
    `SimulationContext::request_frame`, the frame before if a command or a tool changed something
    once its updates had run, or at a time that it gives through `Context::request_frame_at`, a view's new size that has held still
    ([ADR-0158](../../docs/adr/0158-the-viewport.md)), or another thread through a `Waker`
    (`Context::waker`, `SimulationContext::waker`); a termination signal and the end of the tool
    that started the program wake it too. The frames asked one after another follow the schedule of
    `AppConfig::max_frame_rate`. The frame that ends a wait represents the time since what asked
    for it, not the wait. A game keeps its scheduled frames, unless it sets them on demand while
    it runs, `Context::set_on_demand`, as while it is paused
    ([ADR-0185](../../docs/adr/0185-rest-checked-in-ci.md)).
  - It returns a `RunError`: `Init` when a `start` fails, `App` when `gpu_restored` failed or the
    game passed an error to `exit_with_error`, `Platform` when the window cannot be opened (for
    example without a display server) or its event loop fails, `Gfx` when no GPU can draw into the
    window or when the GPU device or the window's surface is lost for good during the run. A
    surface that `slime-gfx` gives up is made again after a wait, the window holding its frames
    meanwhile; the fourth given up within five minutes is lost for good
    (`docs/adr/0025-giving-up-a-lost-surface.md`,
    `docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`);
    `Context::lose_surface` gives it up on purpose, for tests, as `Gpu::lose` loses a device.
    After a loss for good, the run stops like after an exit request, both `stop` methods included
    (`docs/adr/0022-losing-the-gpu-device.md`), unless the device was lost and the game set
    `AppConfig::restore_lost_device`: the run then opens a new device and goes on. It gives up at a loss that comes after three new devices within five minutes, and when no
    device should or can replace the lost one; it does not try when it is stopping anyway. A loss
    that the presentation meets, an error of a lost device that it passes to
    `Context::exit_with_error` or returns from `gpu_restored`, is the run's to handle, as one the
    run found (`docs/adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md`). Only
    one windowed run, or attempt, is possible per process. A failed run is logged at the `error`
    level with each of its causes (`the run failed: cannot draw into the window: no GPU adapter is
    available: ...`), which the error's own message, the most general, does not give.
  - The signal handler replaces any other handler the process had for these signals, except one
    installed earlier through the `ctrlc` crate, which is kept. It stays installed after `run`
    returns: a signal then no longer ends the process by itself, and only the second one received
    in the process, half a second or more after the first, ends it (exit code 130).
  - On Windows, Ctrl+C and Ctrl+Break in a console stop the run the same way; closing the console
    window ends the process at once, without the `stop` methods, and logging off and shutting down
    end it without them too.
- `AppConfig`: the window (`None`, the default, runs headless), the frame limit, how the
  simulation's host cuts time (`host`, a `HostConfig`: the fixed step, the most fixed steps per
  frame, the longest frame delta), the most frames per second, whether frames run only when
  something asks for one (`on_demand`, as the editor's program runs), the present mode and whether a
  windowed run replaces a lost GPU device (`restore_lost_device`); each field's rustdoc gives its
  default. Write it as a struct literal ending with `..AppConfig::default()`.
- `Context`: what each method of the presentation receives: what the host's `Control` does, and what the run adds to
  it, the window (`window`), the GPU that draws into it (`gpu`) and the format of its images
  (`surface_format`), all `None` when headless. It gives both times (`time`); game time's speed, pause and one step (`set_speed`, `pause`,
  `resume`, `step`), applied from the next frame, and its hold, which a game sets while it is not
  ready to be played, apart from the pause (`hold`, `held`);
  the game's actions, to read as they stand now, ahead of the steps, as a camera reads the look
  (`input`), and to set for the next steps (`set_input`);
  the commands, on the world or the game's own (`send`, which hands back one past
  `slime_sim::MAX_COMMANDS`), and those last refused, each with the step that it followed
  (`refused`); stopping the run (`request_exit`), or
  failing it (`exit_with_error`); and whether it is going to stop (`exit_requested`), which reports
  a termination signal as soon as it arrives, even during a `start` or in the middle of a frame,
  and, with the `development` feature, the end of the tool that started the game with a token, whose
  pipe on the game's standard input closed.
- `InterfaceRenderer`: the engine's bridge to uwui, through which presentations, the dev overlay,
  the editor's window and the benchmarks draw their interfaces
  (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`). Made for the format of
  the targets that it draws into, `InterfaceRenderer::new(gpu, format)`, it draws a display list
  over a target, `draw(gpu, &fonts, &list, images, &target)`, the engine's images given by their
  keys as `InterfaceImage`s, textures or targets that views drew, or a canvas that the program
  fills itself, `draw_canvas(gpu, &canvas, &images, &target)`. A program drops it when the GPU device
  is lost, and makes it again with the new one. "How the bridge draws", below, says what is behind it.
- `Controls`: which key or mouse button gives each action its value, a table in the game's code
  (`AppConfig::controls`): `button` gives 1 while it is held, `axis` gives 1 for one and −1 for
  another, `turn` turns an angle at a speed while one of two is held.
- `Host`, `Control`, `Action`, `Input`, `InputQueue`, `StepContext`, `Waker` and `time`:
  `slime-sim`'s, given again here.
- `init_diagnostics()`: installs the log subscriber (output on standard error, filtered by the
  `SLIME_LOG` environment variable; events that cannot be written because standard error is gone
  are dropped) and a panic hook that logs panics, then logs the engine version, operating system,
  CPU architecture and number of logical CPUs. `run` calls it; call it
  yourself only in a program that does not use `run`. Later calls do nothing. `LOG_ENV_VAR` is the
  name of that environment variable. When it is unset, `DEFAULT_LOG_FILTER` applies: `info` and
  above, except for wgpu-hal's details about the GPU, the Vulkan loader's messages, the error
  that winit's client-side decorations log when no desktop portal answers, and the spans of the
  D-Bus library through which screen readers are served on Linux
  (`docs/adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md`). With the `SLIME_TRACE` environment variable
  (`TRACE_ENV_VAR`) naming a file, it also writes there a trace of every span of every thread,
  whatever `SLIME_LOG` keeps, in the Chrome Trace Event format that Perfetto and `chrome://tracing`
  open (`docs/adr/0104-the-build-ci-and-measurements.md`): the phases of each frame and each
  submission to the GPU, not yet the renderer's passes, and, on a track of its own, each interval
  from a person's input to the present of the image after it, `input to present`, which
  `scripts/frame-pacing.py` reads (`docs/adr/0189-first-measures-of-time.md`).
- `since_start()`: the time since the engine first saw the program, when `init_diagnostics` first
  ran, which `run` calls first; a windowed run logs when it presents its first image, at that time,
  as a start is measured (`docs/adr/0189-first-measures-of-time.md`).
- `error_chain(&error)`: an error's message followed by the message of each of its causes
  (`error: cause: cause of cause`), the line `run` logs for a failed run. A program that does not
  use `run`, as the `offscreen` example, logs its errors with it.
- The `development` feature: a run whose environment gives a token (`slime_channel::TOKEN_ENV_VAR`)
  listens at a socket or a pipe of the user's own (`uwui-agent-channel`), writes where on its standard
  output, and answers, in each frame, after the game's own commands, the requests of the tools that
  connect with the token, so that its image shows what they change: its state, the host's controls, its
  world read and changed through reflection, keys put down and let go, its window's image or the
  part of it that one of its views draws, copied after the frame is drawn and before it is shown,
  its views' settings read and changed, its reports read, the entity at a pixel of a view picked,
  and the interface's family, which `uwui` answers with its feature `agents`, its captures cut
  from the window's image, which draws `TargetId::MAIN`
  (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`),
  through the presentation's `views`, `view_settings`,
  `set_view_settings`, `reports`, `pick` and `ui`,
  the last lines of its log (`slime_channel::MAX_LOG_LINES`), which only such a run keeps, and its
  run saved to a file and loaded from one, by the simulation's `save` and `load`, and an editor's
  requests, by its `edit` (`Editing`); a page of an editor's journal that waits, by its `wait`,
  and a wait on the interface's elements, by uwui's `agents::Waits`, each held without running
  frames and answered in the frame that brings what it waits for. At the end of each frame, it tells the tools subscribed to
  `play/time` how game time stands, when it changed in the frame or a subscription started, whose
  first value it is
  (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
  Without a token, it listens only where the person turned it on
  (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`):
  as the program starts, by `UWUI_AGENTS=listen` (`slime_channel::AGENTS_ENV_VAR`), or while it
  runs, by `Context::listen_for_agents`, which a command of the program calls, as the editor's
  `file.listen_for_agents`. An agent without the token or the person's grant then waits while the
  run asks the person, one at a time, on the presentation's interface
  (`uwui::agents::consent::Prompt`), and the mark names each agent attached
  (`uwui::agents::consent::Mark`), both held by uwui's `Person`, the tool
  that drives the program for the person aside (`docs/adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md`);
  the run gives the person's answers to the listener, asks the system for the person's attention
  as a prompt opens, and keeps the grants in `<program>/agent-grants.kdl` of the user's state
  directory. The prompt and the mark are drawn over the window's image once the captures of the
  frame read it, so that no agent sees them
  (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).
  While the prompt shows, an agent's keys (`play/press`), its edits of a level or a world, its
  actions, its captures and its minimizing of the
  window are refused. A run without a window asks no one; in a windowed one, a grant lets its agent
  in only once the presentation's interface shows the mark, and a hello that comes before waits for
  the person. An agent's key let go (`play/release`) is taken still, so that no key stays held.
  Each request asks a level, and one past its session's is refused; a session that the person
  lowers, or that ends, lets go its keys, its steps not run and its edits that wait
  (`docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md`).
  What the person takes away from an agent, its right to act or its place, the run tells its
  simulation too (`Editing::limit_agent`), as an editor passes it on to the game that it plays,
  which takes it by `play/limit_agent` from the tool that drives it for the person alone
  (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
  The log says what an agent changed in the world, in an editor or on the interface, with the
  agent's name and session, never the values or the text that it gave; it says nothing of the keys
  that an agent puts down, nor of what it does to the run. `Context::author` gives the author of an
  action of the interface from its origin
  (`docs/adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md`). The
  `slime-channel` crate holds the protocol and its limits; `tests/channel.rs` drives a headless run through it.
- The `accessibility` feature: a windowed run gives screen readers its window's tree, whole when a
  screen reader asks for it and what changed after each frame from then on, and gives the
  interface what they ask of it. `uwui-accesskit` translates the interface's meaning on the
  window's target and does what a screen reader asks
  (`docs/adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md`);
  `src/accessibility.rs` is the window's side: its node, named by its title and of its size, made
  only when an update holds it, and `slime-platform`'s events and updates.

Engine code and games log through the `tracing` macros. The conventions for errors, log levels and
assertions are in `docs/adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md`; why the engine owns the main
loop is in `docs/adr/0010-main-loop-ownership.md`. With
`SLIME_LOG=slime_app=trace,slime_sim=trace,slime_gfx=trace`, each frame's profiling spans are logged
with the time spent in them: `frame`, containing `fixed_step`, `update`, `commands`, `transforms`,
and with a window `presentation_update`, `extract`, `acquire` (waiting for the window's image), `render` (with `submit`, recorded by
`slime-gfx`) and `present`. Each line is written to standard error when its span closes, while the
enclosing span is still open, so a span's time includes writing the lines of the spans it contains;
with `slime_gfx=trace`, the renderer's `RenderStats::cpu_time` likewise includes the `submit` lines
of its submissions. Take timing baselines with `SLIME_LOG` unset, and use the span lines, or a trace
(`SLIME_TRACE`), which writes no line, for where the time goes. A bare `SLIME_LOG=trace` logs them
too, but also turns on the trace logs of wgpu and of its shader compiler, among them a line for each
command of each draw, written while a pass is encoded: they flood standard error, and the time spent
writing them counts in the spans. In GPU capture tools such as RenderDoc, the render passes that
draw the window's image of each frame, and their command buffers, are named `window, frame <index>`,
the index of the `frame` span; the image itself keeps the name the graphics API gives it.

## How the bridge draws

uwui draws with the graphics interface of each system itself, on a device of that interface that its
host lends, where the engine's device is wgpu's. So, until the engine draws with Vulkan and Direct3D
12 itself (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`), the bridge
draws uwui with wgpu, from what `uwui-render` opens to it alone, its module `parts`: the shader, the
bytes that the shader reads, the draws that they take, and the atlas of the glyphs. The bridge adds
what is wgpu's:

- `src/drawing.rs`, `InterfaceRenderer`: each call opens `slime-gfx`'s guarded door (`Gpu::with_wgpu`),
  the only code outside the engine's tests that does, records into an encoder of its own, which the door
  submits, and has the device checked once after;
- `src/drawing/canvas.rs`: a canvas drawn in one pass, its items in the *store*, a storage buffer where
  the device lets both stages of a pipeline read one, else a texture of `Rgba32Uint`, as on WebGL2 and
  OpenGL ES (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`);
- `src/drawing/lists.rs`: a display list, through that canvas, its atlas's pages textures of wgpu's,
  written through its queue;
- `src/drawing/gpu.rs`: the error scopes in which they check what they create. Memory that runs out, a
  shader or a pipeline refused come back as `GfxError`s; the pipeline refused leaves the one before.

They set no callback nor handler on the device, poll nothing, and keep neither the device, its queue nor
a view of a target from one draw to the next. On a lost device, wgpu makes invalid objects without a
word: they use none of its helpers that panic then (`create_buffer_init`, `poll`), draw nothing, and
leave the loss for the door to tell.

`tests/canvas_wgpu.rs` and `tests/drawing_wgpu.rs` hold them to the tests that `uwui-render` runs on
each graphics interface, the same files, and to the same images of reference, on a bare device that
`tests/common/bare_wgpu.rs` opens, beside what is wgpu's alone: a shader refused, a device lost without a
word, items read from a texture. `UWUI_RENDER_LIMITS=webgl2` opens that device at WebGL2's limits, which
give no storage buffer, and `scripts/check.sh` runs them both ways on lavapipe. `scripts/check.sh gles`
runs them on Mesa's OpenGL ES 3.0 on the processor, with the feature `gles`, off by default and turned on
by nothing else, and compares the images of both backends
(`docs/adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md`): two tests say there
that they are skipped, the pass's time, which OpenGL ES does not give, and an sRGB target, which it cannot
draw into.

## Dependencies

- `ctrlc`: handles termination signals.
- `nu-ansi-term`, on Windows only: turns on the colors of the log in the console.
- `rustix`, on Linux only, and `windows-sys`, on Windows only: the host's clock, which counts a
  suspend, and the clock beside it that stops during one, by which the run measures the time
  spent suspended (`CLOCK_BOOTTIME` and `CLOCK_MONOTONIC`; the performance counter and the
  unbiased interrupt time, three calls in `unsafe`, ADR-0251).
- `slime-gfx`: the GPU and the window's surface, for windowed runs; with its `wgpu` feature, the
  guarded door through which `InterfaceRenderer` draws, and wgpu's types by their names (ADR-0244).
- `slime-platform`: the window and its events, for windowed runs.
- `slime-sim`: the simulation's host, which a run drives, and what a game names of it.
- `slime-world`: the game's world, which the presentation reads and the development channel changes.
- `slime-reflect`: the settings and the reports of a presentation, described to the tools that
  read and change them; the world depends on it in every build.
- `uwui`: the interface that a presentation gives, which the run connects to the window and
  the development channel reads and acts on; it needs no window nor GPU.
- `uwui-render`: uwui's canvas and its display lists' atlas of glyphs, which `InterfaceRenderer` draws;
  with its feature `parts`, which no other crate turns on. Every program built on `slime-app` compiles
  it.
- `slime-channel`, `slime-serialize` and `slime-files`, with the `development` feature only: the
  development channel, the documents through which it reads and writes values as text, and the
  user's state directory, where the person's grants to agents are kept.
- `uwui-accesskit`, with the `accessibility` feature only: the interface's meaning translated into
  the tree that screen readers read, and `accesskit` re-exported, through which it makes the
  window's node; `slime-platform`'s feature of the same name holds AccessKit's adapter.
- `thiserror`: derives `RunError`'s `Display` and `Error` implementations.
- `tracing`: the logging macros and profiling spans.
- `tracing-subscriber`: the subscriber that formats, filters and writes log events, including the
  records that dependencies such as wgpu emit through the `log` crate (feature `tracing-log`).

## Must not

- Use the windowing library directly, nor wgpu but in the bridge (`src/drawing.rs` and `src/drawing/`),
  through `slime-gfx`'s door: windows and input go through `slime-platform`, the GPU through
  `slime-gfx`.
- Touch the windowing system or the GPU when it runs headless.
