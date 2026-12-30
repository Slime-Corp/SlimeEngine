//! The lifecycle of a windowed run, checked in a Wayland compositor: what the presentation sees in
//! its `start`, the order of the calls of the simulation and of the presentation, the stop
//! conditions, the frame schedule after a burst of redraws, the time each frame represents, the
//! profiling spans of each frame, the memory of a run whose frames draw nothing, a run whose GPU
//! cannot open, a window larger than the GPU can draw into, a GPU device lost in the middle of a
//! frame, replaced by a new one, lost again at every frame or soon after each new device until the
//! run gives up, lost in the order a driver reports it, the device invalid before its loss is
//! recorded, lost again while the presentation creates its objects anew, or lost where the
//! presentation's own call finds it and stops the run with it, a presentation that stops the run
//! with an error or panics after drawing, the window's surface given up and made again, given up
//! at every frame until the run stops, or given up as the run ends, and a window resized during
//! the run, alone or while another thread submits work to the GPU, as threads that load a scene
//! do.
//! `scripts/check.sh` runs it in a headless Yuna with lavapipe whose output refreshes at 240 Hz,
//! since on Wayland the redraws that the presentation asks for wait for the compositor's signal,
//! which then comes every 4.2 ms, and the burst of redraws must run frames ahead of their schedule
//! (`docs/adr/0187-a-hidden-window-at-rest.md`); then it runs it again in a second one, whose
//! windows float at the size that they ask, for the resizes and the window larger than the GPU can
//! draw into: there the test turns the output's scale from 1 to 2 through Yuna's command
//! interface, `yuna msg`, once the window has opened, which doubles the window in pixels, past the
//! largest window (ADR-0024, ADR-0321); then once more in a third one, whose seat takes a person's
//! keys, typed into a window that shows few images a second, each read by the step that it falls in
//! (ADR-0364). It is not
//! in the default run of `cargo test` (`test = false` in Cargo.toml), since it needs a compositor,
//! and it has no harness, since the windowing library needs the main thread.
//!
//! A process can run one windowed game, so each scenario runs in a child process: this
//! program runs itself again with `SLIME_APP_TEST_SCENARIO` set, and checks what the child prints.
//!
//! Linux only, and compiled out elsewhere (ADR-0015): the check needs a Wayland compositor, and
//! `main` does nothing on other platforms. On Windows, the windowed lifecycle is checked by hand
//! on a hosted machine (ADR-0363), with the `window` and `scene` examples.

#[cfg(target_os = "linux")]
mod common;

