//! The development channel of a windowed run (`docs/rules/engine/engine-channel.md`), checked in a
//! Wayland compositor: that the run calls its channel where it must, in a frame that draws an image
//! or none, while its window is hidden, at rest, as its surface or its GPU device is lost, as its
//! window takes the focus while the person is asked about an agent, and as the run ends. What the
//! channel answers to each request is checked without a window, by the tests beside
//! `src/channel.rs` and by `tests/channel.rs`.
//!
//! A process runs one windowed game, on its main thread, so this program has no harness, and each
//! scenario runs in a child process: this program runs itself again with `SLIME_APP_TEST_SCENARIO`
//! set. The child is the game, whose presentation prints what it sees of the run; the parent is the
//! tool that started it with a token, and asks Yuna what a person does to a window: minimize it,
//! give it the focus, close it.
//!
//! Names of scenarios, as arguments, run those alone.
//!
//! `scripts/check.sh windowed` runs it in a headless Yuna, with lavapipe: it is not in the default
//! run of `cargo test` (`test = false` in Cargo.toml). Linux only, and compiled out elsewhere, as
//! `windowed_lifecycle.rs`.

#[cfg(target_os = "linux")]
#[path = "common/compositor.rs"]
mod compositor;

fn main() {
    #[cfg(target_os = "linux")]
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs;
    use std::io::{BufRead as _, BufReader};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use slime_app::{
        Action, AppConfig, AppError, Context, Controls, PickAnswer, Presentation, ShownView,
    };
    use slime_channel::{
        AGENTS_ENV_VAR, AGENTS_LISTEN, ANNOUNCEMENT, Address, ChannelError, Client, GameState,
        Named, Outcome, Pending, Reply, Request, TOKEN_ENV_VAR, Token,
    };
    use slime_color::LinearColor;
    use slime_gfx::{ColorTarget, RenderPassDescriptor, RenderTarget};
    use slime_platform::{KeyCode, WindowConfig};
    use slime_world::World;
    use uwui::host::TargetId;
    use uwui::text::Fonts;
    use uwui::tree::{Element, ElementId, MEANING_READERS, PERSON_ROOT_DELAY, RootSettings, Ui};

    use crate::compositor::{KillOnDrop, window_of, yuna_msg};

    const SCENARIO_ENV: &str = "SLIME_APP_TEST_SCENARIO";
    /// A scenario's name, and what checks it from the tool's side.
    type Scenario = (&'static str, fn(Game));
    const SCENARIOS: [Scenario; 6] = [
        ("closed", closed),
        ("hidden", hidden),
        ("at-rest", at_rest),
        ("surface-lost", surface_lost),
        ("drawn-interface", drawn_interface),
        ("asked", asked),
    ];

    /// The longest that the test waits for what must come, on a loaded machine too.
    const PATIENCE: Duration = Duration::from_secs(20);
    /// How long the game must run no frame to be taken as at rest, or its window as hidden.
    const QUIET: Duration = Duration::from_millis(500);
    /// The shortest mean time between the frames of a hidden window, which each come 100 ms after the
    /// one before: half of it, since a loaded machine may delay the first of them. A window that shows
    /// runs one every 17 ms.
    const HIDDEN_FRAMES_APART: Duration = Duration::from_millis(50);
    /// The steps asked of the hidden game, which take [`STEPS_FRAMES`], of 8 steps at most each.
    const STEPS: u32 = 40;
    const STEPS_FRAMES: u32 = 5;
    /// How long a surface given up stays so at least: the run makes it again a second later.
    const SURFACE_AWAY: Duration = Duration::from_secs(1);

    /// The name of the button that the tool waits for.
    const BUTTON: &str = "arrived";
    /// The game's action by which the tool has the presentation ask for a frame.
    const ASK_FOR_A_FRAME: Action = Action::new("ask for a frame");

    /// The game: a presentation with an interface, which prints what it sees of each frame.
    struct Panel {
        scenario: &'static str,
        ui: Ui,
        root: ElementId,
        /// The readers of what the interface means that the channel's waits held as the last update
        /// began.
        held: usize,
        /// Whether the button that the tool waits for was added.
        shown: bool,
        /// In `surface-lost`, when the window's surface was last given up.
        surface_lost: Option<Instant>,
        /// In `at-rest`, the picking that the tool asked for, and the frames that it has waited.
        picking: Option<(PickAnswer, u32)>,
        /// In `at-rest`, whether the next drawing asks for a frame.
        asks: bool,
        /// In `asked`, how many images were drawn while the prompt showed.
        prompted: u32,
        device_lost: bool,
    }

    impl Panel {
        fn new(scenario: &'static str) -> Self {
            let mut ui = Ui::new(Fonts::new());
            let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
            Self {
                scenario,
                ui,
                root,
                held: 0,
                shown: false,
                surface_lost: None,
                picking: None,
                asks: false,
                prompted: 0,
                device_lost: false,
            }
        }

        /// How many readers of what the interface means its waits hold: those that it cannot give.
        fn readers_held(&mut self) -> usize {
            let free: Vec<_> =
                std::iter::from_fn(|| self.ui.add_meaning_reader(TargetId::MAIN)).collect();
            let held = MEANING_READERS - free.len();
            for reader in free {
                self.ui.remove_meaning_reader(reader);
            }
            held
        }

        /// Adds the button that the tool waits for, which the interface's next frame shows.
        fn show_the_button(&mut self, frame: u64) {
            self.shown = true;
            self.ui.build(self.root, 1, |children| {
                children.add("arrived", Element::button(BUTTON), |_| {});
            });
            println!("shown {frame}");
        }

        /// Whether the prompt shows, and whether its button *Refuse* takes a press.
        fn prompt(&self) -> (bool, bool) {
            let answers = self
                .ui
                .element_by_path("agents-prompt/panel/buttons/refuse")
                .and_then(|refuse| self.ui.meaning_of(refuse))
                .is_some_and(|refuse| !refuse.state.disabled);
            (self.ui.asks_person(TargetId::MAIN), answers)
        }
    }

    impl Presentation for Panel {
        fn ui(&mut self) -> Option<&mut Ui> {
            Some(&mut self.ui)
        }

        fn restores_lost_device(&self) -> bool {
            true
        }

        fn update(&mut self, ctx: &mut Context, _world: &World) {
            self.held = self.readers_held();
            self.asks |= ctx.input().pressed(ASK_FOR_A_FRAME);
            let (prompt, answers) = self.prompt();
            println!(
                "update {} at={} held={} listens={} prompt={prompt} answers={answers}",
                ctx.time().real().index(),
                slime_app::since_start().as_micros(),
                self.held,
                ctx.listens_for_agents(),
            );
        }

        fn extract(&mut self, ctx: &mut Context, _world: &World) {
            let frame = ctx.time().real().index();
            // Once the prompt was drawn with this device, and before the frame acquires its image:
            // no drawing of the prompt meets the loss, which would drop what draws it.
            if self.scenario == "asked" && self.prompted == 3 && !self.device_lost {
                ctx.gpu().expect("a windowed run").lose();
                self.device_lost = true;
            }
            // A frame that surely draws no image, however late the tool asked for it: past that time,
            // the surface may be back, and `render` gives it up again.
            let away = self
                .surface_lost
                .is_some_and(|lost| lost.elapsed() < SURFACE_AWAY);
            if self.scenario == "surface-lost" && away && !self.shown {
                self.show_the_button(frame);
            }
            if self.scenario != "drawn-interface" {
                self.ui.frame(TargetId::MAIN);
            }
            if let Some((_, waited)) = &mut self.picking {
                *waited += 1;
            }
            // Two frames after the one that asked it, as a view answers once the GPU drew it.
            if let Some((answer, _)) = self.picking.take_if(|(_, waited)| *waited > 2) {
                answer.give(None);
            }
        }

        fn render(&mut self, ctx: &mut Context, target: &RenderTarget) {
            let frame = ctx.time().real().index();
            let gpu = ctx.gpu().expect("a windowed run");
            let targets = [ColorTarget::cleared(target, LinearColor::BLACK)];
            gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
            self.prompted += u32::from(self.prompt().0);
            println!("render {frame}");
            if self.scenario == "surface-lost" && self.held > 0 && !self.shown {
                self.surface_lost = Some(Instant::now());
                ctx.lose_surface();
            }
            if self.scenario == "drawn-interface" {
                if self.held > 0 && !self.shown {
                    self.show_the_button(frame);
                }
                self.ui.frame(TargetId::MAIN);
            }
            if std::mem::take(&mut self.asks) {
                ctx.request_frame();
                println!("asked {frame}");
            }
        }

        fn views(&self) -> Vec<ShownView> {
            vec![ShownView {
                name: "whole".to_owned(),
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            }]
        }

        fn pick(&mut self, _: &str, _: (u32, u32), answer: PickAnswer) -> Result<(), String> {
            self.picking = Some((answer, 0));
            Ok(())
        }

        fn gpu_restored(&mut self, _: &mut Context, _: &World) -> Result<(), AppError> {
            println!("restored");
            Ok(())
        }

        fn stop(&mut self, _: &mut Context) {
            println!("stop held={}", self.readers_held());
        }
    }

    /// The child's run, until its tool or its window ends it.
    fn child(scenario: &'static str) {
        let config = AppConfig {
            window: Some(WindowConfig {
                title: "windowed channel".to_owned(),
                width: 320,
                height: 240,
            }),
            controls: Controls::new().button(ASK_FOR_A_FRAME, KeyCode::KeyF),
            on_demand: scenario == "at-rest",
            ..AppConfig::default()
        };
        match slime_app::run(&mut (), &mut Panel::new(scenario), &config) {
            Ok(()) => println!("result Ok"),
            Err(error) => println!("result {error:?}"),
        }
    }

    pub fn main() {
        if let Some(scenario) = std::env::var_os(SCENARIO_ENV) {
            let (scenario, _) = SCENARIOS
                .into_iter()
                .find(|(name, _)| scenario == *name)
                .expect("a known scenario");
            return child(scenario);
        }
        let asked: Vec<String> = std::env::args().skip(1).collect();
        for name in &asked {
            let known = SCENARIOS.iter().any(|(scenario, _)| scenario == name);
            assert!(known, "no scenario is named {name}");
        }
        for (scenario, check) in SCENARIOS {
            if !asked.is_empty() && !asked.iter().any(|name| name == scenario) {
                continue;
            }
            check(Game::start(scenario));
            println!("scenario {scenario} ... ok");
        }
        println!("test windowed_channel ... ok");
    }

    /// The game that the tool started, and what it printed.
    struct Game {
        child: KillOnDrop,
        /// Its window, as Yuna numbers it.
        window: String,
        lines: Arc<Mutex<Vec<String>>>,
        address: Address,
        client: Client,
        /// Its state directory, where it would keep the grants of agents, and its log. Last, so that
        /// it is removed once the game ended.
        directory: Directory,
    }

    /// A directory of the test's, removed with what it holds, whether the test passes or fails.
    struct Directory(PathBuf);

    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    impl Game {
        /// Starts `scenario`'s child with a token, listening for agents too, and connects to it as
        /// the tool that drives it for the person. `slime_channel::launch` does not do for it: it
        /// keeps the program's output, and lets it listen to its tool alone.
        fn start(scenario: &str) -> Self {
            let directory = Directory(std::env::temp_dir().join(format!(
                "slime-app-windowed-channel-{}-{scenario}",
                std::process::id()
            )));
            fs::create_dir_all(&directory.0).expect("a directory of the test's");
            let token = Token::generate().expect("random bits");
            let mut child = Command::new(std::env::current_exe().expect("the test program"))
                .env(SCENARIO_ENV, scenario)
                .env(TOKEN_ENV_VAR, token.to_string())
                .env(AGENTS_ENV_VAR, AGENTS_LISTEN)
                .env("XDG_STATE_HOME", &directory.0)
                .env_remove(slime_app::LOG_ENV_VAR)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(fs::File::create(log(&directory.0)).expect("its log"))
                .spawn()
                .expect("the game starts");
            let output = child.stdout.take().expect("piped");
            let pid = child.id();
            let child = KillOnDrop(Some(child));
            let lines = Arc::new(Mutex::new(Vec::new()));
            let printed = Arc::clone(&lines);
            thread::spawn(move || {
                for line in BufReader::new(output).lines().map_while(Result::ok) {
                    printed.lock().expect("whole").push(line);
                }
            });
            let window = window_of(pid)
                .unwrap_or_else(|error| panic!("{scenario}: {error}\n{}", said(&directory.0)));
            let address = until(&lines, &directory.0, "it listens", |lines| {
                let line = lines.iter().find_map(|line| line.split_once(ANNOUNCEMENT));
                line.and_then(|(_, address)| address.parse::<Address>().ok())
            });
            let named = tool();
            let client = Client::connect(&address, &token.for_the_person(), &named, &named)
                .expect("the tool is let in");
            Self {
                child,
                window,
                lines,
                address,
                client,
                directory,
            }
        }

        /// What `find` finds in the lines that the game printed, once it finds it.
        fn until<T>(&self, what: &str, find: impl Fn(&[String]) -> Option<T>) -> T {
            until(&self.lines, &self.directory.0, what, find)
        }

        /// How many lines it printed.
        fn printed(&self) -> usize {
            self.lines.lock().expect("whole").len()
        }

        /// The updates that it printed from its line `from` on.
        fn updates(&self, from: usize) -> Vec<Update> {
            updates(&self.lines.lock().expect("whole")[from..])
        }

        /// Waits until the game ran no frame for [`QUIET`].
        fn until_quiet(&self) {
            let until = Instant::now() + PATIENCE;
            loop {
                let before = self.updates(0).len();
                thread::sleep(QUIET);
                if self.updates(0).len() == before {
                    return;
                }
                assert!(Instant::now() < until, "its frames never rested");
            }
        }

        /// Sends `request`: its answer to come.
        fn send(&self, request: &Request) -> Pending {
            self.client.send(request).expect("sent")
        }

        /// The reply to `request`, within [`PATIENCE`].
        fn ask(&self, request: &Request) -> Reply {
            self.replied(self.send(request), &format!("{request:?}"))
        }

        /// The reply to `asked`, within [`PATIENCE`].
        fn replied(&self, pending: Pending, asked: &str) -> Reply {
            match pending.wait_for(PATIENCE) {
                Ok((reply, _)) => reply,
                Err(error) => panic!("{asked}: {error}\n{}", self.told()),
            }
        }

        fn state(&self) -> GameState {
            match self.ask(&Request::State) {
                Reply::State { state } => state,
                other => panic!("no state: {other:?}"),
            }
        }

        /// Waits for the button named `name` through the interface's family: its answer to come. The
        /// run holds the wait once this returns, as the state asked after it is answered.
        fn wait_for_a_button(&self, name: &str) -> Receiver<Outcome> {
            let params = format!(r#"{{ "target": 0, "role": "Button", "name": "{name}" }}"#);
            let params = params.parse().expect("JSON");
            let pending = self
                .client
                .send_call("interface/wait", params)
                .expect("sent");
            self.state();
            let (sent, answered) = mpsc::channel();
            thread::spawn(move || sent.send(pending.wait_outcome()));
            answered
        }

        /// Asks Yuna `kind` of the game's window.
        fn window(&self, kind: &str) {
            let request = format!(r#"{{"kind":"{kind}","window":{}}}"#, self.window);
            yuna_msg(&["request", &request]).unwrap_or_else(|error| panic!("{error}"));
        }

        /// What the screen shows of its window, as Yuna captures it: its pixels, as a PNG holds them.
        fn seen(&self) -> Vec<u8> {
            let file = self.directory.0.join("window.png");
            let to = file.to_str().expect("UTF-8");
            let arguments = ["call", "capture", "--window", &self.window, "--to", to];
            yuna_msg(&arguments).unwrap_or_else(|error| panic!("{error}"));
            let image = BufReader::new(fs::File::open(&file).expect("captured"));
            let mut image = png::Decoder::new(image).read_info().expect("a PNG");
            let mut pixels = vec![0; image.output_buffer_size().expect("its size")];
            image.next_frame(&mut pixels).expect("its pixels");
            pixels
        }

        /// An agent that attaches without the token, so that the game asks the person about it: what
        /// comes of it.
        fn agent_attaches(&self) -> thread::JoinHandle<Result<(), ChannelError>> {
            let address = self.address.clone();
            thread::spawn(move || {
                let agent = Named::new("an agent", "1");
                Client::attach(&address, None, &agent, &tool(), |_| {}).map(|_| ())
            })
        }

        /// What the game printed and logged, for a failure's message.
        fn told(&self) -> String {
            let lines = self.lines.lock().expect("whole").join("\n");
            format!("{lines}\n{}", said(&self.directory.0))
        }

        /// The game ends well, its presentation finding no reader of a wait left as it stops.
        fn ends(mut self) {
            let result = self.until("the run returns", |lines| {
                lines
                    .iter()
                    .find(|line| line.starts_with("result"))
                    .cloned()
            });
            assert_eq!(result, "result Ok", "{}", self.told());
            let stop = self.until("the presentation stops", |lines| {
                lines.iter().find(|line| line.starts_with("stop")).cloned()
            });
            assert_eq!(
                stop, "stop held=0",
                "the waits are let go before the presentation stops"
            );
            let mut child = self.child.0.take().expect("held");
            let status = child.wait().expect("it ends");
            assert!(status.success(), "{status}: {}", self.told());
        }
    }

    /// The tool, as it names itself.
    fn tool() -> Named {
        Named::new("slime-app's tests of the windowed channel", "")
    }

    fn log(directory: &Path) -> PathBuf {
        directory.join("log.txt")
    }

    /// What the game whose directory is `directory` logged.
    fn said(directory: &Path) -> String {
        fs::read_to_string(log(directory)).unwrap_or_default()
    }

    /// What `find` finds in `lines`, once it finds it, within [`PATIENCE`].
    fn until<T>(
        lines: &Mutex<Vec<String>>,
        directory: &Path,
        what: &str,
        find: impl Fn(&[String]) -> Option<T>,
    ) -> T {
        let until = Instant::now() + PATIENCE;
        loop {
            if let Some(found) = find(&lines.lock().expect("whole")) {
                return found;
            }
            assert!(
                Instant::now() < until,
                "never came: {what}\n{}\n{}",
                lines.lock().expect("whole").join("\n"),
                said(directory)
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// What the presentation printed of a frame's update.
    #[derive(Clone, Copy, Debug)]
    struct Update {
        frame: u64,
        /// When, since the program started.
        at: Duration,
        /// How many readers the waits held.
        held: usize,
        listens: bool,
        /// Whether the prompt shows.
        prompt: bool,
        /// Whether its buttons take a press.
        answers: bool,
    }

    fn updates(lines: &[String]) -> Vec<Update> {
        let read = |line: &String| {
            let mut words = line.strip_prefix("update ")?.split_whitespace();
            let frame = words.next()?.parse().ok()?;
            let mut value = || Some(words.next()?.split_once('=')?.1);
            Some(Update {
                frame,
                at: Duration::from_micros(value()?.parse().ok()?),
                held: value()?.parse().ok()?,
                listens: value()? == "true",
                prompt: value()? == "true",
                answers: value()? == "true",
            })
        };
        lines.iter().filter_map(read).collect()
    }

    /// The number of the frame that a line `what` names, the first of them.
    fn frame_of(lines: &[String], what: &str) -> Option<u64> {
        lines
            .iter()
            .find_map(|line| line.strip_prefix(what)?.trim().parse().ok())
    }

    /// As the window closes, a wait on the interface that the run holds is answered that the game
    /// stopped, and the interface's reader that it held is let go before the presentation stops.
    fn closed(game: Game) {
        let answered = game.wait_for_a_button("never");
        game.until("the wait holds a reader", |lines| {
            updates(lines)
                .last()
                .filter(|update| update.held == 1)
                .copied()
        });
        game.window("close_window");
        let outcome = answered.recv_timeout(PATIENCE).expect("answered");
        assert!(
            matches!(&outcome, Ok((Err(fault), _)) if fault.message.contains("stopped")),
            "the game says that it stopped: {outcome:?}"
        );
        game.ends();
    }

    /// A window minimized, which its compositor signals no more, runs a frame for what a tool asks,
    /// and those that it takes to answer it, with nothing else to ask for them; and one for an agent
    /// that comes without the token, which has the person asked.
    fn hidden(game: Game) {
        assert_eq!(game.ask(&Request::Pause), Reply::Done);
        game.window("minimise");
        game.until_quiet();
        let from = game.printed();
        let before = game.state().steps;
        assert_eq!(game.ask(&Request::Step { steps: STEPS }), Reply::Done);
        assert_eq!(game.state().steps, before + u64::from(STEPS));
        let frames = game.until("the frames of its steps", |lines| {
            let frames = updates(&lines[from..]);
            (frames.len() >= STEPS_FRAMES as usize).then_some(frames)
        });
        let took = frames[frames.len() - 1].at - frames[0].at;
        assert!(
            took >= HIDDEN_FRAMES_APART * (STEPS_FRAMES - 1),
            "the window is hidden, its frames run for the tool alone: {frames:?}"
        );
        game.until_quiet();
        let from = game.printed();
        let attaching = game.agent_attaches();
        game.until("a frame for the agent", |lines| {
            updates(&lines[from..]).first().copied()
        });
        // The next frame's update sees what that one showed.
        game.state();
        game.state();
        game.until("the person is asked", |lines| {
            updates(&lines[from..])
                .last()
                .filter(|update| update.prompt)
                .copied()
        });
        assert_eq!(game.ask(&Request::Stop), Reply::Done);
        let refused = attaching.join().expect("joined");
        assert!(
            matches!(refused, Err(ChannelError::Io(_))),
            "the agent sees the end: {refused:?}"
        );
        game.ends();
    }

    /// A run at rest, whose frames run on demand, runs those that a picking takes to be answered,
    /// then rests again; and the one that the presentation asks for as it draws, as the run itself does
    /// once the prompt could not be drawn (`Frames::render`).
    fn at_rest(game: Game) {
        game.until_quiet();
        let pick = Request::Pick {
            view: String::new(),
            x: 1,
            y: 1,
        };
        let picked = game.ask(&pick);
        assert!(
            matches!(picked, Reply::Picked { found: false, .. }),
            "{picked:?}"
        );
        game.until_quiet();
        let press = Request::Press {
            key: "KeyF".to_owned(),
        };
        assert_eq!(game.ask(&press), Reply::Done);
        let asked = game.until("a drawing asks for a frame", |lines| {
            frame_of(lines, "asked")
        });
        game.until("the frame that the drawing asked for", |lines| {
            updates(lines)
                .last()
                .filter(|update| update.frame > asked)
                .copied()
        });
        game.until_quiet();
        let last = game.updates(0).last().expect("frames").frame;
        // A second one when the compositor's signal is late: the run draws the frame without it, then
        // the redraw that it had asked for comes.
        assert!(
            last <= asked + 2,
            "the frame asked for, then rest: {}",
            game.told()
        );
        assert_eq!(game.ask(&Request::Stop), Reply::Done);
        game.ends();
    }

    /// While the window's surface is given up, its frames draw no image: the run answers what a tool
    /// asks all the same, and a wait on the interface in the very frame whose extraction brings what
    /// it waits for. A capture asked then waits for the surface made again.
    fn surface_lost(game: Game) {
        let answered = game.wait_for_a_button(BUTTON);
        let until = Instant::now() + PATIENCE;
        // The frames that a window without a surface runs are those that the tool asks for.
        let outcome = loop {
            game.state();
            match answered.try_recv() {
                Ok(outcome) => break outcome,
                Err(TryRecvError::Empty) => {
                    assert!(Instant::now() < until, "never answered: {}", game.told());
                    thread::sleep(Duration::from_millis(5));
                }
                Err(TryRecvError::Disconnected) => panic!("its thread ended"),
            }
        };
        assert!(matches!(outcome, Ok((Ok(_), _))), "{outcome:?}");
        let capture = Request::Capture {
            view: String::new(),
        };
        let image = game.ask(&capture);
        assert!(matches!(image, Reply::Image { .. }), "{image:?}");
        answered_in_its_frame(&game, false);
        assert_eq!(game.ask(&Request::Stop), Reply::Done);
        game.ends();
    }

    /// A wait on an interface framed as the presentation draws, as a game's overlay does, is
    /// answered in the frame that brings what it waits for.
    fn drawn_interface(game: Game) {
        let answered = game.wait_for_a_button(BUTTON);
        let outcome = answered.recv_timeout(PATIENCE).expect("answered");
        assert!(matches!(outcome, Ok((Ok(_), _))), "{outcome:?}");
        answered_in_its_frame(&game, true);
        assert_eq!(game.ask(&Request::Stop), Reply::Done);
        game.ends();
    }

    /// Checks that the frame that showed the button drew an image or none, as `drew` says, and that
    /// no wait held the interface any more as the next one began: it was answered in that frame.
    fn answered_in_its_frame(game: &Game, drew: bool) {
        let shown = game.until("the button shows", |lines| frame_of(lines, "shown"));
        let next = game.until("the frame after it", |lines| {
            let mut updates = updates(lines).into_iter();
            updates.find(|update| update.frame == shown + 1)
        });
        let rendered = format!("render {shown}");
        let lines = game.lines.lock().expect("whole").clone();
        assert_eq!(lines.contains(&rendered), drew, "{}", game.told());
        assert_eq!(next.held, 0, "answered in its frame: {}", game.told());
    }

    /// A run that listens for agents says so to its program, and asks the person about one that comes
    /// without the token. The prompt is drawn again after a lost GPU device, and its buttons take no
    /// press for a while once the window takes the focus. The agent still asking as the window closes
    /// is let go.
    fn asked(game: Game) {
        let without = game.seen();
        let attaching = game.agent_attaches();
        let prompted = game.until("the prompt", |lines| {
            updates(lines).into_iter().find(|update| update.prompt)
        });
        assert!(prompted.listens, "the program is told that it listens");
        let restored = game.until("a new GPU device", |lines| {
            lines.iter().position(|line| line == "restored")
        });
        game.until("the prompt on the new device, its buttons ready", |lines| {
            let drawn = lines[restored..]
                .iter()
                .any(|line| line.starts_with("render"));
            updates(&lines[restored..])
                .last()
                .filter(|update| drawn && update.prompt && update.answers)
                .copied()
        });
        let until = Instant::now() + PATIENCE;
        while game.seen() == without {
            assert!(
                Instant::now() < until,
                "the window shows no prompt once the device is replaced: {}",
                game.told()
            );
        }
        let until = Instant::now() + PATIENCE;
        while !buttons_wait_at_the_focus(&game) {
            assert!(
                Instant::now() < until,
                "its buttons never wait as the window takes the focus: {}",
                game.told()
            );
        }
        game.window("close_window");
        let refused = attaching.join().expect("joined");
        assert!(
            matches!(refused, Err(ChannelError::Io(_))),
            "the agent sees the end: {refused:?}"
        );
        game.ends();
    }

    /// Hides the game's window, then gives it the focus: whether a frame saw the prompt's buttons take
    /// no press, before they take one again. A loaded machine may run no frame in the half second
    /// that they wait for, which tells nothing: the caller tries again.
    fn buttons_wait_at_the_focus(game: &Game) -> bool {
        game.window("minimise");
        game.until_quiet();
        let from = game.printed();
        game.window("focus_window");
        let seen = game.until("its buttons ready once the window has the focus", |lines| {
            let seen = updates(&lines[from..]);
            let (first, last) = (seen.first()?, seen.last()?);
            (last.answers && last.at - first.at > PERSON_ROOT_DELAY).then_some(seen)
        });
        seen.iter().any(|update| update.prompt && !update.answers)
    }
}
