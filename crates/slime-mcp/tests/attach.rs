//! Agents that attach to a program already running, as its person consents, through the engine's
//! MCP server
//! (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`):
//! the `interface` example, started with `UWUI_AGENTS=listen` as a person would, is listed by
//! `list_programs`; an agent's `attach_program` waits until the person allows it, by the keys
//! through the compositor's seat, Tab to *Allow this time* and Enter, to look, as the prompt has it
//! unless they choose *Act*: it changes nothing until the person's click on *Act* in the mark lets
//! it, then drives it; a second agent's `attach_program` waits while the first, attached, sends
//! `accept`, which leaves the prompt as it is, and is refused by the person, then refused at once
//! for the run. The first runs the actions that the program declares for agents, and neither saves nor
//! minimizes the program, which it did not start. *Always allow this agent*, *Act* chosen, gives the first a grant, which lets
//! it in without a prompt, to act, once the example runs again; once the example ends under it, the
//! server never attaches again by itself. A capture of the window leaves the mark out: the two that
//! the agent takes, allowed this time then always, hold the same pixels where the mark lies, though
//! it then shows a button more. Last, the person lowers by the mark an agent in the `editor`
//! example, which plays the `world` example: the game refuses the agent's changes too
//! (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`);
//! the agent, which only looks now, proposes a step, which the person shows, then keeps
//! (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
//!
//! It needs a Yuna, which tells where the example's window lies (`yuna msg`), a person's keys and
//! pointer given it on the socket that `SLIME_COMPOSITOR_INPUT` names
//! (`scripts/compositor-input.py`), its three examples built
//! (`cargo build --example interface --example editor --example world`) and their assets cooked, in
//! the directory that its first argument names, or `target/cooked/examples`: `scripts/check.sh`
//! runs it in a headless Yuna with lavapipe. It is not in the default run of `cargo test`
//! (`test = false` in Cargo.toml), and has no harness, so that its failures print once.

#[path = "common/bounds.rs"]
mod bounds;
#[path = "common/interface.rs"]
#[expect(dead_code, reason = "this session reads no whole list of elements")]
mod interface;
#[path = "common/rest.rs"]
#[expect(dead_code, reason = "this session reads a process's number alone")]
mod rest;
#[path = "common/session.rs"]
mod session;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use bounds::bounds;
use session::{Session, image, server};

/// How long the person takes to see the prompt before answering: past its half second without
/// actions, and the window's focus's.
const SEEING: Duration = Duration::from_secs(2);

/// Gives the compositor `input` of the person's, through the tool of its family.
fn input(workspace: &Path, input: &[&str]) {
    let status = Command::new(workspace.join("scripts/compositor-input.py"))
        .args(input)
        .status()
        .expect("scripts/compositor-input.py runs");
    assert!(status.success(), "{input:?}: {status}");
}

/// The person's keys.
fn keys(workspace: &Path, keys: &[&str]) {
    for key in keys {
        input(workspace, &["key", key]);
        thread::sleep(Duration::from_millis(200));
    }
}

/// How far the middle of *Act* lies from the window's right-hand edge, in the mark of one agent
/// without a grant. No agent is told where the mark's elements lie, nor is the test: from the
/// window's top end, the mark's margin, border and padding, 17 logical pixels, then *Detach*, 96,
/// a gap of 8, and the segment's middle, 31 more (`uwui::agents::consent`).
const ACT: f64 = 152.0;
/// The same of *Look*, the segment before it.
const LOOK: f64 = 210.0;

/// The compositor's windows, those of the process `pid` where one is given.
fn windows(pid: Option<u32>) -> Value {
    let mut asked = Command::new("yuna");
    asked.args(["msg", "--json", "windows"]);
    if let Some(pid) = pid {
        asked.args(["--pid", &pid.to_string()]);
    }
    let listed = asked.env_remove("YUNA_SOCKET").output().expect("yuna runs");
    serde_json::from_slice(&listed.stdout).expect("its windows")
}

/// The person's click in the mark on the window of the process `pid`, `from_right` of its
/// right-hand edge: [`ACT`] or [`LOOK`].
fn click_in_mark(workspace: &Path, pid: u32, from_right: f64) {
    let windows = windows(Some(pid));
    let side = |side: &str| windows[0]["rect"][side].as_f64();
    let (Some(x), Some(y), Some(width)) = (side("x"), side("y"), side("width")) else {
        panic!("no window of the process {pid}: {windows}");
    };
    let at = [x + width - from_right, y + 33.0].map(|at| at.to_string());
    input(workspace, &["move-to", &at[0], &at[1]]);
    // A control shown under the pointer takes a click once the pointer rested there.
    thread::sleep(Duration::from_millis(500));
    input(workspace, &["click"]);
}