fn main() {
    #[cfg(target_os = "linux")]
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::os::unix::net::UnixStream;
    use std::process::{Command, Output, Stdio};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::{self, JoinHandle};
    use std::time::Instant;

    use slime_app::{
        Action, AppConfig, AppError, Context, Controls, Presentation, RunError, Simulation,
        SimulationContext, StepContext,
    };
    use slime_color::LinearColor;
    use slime_gfx::{RenderPassDescriptor, RenderTarget, TextureFormat};
    use slime_platform::{Event, KeyCode, PlatformError, WindowConfig};
    use slime_world::World;

    const SCENARIO_ENV: &str = "SLIME_APP_TEST_SCENARIO";
    const SCENARIOS: [&str; 20] = [
        "calls",
        "spans",
        "start-error",
        "exit-in-start",
        "draws-nothing",
        "no-gpu",
        "device-lost",
        "device-restored",
        "lost-again",
        "lost-soon-after-each-restore",
        "lost-unrecorded",
        "lost-in-gpu-restored",
        "loss-returned-by-render",
        "error-in-render",
        "panic-in-render",
        "panic-in-update",
        "rests",
        "surface-lost",
        "surface-lost-again",
        "surface-lost-at-exit",
    ];
    /// When this variable is set, the program runs `RESCALED_SCENARIOS` instead of `SCENARIOS`, as
    /// `scripts/check.sh` does in a `yuna --headless --agent-seat --floating`, whose windows keep
    /// the size that they ask: once the child's window opens, the test turns the output's scale
    /// from 1 to 2 through `yuna msg`, whose socket lies beside `WAYLAND_DISPLAY`'s. Elsewhere,
    /// nothing resizes a window once it exists.
    const RESCALED_ENV: &str = "SLIME_APP_TEST_RESCALED";
    const RESCALED_SCENARIOS: [&str; 3] = ["resized", "resized-while-submitting", "oversize"];
    /// When this variable is set, the program runs the `typed` scenario instead of `SCENARIOS`: the
    /// socket of `scripts/compositor-input.py`, which types for the test on the compositor's seat.
    const INPUT_ENV: &str = "SLIME_COMPOSITOR_INPUT";
    const TYPED_SCENARIOS: [&str; 1] = ["typed"];
    /// The key of the `typed` scenario, `a`, as the game's action; how many are typed, each this
    /// long after the last, which is no share of a frame's time: they fall all over the frames.
    const TYPED: Action = Action::new("typed");
    const KEYS_TYPED: u32 = 12;
    const KEYS_APART: std::time::Duration = std::time::Duration::from_millis(170);
    /// The images a second of the `typed` scenario, each holding several of its steps.
    const TYPED_FRAME_RATE: u32 = 4;
    const TYPED_STEP: std::time::Duration = std::time::Duration::from_millis(50);
    /// Frames drawn at the window's new size before a rescaled scenario's child ends its run.
    const RESCALED_FRAMES: u32 = 10;
    /// The most frames a rescaled scenario's child draws: past them, the new scale never came.
    const RESCALED_FRAME_LIMIT: u64 = 1_200;
    /// The frame in whose `render` the `device-lost`, `device-restored`, `lost-in-gpu-restored` and
    /// `loss-returned-by-render` scenarios lose the GPU device and the `lost-unrecorded` scenario
    /// makes it invalid, from which the `lost-again` scenario loses it at every frame and the
    /// `lost-soon-after-each-restore` scenario at every other frame, and in which the
    /// `error-in-render` scenario stops the run with an error, the `panic-in-render` scenario
    /// panics, and in whose `update` the `panic-in-update` scenario panics.
    const STOP_FRAME: u64 = 5;

    /// Frames of the `calls` and `spans` scenarios, and those in which the presentation asks for an
    /// extra redraw.
    const FRAME_LIMIT: u64 = 50;
    const STORM: std::ops::Range<u64> = 10..40;

    /// How far the time a frame represents can be from the time the simulation measures between
    /// its updates. The two measurements are a few microseconds apart, more when the process is
    /// preempted between them; a frame whose time did not come from the clock would be off by
    /// several milliseconds during the storm, where frames come less than 10 ms apart.
    const DELTA_TOLERANCE_MICROS: u64 = 5_000;

    /// Frames of the `draws-nothing` scenario, whose memory is measured once the run has settled,
    /// after `SETTLED` frames, then at its last frame. Presenting images that nothing drew into
    /// once made a run grow by about 173 KiB per frame: 121 320 KiB between the two measurements
    /// on 2026-10-13, against none with the fix (`SurfaceFrame::present`). The test fails beyond
    /// a quarter of that growth.
    const UNDRAWN_FRAMES: u64 = 1000;
    const SETTLED: u64 = 300;
    const MAX_GROWTH_KIB: u64 = 30_000;

    /// The frame after which the `rests` scenario runs its frames on demand, until another thread
    /// wakes it `REST` later; the frame that it wakes sets them on their schedule again.
    const REST_FRAME: u64 = 3;
    const REST: std::time::Duration = std::time::Duration::from_secs(1);
    /// The most time that the frame ending the rest may represent: the time since the wake, not
    /// the rest, which would be cut to `AppConfig::max_frame_delta`, 250 ms.
    const MAX_DELTA_AFTER_REST_MICROS: u64 = 50_000;

    /// The simulation's half: prints its calls, with the time of each frame.
    struct Rules {
        scenario: &'static str,
        /// When `start` returned, which the times of the frames count from.
        start: Option<Instant>,
        /// The keys that the steps of the `typed` scenario read.
        typed: u32,
    }

    impl Simulation for Rules {
        fn start(
            &mut self,
            _ctx: &mut SimulationContext<'_>,
            _world: &mut World,
        ) -> Result<(), AppError> {
            println!("call start");
            self.start = Some(Instant::now());
            Ok(())
        }

        fn fixed_step(&mut self, ctx: &mut StepContext<'_>, _world: &mut World) {
            println!("call fixed_step");
            if ctx.input().pressed(TYPED) {
                println!("typed");
                self.typed += 1;
                if self.typed == KEYS_TYPED {
                    ctx.request_exit();
                }
            }
        }

        fn update(&mut self, ctx: &mut SimulationContext<'_>, _world: &World) {
            let now = Instant::now();
            let start = self.start.expect("start returned before the first frame");
            let frame = ctx.time().real();
            println!(
                "call update {} t={} delta={}",
                frame.index(),
                (now - start).as_micros(),
                frame.delta().as_micros()
            );
            if self.scenario == "draws-nothing"
                && [SETTLED, UNDRAWN_FRAMES - 1].contains(&frame.index())
            {
                println!("memory {} {}", frame.index(), resident_kib());
            }
            if self.scenario == "panic-in-update" && frame.index() == STOP_FRAME {
                panic!("the hero fell through the floor");
            }
        }

        fn stop(&mut self, ctx: &mut SimulationContext<'_>, _world: &mut World) {
            println!("call stop exit_requested={}", ctx.exit_requested());
        }
    }

    /// The presentation's half: prints its calls, and draws, loses the device, fails or panics
    /// where the scenario says.
    struct Recorder {
        scenario: &'static str,
        /// How many times `gpu_restored` was called.
        restored: u32,
        /// In `resized-while-submitting`, the thread that submits work to the GPU while the run
        /// goes on, as threads that load a scene do, and what stops it.
        submitter: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
        /// In the scenarios whose sizes `render` prints, an interface without roots, whose
        /// target's size the run gives.
        ui: Option<uwui::tree::Ui>,
        /// In the rescaled scenarios, the window's size at the first frame, and the frames drawn
        /// since it changed.
        first_size: Option<[u32; 2]>,
        frames_resized: u32,
    }

    impl Presentation for Recorder {
        fn restores_lost_device(&self) -> bool {
            matches!(
                self.scenario,
                "device-restored"
                    | "lost-again"
                    | "lost-unrecorded"
                    | "lost-in-gpu-restored"
                    | "loss-returned-by-render"
                    | "lost-soon-after-each-restore"
            )
        }

        fn ui(&mut self) -> Option<&mut uwui::tree::Ui> {
            self.ui.as_mut()
        }

        fn start(&mut self, ctx: &mut Context, _world: &World) -> Result<(), AppError> {
            println!(
                "call presentation_start window={} gpu={} format={:?}",
                ctx.window().is_some(),
                ctx.gpu().is_some(),
                ctx.surface_format()
            );
            match self.scenario {
                "start-error" => return Err("no save file".into()),
                "exit-in-start" => ctx.request_exit(),
                "resized-while-submitting" => {
                    let gpu = ctx.gpu().expect("windowed run").clone();
                    let stop = Arc::new(AtomicBool::new(false));
                    let submitting = Arc::clone(&stop);
                    let thread = thread::spawn(move || {
                        let target = gpu
                            .create_render_target("submitted", 4, 4, TextureFormat::Rgba8Unorm)
                            .expect("the GPU has memory for it");
                        let pass = RenderPassDescriptor {
                            target: &target,
                            clear: Some(LinearColor::BLACK),
                            depth: None,
                            timer: None,
                            resolve: None,
                        };
                        // Submissions back to back, as the uploads of a load come, and a wait now
                        // and then, so that they do not pile up.
                        for count in 0.. {
                            if submitting.load(Ordering::Relaxed) {
                                break;
                            }
                            gpu.render(&pass, |_| {});
                            if count % 64 == 0 {
                                gpu.wait_idle().expect("the device is not lost");
                            }
                        }
                    });
                    self.submitter = Some((stop, thread));
                }
                _ => {}
            }
            Ok(())
        }

        fn on_event(&mut self, _ctx: &mut Context, event: &Event) -> bool {
            let name = format!("{event:?}");
            let name = name
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("");
            println!("call event {name}");
            false
        }

        fn update(&mut self, ctx: &mut Context, _world: &World) {
            println!("call presentation_update {}", ctx.time().real().index());
        }

        fn extract(&mut self, ctx: &mut Context, _world: &World) {
            let index = ctx.time().real().index();
            println!("call extract {index}");
            if STORM.contains(&index) {
                ctx.window().expect("windowed run").request_redraw();
            }
            if self.scenario == "rests" && index == REST_FRAME {
                ctx.set_on_demand(true);
                let waker = ctx.waker();
                thread::spawn(move || {
                    thread::sleep(REST);
                    waker.wake();
                });
            }
            if self.scenario == "rests" && index == REST_FRAME + 1 {
                ctx.set_on_demand(false);
            }
            if self.scenario == "lost-unrecorded" && index == STOP_FRAME + 1 {
                // What wgpu's report of the loss does, a frame after the device became invalid,
                // before the frame acquires the window's image.
                ctx.gpu().expect("windowed run").lose();
            }
        }

        fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
            let index = ctx.time().real().index();
            // In `draws-nothing`, the image is presented without anything drawn into it, as with
            // the default `render`.
            if self.scenario != "draws-nothing" {
                let grey = LinearColor::rgb(0.2, 0.2, 0.2);
                let pass = RenderPassDescriptor {
                    target,
                    clear: Some(grey),
                    depth: None,
                    timer: None,
                    resolve: None,
                };
                let gpu = ctx.gpu().expect("windowed run");
                let lost_here = match self.scenario {
                    "device-lost" | "device-restored" | "lost-in-gpu-restored" => {
                        index == STOP_FRAME
                    }
                    "lost-again" => index >= STOP_FRAME,
                    "lost-soon-after-each-restore" => {
                        index >= STOP_FRAME && (index - STOP_FRAME).is_multiple_of(2)
                    }
                    _ => false,
                };
                if lost_here {
                    // A loss between acquiring the window's image and presenting it, which the
                    // frame's own submission would find, as a driver reset would.
                    gpu.lose();
                }
                // The presentation's own call finds the loss, and stops the run with it.
                let mut failed = None;
                if self.scenario == "loss-returned-by-render" && index == STOP_FRAME {
                    gpu.lose();
                    failed = gpu
                        .create_render_target("lost", 4, 4, TextureFormat::Rgba8Unorm)
                        .err();
                }
                gpu.render(&pass, |_pass| {});
                if self.scenario == "lost-unrecorded" && index == STOP_FRAME {
                    // As a driver reset comes: wgpu holds the device invalid before it tells the
                    // engine, here at the next frame's extraction, so that the engine presents the
                    // image to a device it does not know is lost: a clone of the device taken
                    // out of the door, which the engine's tests alone do, destroyed outside it.
                    let device = gpu
                        .with_wgpu("lost behind the engine's back", |loan| loan.device.clone())
                        .expect("the device is not lost yet");
                    device.destroy();
                }
                if let Some(error) = failed {
                    ctx.exit_with_error(error);
                }
            }
            if matches!(
                self.scenario,
                "oversize" | "resized" | "resized-while-submitting"
            ) {
                let window = ctx.window().expect("windowed run").inner_size();
                println!(
                    "image {} {} window {} {}",
                    target.width(),
                    target.height(),
                    window.width,
                    window.height
                );
                // What the run gave the interface: the images' size, at the window's scale.
                if let Some(size) = self
                    .ui
                    .as_ref()
                    .and_then(|ui| ui.target_size(uwui::host::TargetId::MAIN))
                {
                    let [width, height] = size.pixels();
                    println!("target {width} {height} scale {}", size.scale());
                }
                // Once the new scale has resized the window, a few frames at its new size, then
                // the end of the run.
                let size = [window.width, window.height];
                if *self.first_size.get_or_insert(size) != size {
                    self.frames_resized += 1;
                    if self.frames_resized == RESCALED_FRAMES {
                        ctx.request_exit();
                    }
                }
            }
            println!("call render {index}");
            // The window's surface given up at the end of the frame, once, at every frame, or as
            // the run ends.
            let surface_lost = match self.scenario {
                "surface-lost" | "surface-lost-at-exit" => index == STOP_FRAME,
                "surface-lost-again" => index >= STOP_FRAME,
                _ => false,
            };
            if surface_lost {
                ctx.lose_surface();
            }
            if self.scenario == "surface-lost-at-exit" && index == STOP_FRAME {
                ctx.request_exit();
            }
            if self.scenario == "error-in-render" && index == STOP_FRAME {
                ctx.exit_with_error("the frame failed");
            }
            if self.scenario == "panic-in-render" && index == STOP_FRAME {
                panic!("the frame cannot be drawn");
            }
        }

        fn gpu_lost(&mut self, ctx: &mut Context) {
            println!(
                "call gpu_lost lost={}",
                ctx.gpu().is_some_and(|gpu| gpu.check().is_err())
            );
        }

        fn gpu_restored(&mut self, ctx: &mut Context, _world: &World) -> Result<(), AppError> {
            let gpu = ctx.gpu().expect("a new device");
            println!(
                "call gpu_restored gpu={} format={:?}",
                gpu.check().is_ok(),
                ctx.surface_format()
            );
            self.restored += 1;
            if self.scenario == "lost-in-gpu-restored" && self.restored == 1 {
                // Lost again while the presentation creates its objects anew, which returns the
                // loss its creation finds.
                gpu.lose();
                gpu.create_render_target("restored", 4, 4, TextureFormat::Rgba8Unorm)?;
            }
            Ok(())
        }

        fn stop(&mut self, ctx: &mut Context) {
            println!(
                "call presentation_stop exit_requested={}",
                ctx.exit_requested()
            );
            if let Some((stop, thread)) = self.submitter.take() {
                stop.store(true, Ordering::Relaxed);
                thread.join().expect("the submitting thread does not panic");
            }
        }
    }

    fn config(scenario: &str) -> AppConfig {
        let mut config = AppConfig {
            window: Some(WindowConfig {
                title: "windowed lifecycle".to_owned(),
                width: 320,
                height: 240,
            }),
            frame_limit: Some(FRAME_LIMIT),
            ..AppConfig::default()
        };
        match scenario {
            "draws-nothing" => {
                // Frames as fast as they come, so that many of them take a few seconds.
                config.frame_limit = Some(UNDRAWN_FRAMES);
                config.max_frame_rate = 1000;
            }
            "device-restored"
            | "lost-again"
            | "lost-unrecorded"
            | "lost-in-gpu-restored"
            | "loss-returned-by-render" => {
                config.frame_limit = Some(STOP_FRAME + 10);
            }
            "lost-soon-after-each-restore" => {
                config.frame_limit = Some(STOP_FRAME + 30);
            }
            "rests" => config.frame_limit = Some(REST_FRAME + 10),
            "typed" => {
                config.controls = Controls::new().button(TYPED, KeyCode::KeyA);
                config.max_frame_rate = TYPED_FRAME_RATE;
                config.host.fixed_step = TYPED_STEP;
                // Half a minute, if the keys never come.
                config.frame_limit = Some(120);
            }
            "surface-lost" | "surface-lost-again" | "surface-lost-at-exit" => {
                config.frame_limit = Some(STOP_FRAME + 10);
            }
            "resized" | "resized-while-submitting" => {
                config.frame_limit = Some(RESCALED_FRAME_LIMIT);
            }
            "oversize" => {
                // More than half as wide as the largest image the device accepts (LARGEST_IMAGE),
                // which the output's scale of 2 then doubles past it, no window being as wide;
                // low, so that its images stay small for lavapipe.
                config.window = Some(WindowConfig {
                    title: "windowed lifecycle".to_owned(),
                    width: LARGEST_IMAGE / 2 + 500,
                    height: 64,
                });
                config.frame_limit = Some(RESCALED_FRAME_LIMIT);
            }
            _ => {}
        }
        config
    }

    /// The memory the process occupies, in KiB (`VmRSS`).
    fn resident_kib() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .expect("the process's status")
            .lines()
            .find_map(|line| line.strip_prefix("VmRSS:"))
            .and_then(|value| value.trim().strip_suffix(" kB"))
            .and_then(|value| value.parse().ok())
            .expect("VmRSS, in kB")
    }

    pub fn main() {
        if let Some(scenario) = std::env::var_os(SCENARIO_ENV) {
            let scenario = scenario.to_str().expect("scenario name");
            let scenario = SCENARIOS
                .into_iter()
                .chain(RESCALED_SCENARIOS)
                .chain(TYPED_SCENARIOS)
                .find(|name| *name == scenario)
                .expect("known scenario");
            return child(scenario);
        }

        let scenarios = if std::env::var_os(RESCALED_ENV).is_some() {
            &RESCALED_SCENARIOS[..]
        } else if std::env::var_os(INPUT_ENV).is_some() {
            &TYPED_SCENARIOS[..]
        } else {
            &SCENARIOS[..]
        };
        for &scenario in scenarios {
            let mut command = Command::new(std::env::current_exe().expect("test binary path"));
            command
                .env(SCENARIO_ENV, scenario)
                .env_remove(slime_app::LOG_ENV_VAR);
            if scenario == "resized-while-submitting" {
                // A configuration that fails is logged, and the surface created again: the run goes
                // on, and only the log tells.
                command.env(slime_app::LOG_ENV_VAR, "warn");
            }
            if scenario == "no-gpu" {
                // A graphics API this build does not have: no adapter at all, whatever the drivers.
                command.env("WGPU_BACKEND", "gl");
            }
            let output = if RESCALED_SCENARIOS.contains(&scenario) {
                run_rescaled(&mut command, scenario)
            } else if scenario == "typed" {
                run_typed(&mut command)
            } else {
                command.output().expect("child test process runs")
            };
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            if let Some(message) = match scenario {
                "panic-in-render" => Some(("render", "the frame cannot be drawn")),
                "panic-in-update" => Some(("update", "the hero fell through the floor")),
                _ => None,
            } {
                check_panicked(output.status, &stdout, &stderr, message);
                println!("scenario {scenario} ... ok");
                continue;
            }
            assert!(
                output.status.success(),
                "scenario {scenario}: the child failed: {}\n{stdout}\n{stderr}",
                output.status
            );
            let lines: Vec<&str> = stdout.lines().collect();
            match scenario {
                "calls" => check_calls(&lines),
                "spans" => check_spans(&lines),
                "start-error" => check_start_error(&lines),
                "exit-in-start" => check_exit_in_start(&lines),
                "draws-nothing" => check_draws_nothing(&lines),
                "no-gpu" => check_no_gpu(&lines),
                "oversize" => check_oversize(&lines),
                "device-lost" => check_device_lost(&lines),
                "device-restored" => check_device_restored(&lines),
                "lost-again" | "lost-soon-after-each-restore" => check_lost_again(&lines),
                "lost-unrecorded" | "loss-returned-by-render" => check_device_restored(&lines),
                "lost-in-gpu-restored" => check_lost_in_gpu_restored(&lines),
                "error-in-render" => check_error_in_render(&lines),
                "rests" => check_rests(&lines),
                "typed" => check_typed(&lines),
                "surface-lost" => check_surface_lost(&lines),
                "surface-lost-again" => check_surface_lost_again(&lines),
                "surface-lost-at-exit" => check_surface_lost_at_exit(&lines),
                "resized" => check_resized(&lines),
                "resized-while-submitting" => {
                    check_resized(&lines);
                    assert!(
                        !stderr.contains("cannot be configured"),
                        "the surface is configured while another thread submits: {stderr}"
                    );
                }
                _ => unreachable!(),
            }
            println!("scenario {scenario} ... ok");
        }
        println!("test windowed_lifecycle ... ok");
    }

    /// Runs a rescaled scenario's child: the output at scale 1 when the child starts,
    /// then, once its window opens, at scale 2, through `yuna msg`; the window, which keeps its
    /// logical size, doubles in pixels, and the child ends its run a few frames after. The child
    /// is ended, and its output kept for the failure's message, if `yuna msg` fails.
    fn run_rescaled(command: &mut Command, scenario: &str) -> Output {
        set_scale(1.0);
        let (mut child, opened) = open(command);
        let rescaled = opened.and_then(|_| {
            yuna_msg(&[
                "request",
                &format!(
                    r#"{{"kind":"configure_output","output":{},"scale":2}}"#,
                    first_output()?
                ),
            ])
        });
        let mut child = child.0.take().expect("the child is held");
        if rescaled.is_err() {
            let _ = child.kill();
        }
        let output = child.wait_with_output().expect("the child ends");
        if let Err(error) = rescaled {
            panic!(
                "scenario {scenario}: Yuna did not change the output's scale: {error}\nthe child: {}\n{}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        output
    }

    /// Starts the child, and waits for its window: the child, and why no window came if none did.
    fn open(command: &mut Command) -> (KillOnDrop, Result<String, String>) {
        let child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("child test process runs");
        let pid = child.id().to_string();
        let child = KillOnDrop(Some(child));
        let opened = yuna_msg(&["wait-window", "--pid", &pid, "--timeout", "30"]);
        (child, opened)
    }

    /// Runs the `typed` scenario's child, typing its keys into its window as a person would, the
    /// window that opened last holding the seat's keyboard.
    fn run_typed(command: &mut Command) -> Output {
        let (mut child, opened) = open(command);
        opened.expect("the window opens");
        for _ in 0..KEYS_TYPED {
            type_key();
            thread::sleep(KEYS_APART);
        }
        let child = child.0.take().expect("the child is held");
        child.wait_with_output().expect("the child ends")
    }

    /// Puts the key `a` down and lets it go on the compositor's seat.
    fn type_key() {
        let socket = std::env::var_os(INPUT_ENV).expect("the input's socket");
        let mut stream = UnixStream::connect(socket).expect("the input's server");
        writeln!(stream, "key a").expect("the command is sent");
        let mut answer = String::new();
        BufReader::new(stream)
            .read_line(&mut answer)
            .expect("the input's server answers");
        assert_eq!(answer.trim(), "done");
    }

    /// The child, ended if the test panics before it waits for it.
    struct KillOnDrop(Option<std::process::Child>);

    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            if let Some(child) = &mut self.0 {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    /// Runs `yuna msg` with `arguments`, its socket found beside the environment's
    /// `WAYLAND_DISPLAY`: what it printed, or why it failed.
    fn yuna_msg(arguments: &[&str]) -> Result<String, String> {
        let output = Command::new("yuna")
            .arg("msg")
            .args(arguments)
            .env_remove("YUNA_SOCKET")
            .output()
            .map_err(|error| format!("`yuna msg` does not run, Yuna not on the PATH? {error}"))?;
        let printed = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() {
            Ok(printed)
        } else {
            Err(format!(
                "`yuna msg {}` ended with {}: {printed} {}",
                arguments.join(" "),
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }

    /// The id of Yuna's first output, from its first line, `output <id> <name>: ...`.
    fn first_output() -> Result<String, String> {
        let outputs = yuna_msg(&["outputs"])?;
        outputs
            .split_whitespace()
            .nth(1)
            .map(str::to_owned)
            .ok_or_else(|| format!("Yuna lists no output: {outputs:?}"))
    }

    /// Sets Yuna's first output to `scale`; panics if Yuna refuses.
    fn set_scale(scale: f64) {
        let output = first_output().unwrap_or_else(|error| panic!("{error}"));
        let request = format!(r#"{{"kind":"configure_output","output":{output},"scale":{scale}}}"#);
        if let Err(error) = yuna_msg(&["request", &request]) {
            panic!("Yuna did not set the output's scale to {scale}: {error}");
        }
    }

    /// Runs one scenario and prints its result; for `calls`, also tries a second windowed run.
    fn child(scenario: &'static str) {
        let mut rules = Rules {
            scenario,
            start: None,
            typed: 0,
        };
        let mut recorder = Recorder {
            scenario,
            restored: 0,
            submitter: None,
            first_size: None,
            frames_resized: 0,
            ui: RESCALED_SCENARIOS
                .contains(&scenario)
                .then(|| uwui::tree::Ui::new(uwui::text::Fonts::new())),
        };
        let result = if scenario == "spans" {
            // The event loop, and every frame with it, runs on this thread.
            let subscriber = crate::common::span_log(|line| println!("span {line}"));
            tracing::subscriber::with_default(subscriber, || {
                slime_app::run(&mut rules, &mut recorder, &config(scenario))
            })
        } else {
            slime_app::run(&mut rules, &mut recorder, &config(scenario))
        };
        match result {
            Ok(()) => println!("result Ok"),
            Err(RunError::Init(error)) => println!("result Init({error})"),
            Err(RunError::App(error)) => println!("result App({error})"),
            Err(error) => println!("result {error:?}"),
        }
        if scenario == "calls" {
            match slime_app::run(&mut rules, &mut recorder, &config(scenario)) {
                Err(RunError::Platform(PlatformError::SecondEventLoop)) => {
                    println!("second SecondEventLoop");
                }
                other => println!("second {other:?}"),
            }
        }
    }

    fn calls<'a>(lines: &[&'a str]) -> Vec<Vec<&'a str>> {
        lines
            .iter()
            .filter(|line| line.starts_with("call "))
            .map(|line| line.split_whitespace().skip(1).collect())
            .collect()
    }

    fn check_calls(lines: &[&str]) {
        let calls = calls(lines);
        assert_eq!(
            calls[0],
            ["start"],
            "the simulation starts first: {calls:?}"
        );
        let shown = &calls[1];
        assert_eq!(
            shown[..3],
            ["presentation_start", "window=true", "gpu=true"],
            "the presentation starts next, and sees the window and the GPU: {shown:?}"
        );
        assert!(
            shown[3].starts_with("format=Some("),
            "the presentation sees the surface format: {shown:?}"
        );
        assert_eq!(
            calls[calls.len() - 2..],
            [
                ["presentation_stop", "exit_requested=false"],
                ["stop", "exit_requested=false"]
            ],
            "the presentation stops, then the simulation, with no exit requested"
        );
        for once in ["start", "presentation_start", "presentation_stop", "stop"] {
            assert_eq!(
                calls.iter().filter(|call| call[0] == once).count(),
                1,
                "{once} once"
            );
        }

        // Within a frame: fixed steps, then the presentation's update, then the simulation's, then
        // the extraction, then the render of the same frame, with no event in between. Frames are
        // counted by their updates.
        let mut frames = 0;
        let mut times = Vec::new();
        let mut deltas = Vec::new();
        for (i, call) in calls.iter().enumerate() {
            match call[0] {
                "update" => {
                    assert_eq!(call[1], frames.to_string(), "frames are numbered in order");
                    assert_eq!(
                        calls[i - 1],
                        ["presentation_update", call[1]],
                        "the presentation's update of the same frame comes before"
                    );
                    frames += 1;
                    let micros = |field: &str, name: &str| -> u64 {
                        field
                            .strip_prefix(name)
                            .and_then(|value| value.parse().ok())
                            .unwrap_or_else(|| panic!("{name} in microseconds: {call:?}"))
                    };
                    times.push(micros(call[2], "t="));
                    deltas.push(micros(call[3], "delta="));
                    let next = calls.get(i + 1).map(|next| (next[0], next[1]));
                    assert_eq!(
                        next,
                        Some(("extract", call[1])),
                        "the extraction of the same frame follows an update"
                    );
                }
                "render" => {
                    let previous = &calls[i - 1];
                    assert_eq!(
                        (previous[0], previous[1]),
                        ("extract", call[1]),
                        "render follows the extraction of the same frame: {previous:?}"
                    );
                }
                _ => {}
            }
        }
        assert_eq!(frames, FRAME_LIMIT, "every frame runs an update");
        let extracted = calls.iter().filter(|call| call[0] == "extract").count();
        assert_eq!(
            u64::try_from(extracted).expect("count"),
            FRAME_LIMIT,
            "every frame runs an extraction"
        );
        let rendered = calls.iter().filter(|call| call[0] == "render").count();
        assert!(
            u64::try_from(rendered).expect("count") >= FRAME_LIMIT / 2,
            "most frames are drawn: {rendered}"
        );
        assert!(
            calls.iter().any(|call| call[0] == "event"),
            "the window reports events"
        );

        // The schedule paces the frames before the storm, the storm runs frames back to back, and the
        // first scheduled frame after the storm comes within one period, not after the storm's
        // worth of periods.
        let interval = |i: usize| (times[i] - times[i - 1]) / 1000;
        let storm_start = usize::try_from(STORM.start).expect("index");
        let storm_end = usize::try_from(STORM.end).expect("index");
        let paced = (2..storm_start).map(interval).sum::<u64>()
            / u64::try_from(storm_start - 2).expect("count");
        assert!(
            (8..40).contains(&paced),
            "frames before the storm are paced by the schedule: {paced} ms on average"
        );
        let stormy = (storm_start + 1..=storm_end).map(interval).sum::<u64>()
            / u64::try_from(storm_end - storm_start).expect("count");
        assert!(
            stormy < 10,
            "requested redraws run frames back to back: {stormy} ms on average"
        );
        let after = interval(storm_end + 1);
        assert!(
            after < 100,
            "the first scheduled frame after the storm comes within one period: {after} ms"
        );

        // Each frame represents the time since the previous one, which the engine measures just
        // before the frame's fixed steps, and the simulation here at the start of `update`: the two
        // agree up to what runs in between. The first frame counts from the end of the starts, so
        // it cannot represent more than what the simulation measured since the end of its own;
        // counting the opening of the window and the GPU as well would make it larger.
        assert!(
            deltas[0] <= times[0],
            "the first frame represents the time since the starts returned: {} µs, {} µs measured",
            deltas[0],
            times[0]
        );
        let max_delta = config("calls").host.max_frame_delta.as_micros();
        let max_delta = u64::try_from(max_delta).expect("microseconds");
        for i in 1..times.len() {
            let measured = (times[i] - times[i - 1]).min(max_delta);
            assert!(
                deltas[i].abs_diff(measured) <= DELTA_TOLERANCE_MICROS,
                "frame {i} represents the time since the previous frame: {} µs, {measured} µs \
                 measured",
                deltas[i]
            );
        }

        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        assert!(
            lines.contains(&"second SecondEventLoop"),
            "a second windowed run is refused: {lines:?}"
        );
    }

    /// Each frame is a `frame` span containing, in order, a `fixed_step` span per fixed step, a
    /// `presentation_update` span, an `update` span, a `commands` span, a `transforms` span, an
    /// `extract` span, an `acquire` span and, when the frame is drawn, a `render`
    /// span, which contains `submit`, and a `present` span. A span that ends too early is exited
    /// before the call it should contain, and a span moved out of `frame` loses `frame/` from its
    /// path. Nothing of the game runs in `acquire`, `submit` or `present`, so for these only the
    /// place is checked.
    fn check_spans(lines: &[&str]) {
        const FIXED_STEP: [&str; 3] = [
            "span enter frame/fixed_step",
            "call fixed_step",
            "span exit frame/fixed_step",
        ];
        const UPDATE_AND_ACQUIRE: [&str; 15] = [
            "span enter frame/presentation_update",
            "call presentation_update",
            "span exit frame/presentation_update",
            "span enter frame/update",
            "call update",
            "span exit frame/update",
            "span enter frame/commands",
            "span exit frame/commands",
            "span enter frame/transforms",
            "span exit frame/transforms",
            "span enter frame/extract",
            "call extract",
            "span exit frame/extract",
            "span enter frame/acquire",
            "span exit frame/acquire",
        ];
        const DRAWING: [&str; 7] = [
            "span enter frame/render",
            "span enter frame/render/submit",
            "span exit frame/render/submit",
            "call render",
            "span exit frame/render",
            "span enter frame/present",
            "span exit frame/present",
        ];
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");

        // The spans and the calls in the order they came, a call without its arguments:
        // `call update 3 t=…` becomes `call update`.
        let mut events = lines
            .iter()
            .filter(|line| line.starts_with("span ") || line.starts_with("call "))
            .map(|line| match line.match_indices(' ').nth(1) {
                Some((end, _)) if line.starts_with("call ") => &line[..end],
                _ => line,
            });
        let mut frames = 0;
        let mut drawn = 0;
        while let Some(event) = events.next() {
            if event.starts_with("call ") {
                // Between frames: the starts, an event, the stops.
                continue;
            }
            assert_eq!(
                event, "span enter frame",
                "spans are entered within frames only"
            );
            let frame: Vec<&str> = events
                .by_ref()
                .take_while(|event| *event != "span exit frame")
                .collect();
            let mut rest = &frame[..];
            while let Some(after) = rest.strip_prefix(&FIXED_STEP) {
                rest = after;
            }
            let rest = rest.strip_prefix(&UPDATE_AND_ACQUIRE).unwrap_or_else(|| {
                panic!("frame {frames}: the update, the extraction, then acquire: {frame:?}")
            });
            match rest {
                [] => {}
                drawing if drawing == DRAWING => drawn += 1,
                _ => panic!("frame {frames}: render with submit, then present: {frame:?}"),
            }
            frames += 1;
        }
        assert_eq!(frames, FRAME_LIMIT, "every frame is a span");
        assert!(drawn >= FRAME_LIMIT / 2, "most frames are drawn: {drawn}");
    }

    /// The presentation's `start` fails after the simulation's: no frame runs, nor either `stop`.
    fn check_start_error(lines: &[&str]) {
        let calls = calls(lines);
        let names: Vec<&str> = calls.iter().map(|call| call[0]).collect();
        assert_eq!(names, ["start", "presentation_start"], "{calls:?}");
        assert!(
            lines.contains(&"result Init(no save file)"),
            "the start error is returned: {lines:?}"
        );
    }

    fn check_exit_in_start(lines: &[&str]) {
        let calls = calls(lines);
        // The window's first events (its size) can still arrive before the loop stops.
        let names: Vec<&str> = calls
            .iter()
            .map(|call| call[0])
            .filter(|name| *name != "event")
            .collect();
        assert_eq!(
            names,
            ["start", "presentation_start", "presentation_stop", "stop"],
            "an exit requested in a start runs no frame: {calls:?}"
        );
        assert_eq!(calls.last().expect("stop")[1], "exit_requested=true");
        assert!(lines.contains(&"result Ok"), "{lines:?}");
    }

    fn check_draws_nothing(lines: &[&str]) {
        // wgpu's errors panic, so the run succeeds only if presenting undrawn images is valid.
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        let presented = calls(lines)
            .iter()
            .filter(|call| call[0] == "render")
            .count();
        assert!(
            u64::try_from(presented).expect("count") >= UNDRAWN_FRAMES / 2,
            "most frames are presented: {presented}"
        );
        let memory: Vec<u64> = lines
            .iter()
            .filter_map(|line| line.strip_prefix("memory "))
            .map(|line| {
                let kib = line.split_whitespace().nth(1).expect("memory in KiB");
                kib.parse().expect("memory in KiB")
            })
            .collect();
        let [settled, last] = memory[..] else {
            panic!("the memory is measured twice: {lines:?}");
        };
        let growth = last.saturating_sub(settled);
        assert!(
            growth < MAX_GROWTH_KIB,
            "memory stays flat when frames draw nothing: {growth} KiB more over the last {} frames",
            UNDRAWN_FRAMES - 1 - SETTLED
        );
    }

    /// Each update's frame, the time it ran at and the time it represents, in microseconds.
    fn updates(lines: &[&str]) -> Vec<[u64; 3]> {
        calls(lines)
            .iter()
            .filter(|call| call[0] == "update")
            .map(|call| {
                let number = |text: &str, prefix: &str| -> u64 {
                    text.strip_prefix(prefix)
                        .and_then(|number| number.parse().ok())
                        .unwrap_or_else(|| panic!("{prefix} in {call:?}"))
                };
                [
                    number(call[1], ""),
                    number(call[2], "t="),
                    number(call[3], "delta="),
                ]
            })
            .collect()
    }

    /// Each key typed within a frame is read by the step that it falls in, the first, the second or
    /// a later one of that frame: dated from the frame's start, all would be the first step's.
    fn check_typed(lines: &[&str]) {
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        let mut step = 0;
        let mut read = Vec::new();
        for line in lines {
            if line.starts_with("call update") {
                step = 0;
            } else if *line == "call fixed_step" {
                step += 1;
            } else if *line == "typed" {
                read.push(step);
            }
        }
        let typed = usize::try_from(KEYS_TYPED).expect("a count");
        assert_eq!(read.len(), typed, "each key typed is read once: {read:?}");
        let later = read.iter().filter(|step| **step > 1).count();
        assert!(later >= typed / 3, "in the steps they fall in: {read:?}");
        assert!(read.iter().any(|step| *step != read[0]), "{read:?}");
    }

    /// Set on demand, the run runs no frame until the wake, then goes on with its frames once set
    /// on their schedule again; the frame that the wake runs represents the time since the wake.
    fn check_rests(lines: &[&str]) {
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        let updates = updates(lines);
        assert_eq!(
            updates.len(),
            usize::try_from(REST_FRAME + 10).expect("a count"),
            "every frame ran: {updates:?}"
        );
        let rested = usize::try_from(REST_FRAME).expect("an index");
        let [_, before, _] = updates[rested];
        let [index, after, delta] = updates[rested + 1];
        assert_eq!(index, REST_FRAME + 1, "{updates:?}");
        assert!(
            u128::from(after - before) >= REST.as_micros() * 9 / 10,
            "no frame ran while it rested: {updates:?}"
        );
        assert!(
            delta <= MAX_DELTA_AFTER_REST_MICROS,
            "the frame after the rest represents {delta} µs, not the time since the wake"
        );
    }

    fn check_no_gpu(lines: &[&str]) {
        // Without any graphics API, wgpu cannot even create the window's surface; the engine then
        // names the missing adapter rather than the surface.
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("result Gfx(NoAdapter(")),
            "a run that cannot open a GPU returns why: {lines:?}"
        );
        let calls = calls(lines);
        assert!(
            calls.is_empty(),
            "a run that cannot open a GPU calls neither start nor anything after: {calls:?}"
        );
    }

    /// The sizes that `render` prints in `oversize` and `resized`, one per frame drawn: the
    /// image's width and height, then the window's.
    fn image_sizes(lines: &[&str]) -> Vec<[u32; 4]> {
        lines
            .iter()
            .filter_map(|line| line.strip_prefix("image "))
            .map(|line| {
                let numbers: Vec<u32> = line
                    .split_whitespace()
                    .filter_map(|word| word.parse().ok())
                    .collect();
                numbers[..]
                    .try_into()
                    .unwrap_or_else(|_| panic!("an image's size and its window's: {line}"))
            })
            .collect()
    }

    /// The sizes that `render` prints of the interface's target in `oversize` and `resized`, one per
    /// frame drawn: its width and height, and its scale.
    fn target_sizes(lines: &[&str]) -> Vec<([u32; 2], f32)> {
        lines
            .iter()
            .filter_map(|line| line.strip_prefix("target "))
            .map(|line| {
                let words: Vec<&str> = line.split_whitespace().collect();
                match words[..] {
                    [width, height, "scale", scale] => (
                        [width, height].map(|side| side.parse().expect("a width or a height")),
                        scale.parse().expect("a scale"),
                    ),
                    _ => panic!("a target's size and its scale: {line}"),
                }
            })
            .collect()
    }

    /// Each frame's interface was given the size of the image that it draws, at the compositor's
    /// scale once the window took it, whatever the window's own size.
    fn check_target_sizes(lines: &[&str]) {
        let images = image_sizes(lines);
        let targets = target_sizes(lines);
        assert_eq!(
            images.len(),
            targets.len(),
            "a target for each image: {lines:?}"
        );
        for (image, (target, _)) in images.iter().zip(&targets) {
            assert_eq!(
                &image[..2],
                target,
                "the target is the image: {images:?} {targets:?}"
            );
        }
        assert_eq!(
            targets.first().map(|&(_, scale)| scale),
            Some(1.0),
            "the first frame is drawn at the scale of 1 that the output starts at: {targets:?}"
        );
        assert!(
            targets.iter().any(|&(_, scale)| scale == 2.0),
            "the compositor's scale reaches the interface: {targets:?}"
        );
    }

    /// The largest width or height of an image that lavapipe, which the test runs on, accepts: the
    /// device has every limit that its adapter offers.
    const LARGEST_IMAGE: u32 = 16_384;

    fn check_oversize(lines: &[&str]) {
        // wgpu rejects a surface larger than the device's largest image, and its errors panic.
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        let sizes = image_sizes(lines);
        assert!(!sizes.is_empty(), "frames are drawn: {lines:?}");
        assert!(
            sizes[0][2] <= LARGEST_IMAGE,
            "the window starts narrower than the device's largest image: {sizes:?}"
        );
        assert!(
            sizes.iter().any(|size| size[2] > LARGEST_IMAGE),
            "the window grows wider than the device's largest image (did the output's scale turn \
             to 2?): {sizes:?}"
        );
        for size in sizes {
            let [width, height, window_width, window_height] = size;
            assert_eq!(
                (width, height),
                (window_width.min(LARGEST_IMAGE), window_height),
                "the image is as wide as the window or as the device allows, and as high as the \
                 window"
            );
        }
        check_target_sizes(lines);
    }

    /// The run stops after the frame that lost the device, as `check_stopped_after_frame` says, and
    /// `run` returns `DeviceLost`. The frame's image is still held when the device is lost, so
    /// `SurfaceFrame::present` releases it rather than show it, and the surface can then be dropped.
    fn check_device_lost(lines: &[&str]) {
        check_stopped_after_frame(lines);
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("result Gfx(DeviceLost")),
            "the run returns DeviceLost: {lines:?}"
        );
    }

    /// The run opens a new device after the frame that lost the first, the presentation creates its
    /// objects again once, and the frames after it are drawn up to the frame limit: `run` returns
    /// `Ok`.
    fn check_device_restored(lines: &[&str]) {
        let calls = calls(lines);
        let restored = restores(lines);
        assert_eq!(restored.len(), 1, "one new device: {lines:?}");
        let drawn_after = calls[restored[0]..]
            .iter()
            .filter(|call| call[0] == "render")
            .count();
        assert!(
            drawn_after > 0,
            "frames are drawn after the new device: {lines:?}"
        );
        assert!(
            lines.contains(&"result Ok"),
            "the run goes on to its end: {lines:?}"
        );
        assert_eq!(
            calls.iter().filter(|call| call[0] == "stop").count(),
            1,
            "{lines:?}"
        );
    }

    /// Where each new device comes among the calls: each `gpu_restored` right after a `gpu_lost`
    /// that saw the lost device, which the presentation drops its objects of.
    fn restores(lines: &[&str]) -> Vec<usize> {
        let calls = calls(lines);
        let restored: Vec<usize> = (0..calls.len())
            .filter(|&index| calls[index][0] == "gpu_restored")
            .collect();
        for &index in &restored {
            assert!(
                index > 0 && calls[index - 1] == ["gpu_lost", "lost=true"],
                "the presentation drops its objects of the lost device first: {lines:?}"
            );
        }
        restored
    }

    /// A device lost again while the presentation creates its objects anew, which `gpu_restored`
    /// returns, is replaced as any other: two new devices, and the run goes on to its end.
    fn check_lost_in_gpu_restored(lines: &[&str]) {
        assert_eq!(restores(lines).len(), 2, "two new devices: {lines:?}");
        assert!(
            lines.contains(&"result Ok"),
            "the run goes on to its end: {lines:?}"
        );
    }

    /// A device lost at every frame, or soon after each new device, a frame shown in between, is
    /// replaced three times, then the run gives up: it stops, and `run` returns `DeviceLost`.
    fn check_lost_again(lines: &[&str]) {
        let calls = calls(lines);
        assert_eq!(restores(lines).len(), 3, "three new devices: {lines:?}");
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("result Gfx(DeviceLost")),
            "the run returns DeviceLost: {lines:?}"
        );
        assert_eq!(
            calls.iter().filter(|call| call[0] == "stop").count(),
            1,
            "{lines:?}"
        );
    }

    /// The frames that drew into the window, by their index.
    fn renders(lines: &[&str]) -> Vec<u64> {
        calls(lines)
            .iter()
            .filter(|call| call[0] == "render")
            .map(|call| call[1].parse().expect("a frame's index"))
            .collect()
    }

    /// A surface given up is made again after a wait, rather than ending the run, which draws
    /// again and goes on to its end
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    fn check_surface_lost(lines: &[&str]) {
        let renders = renders(lines);
        assert!(
            renders.iter().any(|&index| index > STOP_FRAME),
            "frames are drawn after the surface is made again: {lines:?}"
        );
        // The frame that ends the hold represents one period of the schedule at most, as after a
        // hidden window's (ADR-0187), not the second that the surface waited.
        let after = updates(lines)
            .into_iter()
            .find(|&[index, _, _]| index == STOP_FRAME + 1)
            .expect("a frame after the loss");
        assert!(
            after[2] <= MAX_DELTA_AFTER_REST_MICROS,
            "the frame after the hold represents {} µs: {lines:?}",
            after[2]
        );
        assert!(
            lines.contains(&"result Ok"),
            "the run goes on to its end: {lines:?}"
        );
    }

    /// A surface given up at every frame that draws: made again three times, then the fourth
    /// stops the run, with `SurfaceLost`.
    fn check_surface_lost_again(lines: &[&str]) {
        let after = renders(lines)
            .into_iter()
            .filter(|&index| index >= STOP_FRAME)
            .count();
        assert_eq!(
            after, 4,
            "the frame that lost it, then three more: {lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("result Gfx(SurfaceLost")),
            "the run returns SurfaceLost: {lines:?}"
        );
        let calls = calls(lines);
        assert_eq!(
            calls.iter().filter(|call| call[0] == "stop").count(),
            1,
            "{lines:?}"
        );
    }

    /// A run that stops while its surface is given up, for another reason, returns that reason's
    /// result, not the surface's loss.
    fn check_surface_lost_at_exit(lines: &[&str]) {
        assert!(
            lines.contains(&"result Ok"),
            "an exit asked returns Ok: {lines:?}"
        );
    }

    /// The run stops after the frame whose `render` gave an error, as `check_stopped_after_frame`
    /// says, and `run` returns that error.
    fn check_error_in_render(lines: &[&str]) {
        check_stopped_after_frame(lines);
        assert!(
            lines.contains(&"result App(the frame failed)"),
            "the run returns the presentation's error: {lines:?}"
        );
    }

    /// A run that panicked in `STOP_FRAME` with `message`, in the call of the game's that `call`
    /// names, the presentation's `render`, after the frame drew into the window's image, or the
    /// simulation's `update`: the run returns the panic's error, no call of the game's after it,
    /// its `stop` methods included, and the process ends as it chooses (ADR-0298). Nothing
    /// aborts: the image that the panic leaves held is released before the window's surface is
    /// dropped.
    fn check_panicked(
        status: std::process::ExitStatus,
        stdout: &str,
        stderr: &str,
        (call, message): (&str, &str),
    ) {
        assert!(
            status.success(),
            "the run returns, and the child exits: {status}\n{stdout}\n{stderr}"
        );
        let lines: Vec<&str> = stdout.lines().collect();
        assert!(
            lines.contains(&format!("result Panicked({message:?})").as_str()),
            "the panic's error is returned: {stdout}"
        );
        assert!(
            stderr.contains(&format!("panic: {message}")),
            "the panic hook logged it: {stderr}"
        );
        assert!(
            !stderr.contains("aborting") && !stderr.contains("in use by a SurfaceTexture"),
            "nothing panics again after the first panic: {stderr}"
        );
        let calls = calls(&lines);
        let stop_frame = STOP_FRAME.to_string();
        assert_eq!(
            calls.last().map(|last| &last[..2]),
            Some(&[call, stop_frame.as_str()][..]),
            "the call that panicked is the game's last: {stdout}"
        );
    }

    /// The run stops after `STOP_FRAME`: that frame is drawn, no frame is drawn after it, and each
    /// `stop` is called once, with the exit requested.
    fn check_stopped_after_frame(lines: &[&str]) {
        let calls = calls(lines);
        let rendered: Vec<u64> = calls
            .iter()
            .filter(|call| call[0] == "render")
            .map(|call| call[1].parse().expect("frame index"))
            .collect();
        assert!(
            rendered.contains(&STOP_FRAME),
            "the frame that stops the run is drawn: {lines:?}"
        );
        assert!(
            rendered.iter().all(|&frame| frame <= STOP_FRAME),
            "no frame is drawn after it: {rendered:?}"
        );
        let stops: Vec<&Vec<&str>> = calls
            .iter()
            .filter(|call| call[0].ends_with("stop"))
            .collect();
        assert_eq!(
            stops,
            [
                &vec!["presentation_stop", "exit_requested=true"],
                &vec!["stop", "exit_requested=true"]
            ],
            "each stop once, with the exit requested: {lines:?}"
        );
    }

    /// The window is first drawn at the size it asked for, then doubles once the output's scale
    /// has turned to 2, and every image follows it: the driver resizes the surface when the window
    /// reports its new size. Without that, the images would keep the first size.
    fn check_resized(lines: &[&str]) {
        assert!(lines.contains(&"result Ok"), "the run succeeds: {lines:?}");
        let sizes = image_sizes(lines);
        let &[_, _, width, height] = sizes.first().expect("frames are drawn");
        assert!(
            sizes
                .iter()
                .any(|size| size[2..] == [2 * width, 2 * height]),
            "the window doubles in size after the first frame (did the output's scale turn to \
             2?): {sizes:?}"
        );
        for size in &sizes {
            assert_eq!(
                size[..2],
                size[2..],
                "every image is as large as its window: {sizes:?}"
            );
        }
        check_target_sizes(lines);
    }
}
