//! An agent's session, played by this test: it speaks the Model Context Protocol to the engine's MCP
//! server on its standard input and output, starts *Hunna Wood* through it, pauses it, draws its
//! view without shadows, without anti-aliasing and at half its size, steps it, reads the hero,
//! changes a value, walks the hero with a scripted key, saves and loads its run, opens the dev
//! overlay's panels, sets the speed of game time with one's slider and the hero's direction with
//! the world panel, captures the game's image, picks the hero in it, finds it at rest while paused, waits for its world
//! panel to close as a command closes it, then finds it at rest hidden, its game time running,
//! reads its log and stops it (`docs/adr/0122-the-development-channel.md`,
//! `docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`,
//! `docs/adr/0185-rest-checked-in-ci.md`, `docs/adr/0187-a-hidden-window-at-rest.md`).
//!
//! It needs a Wayland compositor, the game built (`cargo build -p hunnawood`) beside the server and
//! its zone cooked in `target/cooked/hunnawood`: `scripts/check.sh` runs it in a headless Yuna
//! with lavapipe, as it runs the windowed lifecycle test (ADR-0024). It is not in the default run of
//! `cargo test` (`test = false` in Cargo.toml), and has no harness, so that its failures print once.

#[path = "common/interface.rs"]
#[expect(dead_code, reason = "this session reads no whole list of elements")]
mod interface;
#[path = "common/rest.rs"]
mod rest;
#[path = "common/session.rs"]
mod session;

use std::path::Path;
use std::time::Duration;

use serde_json::json;

use interface::{act, path_of, until};
use session::{Session, image, server};