/// Presses the example's first button as the agent of `session`: what the example answers, and
/// whether it refused.
fn presses(session: &mut Session) -> (String, bool) {
    let press = json!({ "action": "press", "element": "main/window/bar/#1" });
    let (said, result) = session.try_tool("act_on_interface", press);
    (said.concat(), result["isError"] == json!(true))
}

/// The example, started as a person would in `workspace`, listening for agents, its state in
/// `state`, its log in `log`.
fn example(workspace: &Path, example: &Path, assets: &Path, state: &Path, log: &Path) -> Child {
    Command::new(example)
        .current_dir(workspace)
        .arg("--assets")
        .arg(assets)
        .env("UWUI_AGENTS", "listen")
        .env("XDG_STATE_HOME", state)
        .env("LOCALAPPDATA", state)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(log).expect("the log"))
        .spawn()
        .expect("the example starts")
}

/// What the example's log says once its window shows.
const SHOWN: &str = "the first image is presented";

/// Where the example listens, once its window shows and `list_programs` lists it. A prompt takes no
/// key in the half second after its first frame: opened with the window, whose first image takes
/// seconds on a slow machine, it would lose the first of the person's keys.
fn listed(session: &mut Session, log: &Path) -> String {
    let until = Instant::now() + Duration::from_secs(300);
    while !fs::read_to_string(log).unwrap_or_default().contains(SHOWN) {
        assert!(
            Instant::now() < until,
            "the example never showed: {}",
            fs::read_to_string(log).unwrap_or_default()
        );
        thread::sleep(Duration::from_millis(100));
    }
    loop {
        let (said, _) = session.tool("list_programs", json!({}));
        if let Some(line) = said
            .iter()
            .flat_map(|text| text.lines())
            .find(|line| line.starts_with("interface "))
        {
            return line.rsplit_once(", at ").expect("an address").1.to_owned();
        }
        assert!(
            Instant::now() < until,
            "the example never listened: {said:?}\n{}",
            fs::read_to_string(log).unwrap_or_default()
        );
        thread::sleep(Duration::from_millis(200));
    }
}

/// What the example's log says as its prompt opens.
const PROMPTED: &str = "the program asks the person whether an agent may drive it";

/// How many prompts the example's log at `log` tells.
fn prompts(log: &Path) -> usize {
    fs::read_to_string(log)
        .unwrap_or_default()
        .matches(PROMPTED)
        .count()
}

/// Waits until the example's log tells a prompt past the `before` first, as the person sees it
/// show, then for the person to read it.
fn prompted(log: &Path, before: usize) {
    let until = Instant::now() + Duration::from_secs(120);
    while prompts(log) <= before {
        assert!(
            Instant::now() < until,
            "no prompt showed: {}",
            fs::read_to_string(log).unwrap_or_default()
        );
        thread::sleep(Duration::from_millis(100));
    }
    thread::sleep(SEEING);
}

/// The right-hand edge of the window that `session` captures, 200 pixels wide, once the frames that
/// the last act asked are drawn: past the view of the example, which moves, and where the mark
/// shows its buttons to the person.
fn captured(session: &mut Session) -> Vec<Vec<u8>> {
    const EDGE: usize = 200;
    thread::sleep(Duration::from_secs(1));
    let (said, result) = session.tool("capture", json!({}));
    assert_ne!(result["isError"], json!(true), "{said:?}");
    let (width, _, pixels) = image(&result);
    let row = width as usize * 4;
    pixels
        .chunks_exact(row)
        .map(|pixels| pixels[row - EDGE * 4..].to_vec())
        .collect()
}

