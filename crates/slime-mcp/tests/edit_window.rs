//! An agent's session with the editor's window through the engine's MCP server
//! (`docs/adr/0156-the-editors-window-and-its-operations.md`): it starts the `editor` example on a
//! copy of the yard, in a window, lists the operations, makes a step and undoes it by the
//! operation's name, drops a row of the hierarchy before another and undoes it
//! (`docs/adr/0168-rearranging-the-hierarchy.md`), opens the palette by its name and finds it in
//! the window, opens the File menu as a person does, runs `file.save` by name, captures the
//! viewport by its name, which the menu's frames do not draw again and framing a lamp does
//! (`docs/adr/0158-the-viewport.md`), picks the lamp framed in the viewport and nothing in its sky,
//! then nothing of the lamp locked or hidden by the buttons of its row
//! (`docs/adr/0169-the-eye-and-the-lock.md`), shows the viewport's base color by the operation's
//! name, which its settings say (`docs/adr/0159-picking-and-the-selection.md`), shows two viewports
//! and captures the second by its name (`docs/adr/0160-two-viewports-and-blenders-way.md`), moves a
//! panel to another region and drags a border between two (`docs/adr/0172-regions-of-tabs.md`),
//! floats a panel, closes another and opens it again where it was
//! (`docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`),
//! opens another copy of the yard through *Open a level…*, which opens no dialog of the system in a
//! program that a tool started, its path typed
//! (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`), waiting for its layer's
//! dialog to close, seen once
//! (`docs/adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md`),
//! and checks that the editor, left alone, wakes for the end of the first run's hint, and is at
//! rest after it, a panel floating, while a wait for its journal and one for its File menu's item
//! are held, which a step and the menu opened then answer (`docs/adr/0185-rest-checked-in-ci.md`),
//! then quits it by name; started again, it shows the
//! layout that it was left with, which *Reset layout* gives back as the default; and plays the
//! yard in the `world` example, whose interface the interface's tools reach while the game's tools
//! drive it, its world panel opened by its command, then the editor's again
//! (`docs/adr/0165-editing-while-playing.md`).
//!
//! It needs a Wayland compositor, the examples built
//! (`cargo build --example editor --example world`) and the examples' assets cooked, in the
//! directory that its first argument names, or `target/cooked/examples`: `scripts/check.sh` runs it in a headless Yuna with lavapipe, as it
//! runs the `interface` test. It is not in the default run of `cargo test` (`test = false` in
//! Cargo.toml), and has no harness, so that its failures print once.

#[path = "common/interface.rs"]
mod interface;
#[path = "common/journal.rs"]
mod journal;
#[path = "common/rest.rs"]
mod rest;
#[path = "common/session.rs"]
mod session;

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::json;

use interface::{act, after_of, every_element, path_of, until};
use session::{Session, image, server};

/// How many times the viewport drew its image, as its report says.
fn draws(session: &mut Session) -> u64 {
    let (said, _) = session.tool("read_report", json!({ "name": "viewport" }));
    said[0]
        .split("draws = ")
        .nth(1)
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| panic!("no draws in {said:?}"))
}

/// The frame that `game_state` says the editor is at.
fn frame(session: &mut Session) -> u64 {
    let (said, _) = session.tool("game_state", json!({}));
    said[0]
        .strip_prefix("frame ")
        .and_then(|rest| rest.split(',').next())
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| panic!("no frame in {said:?}"))
}