fn main() {
    let server = server();
    let target = server.parent().expect("the target directory");
    let game = target.join(format!("hunnawood{}", std::env::consts::EXE_SUFFIX));
    assert!(
        game.is_file(),
        "{} is not built: `cargo build -p hunnawood` first",
        game.display()
    );
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cooked = workspace.join("target/cooked/hunnawood");
    // In the build's own directory of temporary files, never the player's save; a run before this one
    // may have left it, with its lock.
    let save = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-drive.toml");
    let lock = save.with_extension("toml.lock");
    for file in [&save, &lock] {
        let _ = std::fs::remove_file(file);
    }

    let (mut session, mut child, initialized) = Session::start(&workspace, "drive");
    assert!(
        initialized["capabilities"]["tools"].is_object(),
        "{initialized}"
    );
    assert_eq!(initialized["serverInfo"]["name"], json!("slime-mcp"));
    let tools = session.call("tools/list", json!({}));
    let names: Vec<&str> = tools["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for name in [
        "start_game",
        "minimize_game",
        "pause",
        "step",
        "inspect_entity",
        "set_property",
        "capture",
        "set_view_settings",
        "read_report",
        "pick",
        "save_game",
        "load_game",
    ] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }

    let command = json!([
        game.to_str().expect("a path of text"),
        "--new",
        "--save",
        save.to_str().expect("a path of text"),
        "--assets",
        cooked.to_str().expect("a path of text"),
    ]);
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("hunnawood runs"), "{said:?}");
    let pid = rest::pid(&said[0], &game);
    session.tool("pause", json!({}));
    // Each request waits for a frame, and a frame of the zone with its shadows takes 13 to 30 s on
    // a CPU driver: the view draws without them, without anti-aliasing and at half its size, as an
    // agent that does not look at the image would set it. The game's own runs draw it whole.
    for (path, value) in [
        ("shadows", "false"),
        ("anti_aliasing", "\"Off\""),
        ("render_scale", "0.5"),
    ] {
        let (said, _) = session.tool(
            "set_view_settings",
            json!({ "view": "hero", "path": path, "value": value }),
        );
        assert_eq!(said, ["done"], "{path}");
    }
    let (hero, _) = session.tool("inspect_entity", json!({ "entity": "hero" }));
    assert!(
        hero[0].contains("[Transform]") && hero[0].contains("[hunnawood::Look]"),
        "{hero:?}"
    );
    session.tool(
        "set_property",
        json!({ "entity": "hero", "component": "hunnawood::Look", "path": "yaw", "value": "1.0" }),
    );
    let (hero, _) = session.tool("inspect_entity", json!({ "entity": "hero" }));
    assert!(hero[0].contains("yaw = 1.0"), "{hero:?}");
    // The game holds its time while its zone loads; steps asked for while paused run all the same:
    // W held for 30 steps walks the hero.
    let place = |hero: &[String]| {
        let transform = hero[0].split("[Transform]").nth(1).expect("a transform");
        transform
            .lines()
            .find(|line| line.starts_with("translation"))
            .map(str::to_owned)
    };
    let before = place(&hero);
    session.tool("press_key", json!({ "key": "KeyW" }));
    session.tool("step", json!({ "steps": 30 }));
    session.tool("release_key", json!({ "key": "KeyW" }));
    let (walked, _) = session.tool("inspect_entity", json!({ "entity": "hero" }));
    assert_ne!(place(&walked), before, "the hero walked: {walked:?}");
    // Saved there, to a file of the test's own, moved, then loaded: the hero is back where it was
    // saved. Moved by a command rather than walked: each request waits for a frame, which costs
    // seconds on a CPU driver.
    let saved = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-drive-saved.toml");
    let _ = std::fs::remove_file(&saved);
    let file = json!({ "file": saved.to_str().expect("a path of text") });
    session.tool("save_game", file.clone());
    assert!(saved.is_file(), "saved");
    session.tool(
        "set_property",
        json!({ "entity": "hero", "component": "Transform", "path": "translation.x", "value": "40.0" }),
    );
    session.tool("load_game", file);
    let (loaded, _) = session.tool("inspect_entity", json!({ "entity": "hero" }));
    assert_eq!(place(&loaded), place(&walked), "{loaded:?}");
    // The dev overlay, its panels opened by the actions that F1 and F2 run: its statistics'
    // slider sets the speed of game time; its world panel, filtered by name, selects the hero, whose
    // field of the direction it looks in, in degrees, changes it through a command.
    for panel in ["statistics", "world"] {
        let (said, _) = session.tool("run_action", json!({ "name": panel }));
        assert!(said[0].starts_with("given"), "{panel}: {said:?}");
    }
    let slider = path_of(&mut session, "Slider", "game time");
    act(&mut session, "set_value", &slider, json!({ "value": "2" }));
    until(
        "the speed that the slider set",
        || session.tool("game_state", json!({})).0,
        |state| state[0].contains("at a speed of 2;"),
    );
    let filter = path_of(&mut session, "SearchInput", "filter by name");
    act(
        &mut session,
        "set_value",
        &filter,
        json!({ "value": "hero" }),
    );
    let row = path_of(&mut session, "Button", "hero");
    act(&mut session, "press", &row, json!({}));
    let yaw = path_of(&mut session, "SpinButton", "yaw");
    act(&mut session, "set_value", &yaw, json!({ "value": "90" }));
    until(
        "the direction that the world panel set",
        || {
            session
                .tool("inspect_entity", json!({ "entity": "hero" }))
                .0
        },
        |hero| hero[0].contains("yaw = 1.5707"),
    );
    let (state, _) = session.tool("game_state", json!({}));
    assert!(state[0].contains("paused"), "{state:?}");
    let (_, captured) = session.tool("capture", json!({}));
    let (width, height, pixels) = image(&captured);
    assert!(width > 0 && height > 0);
    // The zone drawn, not a cleared image: many colors.
    let colors: std::collections::HashSet<&[u8]> = pixels.chunks(4).collect();
    assert!(colors.len() > 1000, "{} colors", colors.len());
    // The camera looks at the hero's shoulders: what the middle of its view draws is the hero, or
    // part of it (`docs/rules/engine/presentation.md`).
    let (picked, _) = session.tool(
        "pick",
        json!({ "view": "hero", "x": width / 2, "y": height / 2 }),
    );
    assert!(picked[0].starts_with("hero"), "{picked:?}");
    // Paused, its zone drawn and its overlay's panels open, the game is at rest: none of its
    // threads wakes in ten seconds, so it draws nothing. A frame of the zone takes seconds on a CPU
    // driver: the last one asked may still run.
    if let Err(woke) = rest::at_rest(pid, Duration::from_secs(60)) {
        panic!("the game paused is not at rest: {woke}");
    }
    // Paused, the game runs a frame only when asked: a wait for the world panel to close is
    // answered by the check after the frame's drawing, where the overlay frames its interface, in
    // the frame of the command that closes it
    // (`docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`).
    let closing = session.send_tool(
        "wait_for_elements",
        json!({ "role": "Pane", "name": "World", "absent": true, "seconds": 30 }),
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(!session.answered(closing), "the world panel is open");
    let (said, _) = session.tool("run_action", json!({ "name": "world" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    let (said, _) = session.tool_answer(closing);
    assert!(!said[0].contains("nothing met"), "{said:?}");
    assert!(said[0].ends_with("no element matches"), "{said:?}");
    // Hidden, its game time running, the game is at rest too: its window waits for the
    // compositor's signal, which neither Yuna nor Weston gives a minimized window, and wakes on no
    // schedule of its own (`docs/adr/0187-a-hidden-window-at-rest.md`). In the series of compositors, with
    // `SLIME_SERIES` set, the test tells what it found, which scripts/compositors.sh compares with
    // docs/compositors.md, and watches from 5 s after the minimizing, past a new state that a
    // compositor may give a minimized window seconds later, as that table says of Mutter.
    let (said, _) = session.tool("minimize_game", json!({}));
    assert_eq!(said, ["done"]);
    session.tool("resume", json!({}));
    let series = std::env::var_os("SLIME_SERIES").is_some();
    if series {
        std::thread::sleep(Duration::from_secs(5));
    }
    match rest::at_rest(pid, Duration::from_secs(60)) {
        Ok(()) => println!("minimized: at rest"),
        Err(woke) if series => {
            let found = if woke.contains("never still") {
                "draws its frames"
            } else {
                "wakes now and then"
            };
            println!("minimized: {found}\n{woke}");
        }
        Err(woke) => panic!("the game hidden is not at rest: {woke}"),
    }
    let (lines, _) = session.tool("read_logs", json!({}));
    assert!(lines[0].contains("development channel"), "{lines:?}");
    let (stopped, _) = session.tool("stop_game", json!({}));
    assert!(stopped[0].contains("the game ended"), "{stopped:?}");

    drop(session);
    let status = child.wait().expect("the server ends with its input");
    assert!(status.success(), "{status}");
    for file in [&save, &lock, &saved] {
        let _ = std::fs::remove_file(file);
    }
    println!("test drive ... ok");
}