/// Stops `child`, and waits for its end.
fn stopped(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// An example built beside the server.
fn built(name: &str) -> PathBuf {
    let server = server();
    let target = server.parent().expect("the target directory");
    let program = target.join(format!("examples/{name}{}", std::env::consts::EXE_SUFFIX));
    assert!(
        program.is_file(),
        "{} is not built: `cargo build --example {name}` first",
        program.display()
    );
    program
}

/// The person lowers the agent in the editor that it started, by *Look* in the editor's mark, while
/// it drives the game that the editor plays: the game, which it changed until then, refuses its
/// changes too, though its own mark was never touched.
fn lowered_with_the_editor(workspace: &Path, assets: &Path, home: &Path) {
    let editor = built("editor");
    // The game that the editor's Play runs, beside it.
    built("world");
    let level = home.join("yard.scene");
    let original = workspace.join("examples/assets/yard.scene");
    fs::copy(&original, &level).expect("the yard copied");
    fs::copy(
        original.with_extension("scene.meta"),
        level.with_extension("scene.meta"),
    )
    .expect("its metadata copied");
    let (mut session, mut server, _) = Session::start(workspace, "attach-editor");
    let command = json!([
        editor,
        "--level",
        level,
        "--assets",
        assets,
        "--journal",
        home.join("yard.journal"),
    ]);
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    let pid = rest::pid(&said[0], &editor);
    let (said, _) = session.tool("run_action", json!({ "name": "play.start" }));
    assert!(said[0].starts_with("started"), "{said:?}");
    let until = Instant::now() + Duration::from_secs(120);
    let driven = loop {
        let (said, result) = session.try_tool("drive_played_game", json!({ "played": true }));
        if result["isError"] != json!(true) {
            break said;
        }
        assert!(Instant::now() < until, "no played game: {said:?}");
        thread::sleep(Duration::from_millis(200));
    };
    assert!(!driven[0].contains("looks alone"), "{driven:?}");
    let speed = |session: &mut Session, speed: f64| {
        let (said, result) = session.try_tool("set_speed", json!({ "speed": speed }));
        (said.concat(), result["isError"] == json!(true))
    };
    let (said, refused) = speed(&mut session, 0.5);
    assert!(!refused, "it changes the played game: {said}");
    // The game's window opens after its channel, and takes its place beside the editor's.
    let until = Instant::now() + Duration::from_secs(120);
    while windows(None).as_array().map_or(0, Vec::len) < 2 {
        assert!(Instant::now() < until, "the played game opened no window");
        thread::sleep(Duration::from_millis(200));
    }
    thread::sleep(SEEING);
    click_in_mark(workspace, pid, LOOK);
    let until = Instant::now() + Duration::from_secs(30);
    let said = loop {
        let (said, refused) = speed(&mut session, 0.5);
        if refused {
            break said;
        }
        assert!(Instant::now() < until, "the played game never refused");
        thread::sleep(Duration::from_millis(200));
    };
    assert!(said.contains("the person lets this agent look"), "{said}");
    // It still reads the game, and the editor refuses its changes as well.
    session.tool("game_state", json!({}));
    session.tool("drive_played_game", json!({ "played": false }));
    let (said, result) = session.try_tool("run_action", json!({ "name": "play.stop" }));
    assert_eq!(result["isError"], json!(true), "the editor too: {said:?}");
    // Driven anew, the game takes the agent at the editor's level.
    let (said, _) = session.tool("drive_played_game", json!({ "played": true }));
    assert!(said[0].contains("looks alone"), "{said:?}");
    proposes(workspace, &mut session, pid);
    session.tool("stop_game", json!({}));
    drop(session);
    let _ = server.wait();
}

/// The person's click on the element of the editor's interface of `role` named `name`, in the
/// window of the process `pid`, where the agent of `session` reads that it lies.
fn click_on(workspace: &Path, session: &mut Session, pid: u32, role: &str, name: &str) {
    let path = interface::path_of(session, role, name);
    let (said, _) = session.tool("find_elements", json!({ "role": role, "name": name }));
    let line = said[0].lines().find(|line| line.starts_with(&path));
    let [x, y, width, height] = bounds(line.expect("just found"));
    let windows = windows(Some(pid));
    let side = |side: &str| windows[0]["rect"][side].as_f64().expect("a window");
    let at = [
        side("x") + f64::from(x) + f64::from(width) / 2.0,
        side("y") + f64::from(y) + f64::from(height) / 2.0,
    ]
    .map(|at| at.to_string());
    input(workspace, &["move-to", &at[0], &at[1]]);
    thread::sleep(Duration::from_millis(700));
    input(workspace, &["click"]);
}

/// The agent of `session`, which the person lets look alone in the editor of the process `pid`,
/// proposes a step (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`):
/// neither the level nor the game that the editor plays changes, and the agent presses none of the
/// bar's buttons; the person looks at it, then keeps it, by their clicks, and the step is the
/// agent's, in the played game too.
fn proposes(workspace: &Path, session: &mut Session, pid: u32) {
    let lamp = |session: &mut Session, played: bool| {
        session.tool("drive_played_game", json!({ "played": played }));
        let (said, _) = session.tool("inspect_entity", json!({ "entity": "yard/lamp 1" }));
        said.concat()
    };
    let raised = "\"raised lamp\"";
    let command = "[SetProperty]\nentity = \"yard/lamp 1\"\ncomponent = \"Name\"\npath = \"0\"\n\
                   value = \"raised lamp\"\n";
    lamp(session, false);
    let step = json!({ "title": "Name the lamp", "words": "It is the raised one.", "commands": [command] });
    let (said, _) = session.tool("propose_step", step);
    assert!(said[0].starts_with("proposal 1 waits"), "{said:?}");
    let bar = interface::path_of(session, "Button", "Refuse");
    let press = json!({ "action": "press", "element": bar });
    let (said, result) = session.try_tool("act_on_interface", press);
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(!lamp(session, true).contains(raised), "the played game");
    assert!(!lamp(session, false).contains(raised), "the level");
    thread::sleep(SEEING);
    click_on(workspace, session, pid, "Button", "Show in the view");
    interface::path_of(session, "Button", "Keep");
    // What the view cannot show, a name, in the editor's own words.
    interface::path_of(
        session,
        "Label",
        "Name.0 of “yard/lamp 1”: “lamp 1” → “raised lamp”",
    );
    assert!(!lamp(session, true).contains(raised), "shown, not kept");
    assert!(!lamp(session, false).contains(raised), "shown, not kept");
    let waiting = session.send_tool("read_proposal", json!({ "proposal": 1, "wait": 50 }));
    thread::sleep(SEEING);
    assert!(!session.answered(waiting), "the person looks at it");
    click_on(workspace, session, pid, "Button", "Keep");
    let (said, _) = session.tool_answer(waiting);
    assert!(said[0].starts_with("kept"), "{said:?}");
    assert!(lamp(session, false).contains(raised), "the level");
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("\"Name the lamp\" by agent 1, "),
        "{said:?}"
    );
    let until = Instant::now() + Duration::from_secs(30);
    while !lamp(session, true).contains(raised) {
        assert!(Instant::now() < until, "the played game took no step");
        thread::sleep(Duration::from_millis(200));
    }
}