fn main() {
    let server = server();
    let target = server.parent().expect("the target directory");
    let example = target.join(format!("examples/editor{}", std::env::consts::EXE_SUFFIX));
    // The game that the editor's Play runs, beside it.
    let game = target.join(format!("examples/world{}", std::env::consts::EXE_SUFFIX));
    for built in [&example, &game] {
        assert!(
            built.is_file(),
            "{} is not built: `cargo build --example editor --example world` first",
            built.display()
        );
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = std::env::args()
        .nth(1)
        .map_or_else(|| workspace.join("target/cooked/examples"), Into::into);
    // A copy of the yard, and a journal, in the build's own directory of temporary files.
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-edit-window");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    // Two copies of the yard: the first opened, the second through Open a level….
    let original = workspace.join("examples/assets/yard.scene");
    let level = directory.join("yard.scene");
    let other = directory.join("other yard.scene");
    for copy in [&level, &other] {
        fs::copy(&original, copy).expect("the yard copied");
        fs::copy(
            original.with_extension("scene.meta"),
            copy.with_extension("scene.meta"),
        )
        .expect("its metadata copied");
    }
    let command = json!([
        example.to_str().expect("a path of text"),
        "--level",
        level.to_str().expect("a path of text"),
        "--assets",
        assets.to_str().expect("a path of text"),
        "--journal",
        directory
            .join("yard.journal")
            .to_str()
            .expect("a path of text"),
    ]);

    let (mut session, mut child, _) = Session::start(&workspace, "edit-window");
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    let pid = rest::pid(&said[0], &example);
    // The first run, which finds no list of recent levels, tells one hint.
    let hint = path_of(&mut session, "", "finds every operation");
    assert!(hint.starts_with("notifications/"), "{hint}");
    // It goes after its time: left alone meanwhile, the editor wakes for its end, at its deadline,
    // and runs a frame then, between the frames of these two requests, which a run that missed its
    // deadline would not.
    let before = frame(&mut session);
    std::thread::sleep(Duration::from_secs(6));
    let after = frame(&mut session);
    assert!(
        after - before >= 2,
        "the editor ran {} frame as the hint ended",
        after - before
    );
    let said = every_element(&mut session, json!({}));
    assert!(
        !said.iter().any(|text| text.contains("notifications/")),
        "the hint went: {said:?}"
    );
    let (said, _) = session.tool("list_actions", json!({ "text": "palette" }));
    assert!(
        said[0].contains("view.palette — Find an operation: "),
        "{said:?}"
    );
    // A step, then undone by the operation's name, as Ctrl+Z or the Edit menu undoes it.
    session.tool(
        "edit",
        json!({
            "label": "Light the yard",
            "commands": [
                "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n\n[Create.components]\nName = \"torch\"\n",
            ],
        }),
    );
    let status = path_of(&mut session, "Status", "1 step not written");
    assert!(status.starts_with("editor/window/status/"), "{status}");
    let (said, _) = session.tool("run_action", json!({ "name": "edit.undo" }));
    assert!(said[0].ends_with(", made by you"), "{said:?}");
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("steps undone, the next to redo first: \"Light the yard\""),
        "{said:?}"
    );
    // The history panel names the agent beside its step.
    path_of(
        &mut session,
        "Button",
        "Light the yard, by agent edit-window",
    );
    // Undone, the level is its file again.
    path_of(&mut session, "Status", "all written");
    // A row of the hierarchy dropped before another, as an agent drops it, by the paths of the
    // row's name and of the other row: one step, undone.
    let dragged = path_of(&mut session, "TreeItem", "lamp 2");
    let onto = path_of(&mut session, "TreeItem", "lamp 1");
    act(
        &mut session,
        "drop",
        &format!("{dragged}/content/name"),
        json!({ "onto": onto, "at": 0.1 }),
    );
    path_of(&mut session, "Status", "1 step not written");
    let (said, _) = session.tool("editor_history", json!({}));
    // The agent's, which acted through the interface.
    assert!(
        said[0].contains("\"Move in the hierarchy\" by agent 1, ")
            && said[0].contains("\nagent 1: \"edit-window\" "),
        "{said:?}"
    );
    let (said, _) = session.tool("run_action", json!({ "name": "edit.undo" }));
    assert!(said[0].ends_with(", made by you"), "{said:?}");
    path_of(&mut session, "Status", "all written");
    // The window's operations run in the window: the palette, found by its field.
    let (said, _) = session.tool("run_action", json!({ "name": "view.palette" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    let field = path_of(&mut session, "SearchInput", "command");
    assert!(field.starts_with("palette/"), "{field}");
    session.tool("act_on_interface", json!({ "action": "cancel" }));
    // The File menu, opened as a person opens it, lists its operations with their shortcuts.
    let file = path_of(&mut session, "MenuItem", "File");
    act(&mut session, "press", &file, json!({}));
    let save = path_of(&mut session, "MenuItem", "Save");
    assert!(save.starts_with("menu/"), "{save}");
    act(&mut session, "press", &save, json!({}));
    let (said, _) = session.tool("editor_history", json!({}));
    let (logged, _) = session.tool("read_logs", json!({}));
    assert!(
        logged
            .iter()
            .any(|line| line.contains(&format!("an agent pressed {save:?} in the interface"))),
        "{logged:?}"
    );
    assert!(
        said[0].contains("steps that the level's file does not hold: 0;"),
        "the menu's Save wrote the level: {said:?}"
    );
    path_of(&mut session, "Status", "all written");
    // The viewport, captured by its name once the yard's meshes have loaded, which the editor
    // draws again only when what it shows changes: the frames of a menu opened and closed leave
    // it as it is; framing a lamp draws it again, closer.
    let captured = until(
        "the yard loaded in the viewport",
        || {
            let first = image(&session.tool("capture", json!({ "view": "viewport" })).1);
            let second = image(&session.tool("capture", json!({ "view": "viewport" })).1);
            (first == second).then_some(first)
        },
        Option::is_some,
    )
    .expect("found above");
    let (width, height, yard) = captured;
    assert!(width > 400 && height > 300, "{width} × {height}");
    let drawn = draws(&mut session);
    let file = path_of(&mut session, "MenuItem", "File");
    act(&mut session, "press", &file, json!({}));
    path_of(&mut session, "MenuItem", "Save");
    session.tool("act_on_interface", json!({ "action": "cancel" }));
    assert_eq!(
        draws(&mut session),
        drawn,
        "the menu drew the viewport again"
    );
    let (said, _) = session.tool("select", json!({ "selection": ["yard/lamp 1"] }));
    assert_eq!(said, ["done"]);
    let (said, _) = session.tool("run_action", json!({ "name": "view.frame_selection" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    let (_, captured) = session.tool("capture", json!({ "view": "viewport" }));
    assert_ne!(
        image(&captured).2,
        yard,
        "framing the lamp changed the view"
    );
    assert!(draws(&mut session) > drawn);
    // Picked in the viewport: the lamp framed in its middle, nothing in the sky at its top.
    let (picked, _) = session.tool(
        "pick",
        json!({ "view": "viewport", "x": width / 2, "y": height / 2 }),
    );
    assert!(picked[0].starts_with("yard/lamp 1"), "{picked:?}");
    let (sky, _) = session.tool(
        "pick",
        json!({ "view": "viewport", "x": width / 2, "y": 2 }),
    );
    assert_eq!(sky, ["nothing is picked there"]);
    // The lamp's row locked, then hidden, by its buttons, found by their names, as a person presses
    // them: locked, the lamp is drawn but not picked; hidden, the floor behind it is; unlocked and
    // shown, it is picked again (`docs/adr/0169-the-eye-and-the-lock.md`).
    let lamp = path_of(&mut session, "TreeItem", "lamp 1");
    let middle = json!({ "view": "viewport", "x": width / 2, "y": height / 2 });
    for (part, pressed, picked) in [
        ("lock", "unlock", "nothing is picked there"),
        ("eye", "show", "yard/sample/floor"),
    ] {
        let button = format!("{lamp}/content/{part}");
        act(&mut session, "press", &button, json!({}));
        assert_eq!(path_of(&mut session, "Button", pressed), button);
        let (said, _) = session.tool("pick", middle.clone());
        assert!(said[0].starts_with(picked), "{pressed}: {said:?}");
        act(&mut session, "press", &button, json!({}));
        until(
            "the lamp picked again",
            || session.tool("pick", middle.clone()).0,
            |picked| picked[0].starts_with("yard/lamp 1"),
        );
    }
    // The View menu's modes, by their operations' names, as the viewport's settings say.
    let (said, _) = session.tool("run_action", json!({ "name": "view.shade_base_color" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    let shading = until(
        "the base color's mode",
        || session.tool("game_state", json!({})).0,
        |state| state[0].contains("debug = \"BaseColor\""),
    );
    assert!(
        shading[0].contains("view `viewport`, its settings:"),
        "{shading:?}"
    );
    let (said, _) = session.tool("run_action", json!({ "name": "view.shade_lit" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    // Two viewports, the second captured and reported by its name, then one again
    // (`docs/adr/0160-two-viewports-and-blenders-way.md`).
    let (said, _) = session.tool("run_action", json!({ "name": "view.split" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    let second = until(
        "the second viewport drawn",
        || session.try_tool("capture", json!({ "view": "viewport 2" })),
        |(_, result)| result["isError"] != json!(true),
    );
    let (width, _, _) = image(&second.1);
    assert!(width > 200, "{width}");
    let (said, _) = session.tool("read_report", json!({ "name": "viewport 2" }));
    assert!(said[0].contains("draws = "), "{said:?}");
    let (said, _) = session.tool("run_action", json!({ "name": "view.split" }));
    assert!(said[0].starts_with("given"), "{said:?}");
    // The panels in regions of tabs (`docs/adr/0172-regions-of-tabs.md`): the history moved by its
    // operation's name to the window's right edge, where its tab shows, and the border between the
    // left column and the rest given a share, as a person drags it.
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "view.move_panel", "arguments": { "panel": "history", "to": "right" } }),
    );
    assert!(said[0].starts_with("given"), "{said:?}");
    let tab = path_of(&mut session, "Tab", "History");
    assert_eq!(
        tab,
        "editor/window/dock/split hierarchy/stack history/tabs/history"
    );
    let border = path_of(&mut session, "Splitter", "between Hierarchy and Viewport");
    act(
        &mut session,
        "set_value",
        &border,
        json!({ "value": "0.4" }),
    );
    until(
        "the border moved",
        || {
            let border = json!({ "role": "Splitter", "name": "between Hierarchy and Viewport" });
            session.tool("find_elements", border).0
        },
        |said| {
            said[0]
                .split("holding \"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .and_then(|share| share.parse::<f32>().ok())
                .is_some_and(|share| (share - 0.4).abs() < 0.001)
        },
    );
    // A panel floated, and another closed and opened again where it was
    // (`docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`).
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "view.move_panel", "arguments": { "panel": "console", "to": "float" } }),
    );
    assert!(said[0].starts_with("given"), "{said:?}");
    let floating = path_of(&mut session, "Pane", "Console");
    assert!(floating.starts_with("floating console/"), "{floating}");
    let components = path_of(&mut session, "Tab", "Components");
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "view.close_panel", "arguments": { "panel": "components" } }),
    );
    assert!(said[0].starts_with("given"), "{said:?}");
    until(
        "the components closed",
        || {
            let tab = json!({ "role": "Tab", "name": "Components" });
            session.tool("find_elements", tab).0
        },
        |said| said.iter().all(|text| !text.contains(" — ")),
    );
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "view.open_panel", "arguments": { "panel": "components" } }),
    );
    assert!(said[0].starts_with("given"), "{said:?}");
    assert_eq!(path_of(&mut session, "Tab", "Components"), components);
    // Open a level…, from the File menu: a program that a tool started opens no dialog of the
    // system, which the agent could not see, and its layer waits for the path, typed.
    let file = path_of(&mut session, "MenuItem", "File");
    act(&mut session, "press", &file, json!({}));
    let choose = path_of(&mut session, "MenuItem", "Open a level");
    act(&mut session, "press", &choose, json!({}));
    path_of(&mut session, "Label", "Type the level's path");
    let field = path_of(&mut session, "TextInput", "Level's path");
    assert!(field.starts_with("choose/"), "{field}");
    // The layer's dialog waited for until it closes, seen once
    // (`docs/adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md`):
    // present, it is given at once; its absence from that answer is held until the path typed
    // closes it, beside the journal's wait below; from the answer of its absence, nothing more.
    let (said, _) = session.tool(
        "wait_for_elements",
        json!({ "role": "Dialog", "name": "Open a level", "seconds": 5 }),
    );
    assert!(!said[0].contains("nothing met"), "{said:?}");
    assert!(
        said[0]
            .lines()
            .any(|line| line.starts_with("choose/") && line.contains("— Dialog")),
        "{said:?}"
    );
    let opened = after_of(&said);
    let closing = session.send_tool(
        "wait_for_elements",
        json!({ "role": "Dialog", "name": "Open a level", "absent": true, "after": opened, "seconds": 30 }),
    );
    let other = other.to_str().expect("a path of text");
    // A wait from the journal's end, held while the other level opens, is answered stale
    // (`docs/adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md`).
    let end = journal::end(&mut session);
    let waiting = session.send_tool("editor_journal", json!({ "cursor": end, "wait": 30 }));
    // So that the editor holds the waits before the level opens.
    std::thread::sleep(Duration::from_millis(500));
    assert!(!session.answered(closing), "the dialog is open");
    act(&mut session, "set_value", &field, json!({ "value": other }));
    path_of(&mut session, "Label", other);
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(said[0].contains("other yard.scene"), "{said:?}");
    let (said, result) = session.tool_answer(waiting);
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("list it again from its start"), "{said:?}");
    let (said, _) = session.tool_answer(closing);
    assert!(!said[0].contains("nothing met"), "{said:?}");
    assert!(said[0].ends_with("no element matches"), "{said:?}");
    let closed = after_of(&said);
    let (said, _) = session.tool(
        "wait_for_elements",
        json!({ "role": "Dialog", "name": "Open a level", "absent": true, "after": closed, "seconds": 1 }),
    );
    assert!(
        said[0].starts_with(&format!("after: {closed} (nothing met the wait within 1 s")),
        "seen once: {said:?}"
    );
    // Left alone, a panel floating, once the menu's closing transition has ended, the editor is at
    // rest: none of its threads wakes in ten seconds, so it runs no frame, while an agent waits
    // for its journal's next entry, which a step then gives, and another for the File menu's
    // item, which opening the menu then gives. The waits, of the tool's most, outlast the watch,
    // which ends within 41 s.
    let floating = path_of(&mut session, "Pane", "Console");
    assert!(floating.starts_with("floating console/"), "{floating}");
    let file = path_of(&mut session, "MenuItem", "File");
    let end = journal::end(&mut session);
    let waiting = session.send_tool("editor_journal", json!({ "cursor": end, "wait": 50 }));
    let menu = session.send_tool(
        "wait_for_elements",
        json!({ "role": "MenuItem", "name": "Open a level" }),
    );
    if let Err(woke) = rest::at_rest(pid, Duration::from_secs(30)) {
        panic!("the editor is not at rest: {woke}");
    }
    assert!(!session.answered(waiting), "the journal's wait answered");
    assert!(!session.answered(menu), "the interface's wait answered");
    act(&mut session, "press", &file, json!({}));
    let (said, _) = session.tool_answer(menu);
    assert!(!said[0].contains("nothing met"), "{said:?}");
    assert!(
        said[0]
            .lines()
            .any(|line| line.starts_with("menu/") && line.contains("— MenuItem")),
        "{said:?}"
    );
    session.tool("act_on_interface", json!({ "action": "cancel" }));
    let (said, _) = session.tool(
        "edit",
        json!({
            "label": "Move the lamp",
            "commands": [
                "[SetProperty]\nentity = \"yard/lamp 1\"\ncomponent = \"Transform\"\npath = \"translation.x\"\nvalue = 6.0\n"
            ],
        }),
    );
    assert_eq!(said, ["done"]);
    let (said, result) = session.tool_answer(waiting);
    assert_ne!(result["isError"], json!(true), "{said:?}");
    assert!(
        said.last()
            .is_some_and(|page| page.contains("label = \"Move the lamp\"")),
        "{said:?}"
    );
    // Quit by its name: the window closes at once.
    let (said, _) = session.tool("run_action", json!({ "name": "file.quit" }));
    assert!(said[0].starts_with("started"), "{said:?}");
    let ended = until(
        "the editor's end",
        || session.try_tool("game_state", json!({})).0,
        |said| {
            said.first()
                .is_some_and(|text| text.contains("the game ended"))
        },
    );
    assert!(ended[0].contains("exit status: 0"), "{ended:?}");
    // Started again, it shows the layout as it was left, kept in the state directory of the
    // session's own, which no agent resets.
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    assert_eq!(path_of(&mut session, "Tab", "History"), tab);
    let floating = path_of(&mut session, "Pane", "Console");
    assert!(floating.starts_with("floating console/"), "{floating}");
    let (said, result) = session.try_tool("run_action", json!({ "name": "view.reset_layout" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("the person's alone"), "{said:?}");
    assert_eq!(
        path_of(&mut session, "Tab", "History"),
        tab,
        "left as it was"
    );
    // Played, the game that the editor plays is reached by the interface's tools too while the
    // game's tools drive it, and the editor's interface again once they drive the editor
    // (`docs/adr/0165-editing-while-playing.md`).
    let (said, _) = session.tool("run_action", json!({ "name": "play.start" }));
    assert!(said[0].starts_with("started"), "{said:?}");
    // Play builds the game first, then starts it in its own window: up to a minute on lavapipe, as
    // the headless session gives it.
    let started = std::time::Instant::now();
    let driven = loop {
        let (said, result) = session.try_tool("drive_played_game", json!({ "played": true }));
        if result["isError"] != json!(true) {
            break said;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the game that the editor plays: {said:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(
        driven[0].contains("drive the game that the editor plays"),
        "{driven:?}"
    );
    // The action `world` opens the `world` example's world panel, in its dev overlay, as F2 does:
    // the game's own, where the editor's are listed all along.
    let (said, _) = session.tool("run_action", json!({ "name": "world", "played": true }));
    assert_eq!(said[0], "the game that the editor plays:");
    assert!(said[1].starts_with("given"), "{said:?}");
    let (said, _) = session.tool("list_actions", json!({ "text": "play.stop" }));
    assert!(said[0].contains("play.stop — Stop: "), "{said:?}");
    assert_eq!(path_of(&mut session, "Pane", "World"), "world/panel");
    let in_game = every_element(&mut session, json!({}));
    assert!(
        !in_game.iter().any(|line| line.starts_with("editor/")),
        "the game's interface, not the editor's: {in_game:?}"
    );
    session.tool("drive_played_game", json!({ "played": false }));
    // What was meant for the game never reaches the editor in its place: it still runs below.
    let quit = json!({ "name": "file.quit", "played": true });
    let (said, result) = session.try_tool("run_action", quit);
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("drive no game"), "{said:?}");
    let in_editor = every_element(&mut session, json!({ "role": "MenuBar" }));
    assert!(
        in_editor.iter().any(|line| line.starts_with("editor/")),
        "the editor's interface again: {in_editor:?}"
    );
    let (said, _) = session.tool("run_action", json!({ "name": "play.stop" }));
    assert!(said[0].starts_with("started"), "{said:?}");
    let (said, _) = session.tool("run_action", json!({ "name": "file.quit" }));
    assert!(said[0].starts_with("started"), "{said:?}");
    until(
        "the editor's second end",
        || session.try_tool("game_state", json!({})).0,
        |said| {
            said.first()
                .is_some_and(|text| text.contains("the game ended"))
        },
    );

    drop(session);
    let status = child.wait().expect("the server ends");
    assert!(status.success(), "the server ended with {status}");
    let _ = fs::remove_dir_all(&directory);
    println!("test edit_window ... ok");
}