fn main() {
    let program = built("interface");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets: PathBuf = std::env::args()
        .nth(1)
        .map_or_else(|| workspace.join("target/cooked/examples"), Into::into);
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-attach");
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("the test's folder");
    let (state, log) = (home.join("state"), home.join("interface.log"));
    let running = example(&workspace, &program, &assets, &state, &log);

    // The first agent, allowed this time by the person's keys: Tab to *Allow this time*, which
    // follows *Refuse*, then Enter.
    let (mut first, mut first_server, _) = Session::start(&workspace, "attach-first");
    let address = listed(&mut first, &log);
    let before = prompts(&log);
    let attaching = first.send_tool("attach_program", json!({ "address": address }));
    prompted(&log, before);
    assert!(
        !first.answered(attaching),
        "attached before the person answered"
    );
    keys(&workspace, &["tab", "tab", "enter"]);
    let (said, result) = first.tool_answer(attaching);
    assert_ne!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("attached to interface"), "{said:?}");
    assert!(said[0].contains("look alone"), "told its level: {said:?}");
    // It reads the example, and changes nothing until the person lets it act, from the mark: what
    // it asks opens no prompt.
    first.tool("find_elements", json!({ "role": "Button" }));
    let before = prompts(&log);
    let (said, refused) = presses(&mut first);
    assert!(
        refused && said.contains("the person lets this agent look"),
        "{said}"
    );
    let (said, result) = first.try_tool("run_action", json!({ "name": "switch-theme" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(
        said[0].contains("the person lets this agent look"),
        "{said:?}"
    );
    thread::sleep(SEEING);
    assert_eq!(prompts(&log), before, "a prompt opened");
    click_in_mark(&workspace, running.id(), ACT);
    let until = Instant::now() + Duration::from_secs(30);
    let mut pressed = presses(&mut first);
    while pressed.1 {
        assert!(Instant::now() < until, "it never acted: {}", pressed.0);
        thread::sleep(Duration::from_millis(200));
        pressed = presses(&mut first);
    }
    assert_eq!(pressed.0, "done", "it drives the example");
    // The actions that the program declares are run by their names, and no other.
    for _ in 0..2 {
        let (said, _) = first.tool("run_action", json!({ "name": "switch-theme" }));
        assert!(said[0].starts_with("given to the program"), "{said:?}");
    }
    let (said, result) = first.try_tool("run_action", json!({ "name": "palette.open" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("palette.open"), "{said:?}");
    // As the person could, and no more: what hides the mark is for the tool that starts a program.
    for (tool, params) in [
        ("minimize_game", json!({})),
        ("save_game", json!({ "file": home.join("a save") })),
    ] {
        let (said, result) = first.try_tool(tool, params);
        assert_eq!(result["isError"], json!(true), "{tool}: {said:?}");
        assert!(
            said[0].contains("for the tool that started it alone"),
            "{tool}: {said:?}"
        );
    }
    let marked = captured(&mut first);

    // A second agent waits for the person; the first one's `accept` leaves the prompt as it is,
    // and the person refuses the second: refused at once afterwards, for the run.
    let (mut second, mut second_server, _) = Session::start(&workspace, "attach-second");
    let before = prompts(&log);
    let asking = second.send_tool("attach_program", json!({ "address": address }));
    prompted(&log, before);
    let (said, result) = first.try_tool("act_on_interface", json!({ "action": "accept" }));
    assert_eq!(
        result["isError"],
        json!(true),
        "the prompt is the person's: {said:?}"
    );
    assert!(
        !second.answered(asking),
        "the first agent's accept answered the prompt"
    );
    keys(&workspace, &["tab", "enter"]);
    let (said, result) = second.tool_answer(asking);
    assert_eq!(result["isError"], json!(true), "refused: {said:?}");
    assert!(said[0].contains("refused"), "{said:?}");
    let (said, result) = second.try_tool("attach_program", json!({ "address": address }));
    assert_eq!(result["isError"], json!(true), "refused again: {said:?}");
    assert!(said[0].contains("rest of the program's run"), "{said:?}");

    // The first agent detaches, then attaches again, allowed always, to act: Tab past the three
    // buttons to *Look* and *Act*, Enter to choose it, then Tab to *Always allow this agent*. A
    // grant, which lets it in without a prompt, to act, once the example runs again.
    let (said, _) = first.tool("stop_game", json!({}));
    assert!(said[0].contains("detached"), "{said:?}");
    let before = prompts(&log);
    let attaching = first.send_tool("attach_program", json!({ "address": address }));
    prompted(&log, before);
    keys(&workspace, &["tab", "tab", "tab", "tab", "tab", "enter"]);
    keys(&workspace, &["tab", "tab", "tab", "enter"]);
    let (said, result) = first.tool_answer(attaching);
    assert_ne!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("lets this agent act"), "{said:?}");
    // The mark now offers *Forget this agent* beside *Detach*: a capture that held it would differ.
    assert!(
        captured(&mut first) == marked,
        "a capture holds the mark that names the agent"
    );
    first.tool("stop_game", json!({}));
    stopped(running);
    let running = example(&workspace, &program, &assets, &state, &log);
    let address = listed(&mut first, &log);
    let (said, result) = first.try_tool("attach_program", json!({ "address": address }));
    assert_ne!(
        result["isError"],
        json!(true),
        "the grant let it in again: {said:?}"
    );
    assert!(
        said[0].contains("lets this agent act"),
        "at its level: {said:?}"
    );
    assert_eq!(presses(&mut first), ("done".to_owned(), false));

    // The program ends under the agent: the server tells it, and never attaches again by itself,
    // even to the program running again.
    stopped(running);
    let (said, result) = first.try_tool("find_elements", json!({ "role": "Button" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("attach again"), "{said:?}");
    let running = example(&workspace, &program, &assets, &state, &log);
    listed(&mut first, &log);
    let (said, result) = first.try_tool("find_elements", json!({ "role": "Button" }));
    assert_eq!(
        result["isError"],
        json!(true),
        "not attached again: {said:?}"
    );
    assert!(said[0].contains("no game runs"), "{said:?}");

    stopped(running);
    for server in [&mut first_server, &mut second_server] {
        let _ = server.kill();
        let _ = server.wait();
    }
    lowered_with_the_editor(&workspace, &assets, &home);
    println!(
        "attach: looked, let act, refused, granted, the mark in no capture, \
         lowered in the editor and its game, a step proposed and kept"
    );
}
