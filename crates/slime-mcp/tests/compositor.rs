//! How the editor's window adapts to a compositor of the series
//! (`docs/adr/0195-a-series-of-headless-compositors.md`): it starts the `editor` example on a copy
//! of the yard through the engine's MCP server and, where the compositor takes input, moves the
//! pointer into the window, which then shows a cursor, types a text into the palette's field, and
//! makes a round trip through the system's clipboard: the text selected and copied with Ctrl+A and
//! Ctrl+C, the field emptied with Backspace, then the text pasted with Ctrl+V, as a person types
//! them, through the compositor. The person's keys do it all, since an agent does nothing to a
//! window while the person types in one of its fields: the session checks that too.
//!
//! `scripts/compositors.sh` runs it in each compositor of the series, with `WAYLAND_DEBUG` set,
//! so that the editor's log holds the protocols that it used: the script reads them there, in a
//! copy that this test keeps and names, since the server removes the log with the game. It
//! gives input through `scripts/compositor-input.py`, which the script serves on the socket
//! that `SLIME_COMPOSITOR_INPUT` names; without it, it makes no round trip, and says so. It
//! prints what it found, one line each, `clipboard: …`, for the script's report.
//!
//! It needs the example built (`cargo build --example editor`) and the examples' assets cooked, in
//! the directory that its first argument names, or `target/cooked/examples`. It is not in the
//! default run of `cargo test` (`test = false` in Cargo.toml), and has no harness, so that its
//! failures print once.

#[path = "common/interface.rs"]
#[expect(dead_code, reason = "this session reads no whole list of elements")]
mod interface;
#[path = "common/session.rs"]
#[expect(dead_code, reason = "this session reads no image")]
mod session;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

use serde_json::json;

use interface::{act, path_of};
use session::{Session, server};

/// The text that goes through the clipboard, with a space, and the keys that type it, among those
/// that `scripts/compositor-input.py` knows.
const COPIED: &str = "a sac";
const COPIED_KEYS: [&str; 5] = ["a", "space", "s", "a", "c"];

/// Gives the compositor a person's input, through the tool of its family.
fn input(workspace: &Path, arguments: &[&str]) {
    let status = Command::new(workspace.join("scripts/compositor-input.py"))
        .args(arguments)
        .status()
        .expect("scripts/compositor-input.py runs");
    assert!(status.success(), "input {arguments:?}: {status}");
}

/// What the field at `path` holds, as `find_elements` tells it.
fn holding(session: &mut Session, path: &str) -> String {
    let (said, _) = session.tool("find_elements", json!({ "role": "SearchInput" }));
    let field = said
        .iter()
        .flat_map(|text| text.lines())
        .find(|line| line.starts_with(path))
        .unwrap_or_else(|| panic!("no field {path} in {said:?}"));
    field
        .split_once("holding \"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or_else(String::new, |(text, _)| text.to_owned())
}

/// What the field at `path` holds once it holds `text`, which the keys typed through the compositor
/// give it at the frames after; what it holds at the end if that is not so within 3 s.
fn once_holding(session: &mut Session, path: &str, text: &str) -> String {
    let mut held = holding(session, path);
    for _ in 0..30 {
        if held == text {
            break;
        }
        thread::sleep(Duration::from_millis(100));
        held = holding(session, path);
    }
    held
}

fn main() {
    let server = server();
    let target = server.parent().expect("the target directory");
    let example = target.join(format!("examples/editor{}", std::env::consts::EXE_SUFFIX));
    assert!(
        example.is_file(),
        "{} is not built: `cargo build --example editor` first",
        example.display()
    );
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = std::env::args()
        .nth(1)
        .map_or_else(|| workspace.join("target/cooked/examples"), Into::into);
    let takes_input = std::env::var_os("SLIME_COMPOSITOR_INPUT").is_some();
    // A copy of the yard, and a journal, in the build's own directory of temporary files.
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-compositor");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    let original = workspace.join("examples/assets/yard.scene");
    let level = directory.join("yard.scene");
    fs::copy(&original, &level).expect("the yard copied");
    fs::copy(
        original.with_extension("scene.meta"),
        level.with_extension("scene.meta"),
    )
    .expect("its metadata copied");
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

    let (mut session, mut child, _) = Session::start(&workspace, "compositor");
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    let log = said[0]
        .split_once("its log in ")
        .map(|(_, log)| log.trim())
        .unwrap_or_else(|| panic!("no log in {said:?}"));
    path_of(&mut session, "Status", "all written");

    if !takes_input {
        println!("clipboard: not run, no input");
    } else {
        // Into the window, which a compositor places in the middle of its output or from its
        // corner, wide enough to hold the middle: the window then shows a cursor.
        input(&workspace, &["move-to", "960", "540"]);
        let (said, _) = session.tool("run_action", json!({ "name": "view.palette" }));
        assert!(said[0].starts_with("given"), "{said:?}");
        let field = path_of(&mut session, "SearchInput", "command");
        // The keys typed through the compositor reach the field: without them, a paste that brings
        // nothing would say nothing of the clipboard.
        act(&mut session, "focus", &field, json!({}));
        for key in COPIED_KEYS {
            input(&workspace, &["key", key]);
        }
        let typed = once_holding(&mut session, &field, COPIED);
        assert_eq!(typed, COPIED, "the keys typed did not reach the field");
        // From the person's first key, the field is theirs.
        let (refused, _) = session.try_tool(
            "act_on_interface",
            json!({ "action": "set_value", "element": field, "value": "" }),
        );
        assert!(
            refused[0].contains("the person is typing in a field"),
            "{refused:?}"
        );
        input(&workspace, &["key", "ctrl+a"]);
        input(&workspace, &["key", "ctrl+c"]);
        input(&workspace, &["key", "backspace"]);
        let emptied = once_holding(&mut session, &field, "");
        assert_eq!(emptied, "", "Backspace did not empty the field");
        input(&workspace, &["key", "ctrl+v"]);
        // The paste reaches the field at the frame after the keys; none comes without a clipboard,
        // which a compositor that gives no protocol of the clipboard's managers leaves the
        // editor (docs/debt.md).
        let pasted = once_holding(&mut session, &field, COPIED);
        if pasted.is_empty() {
            println!("clipboard: nothing pasted");
        } else {
            assert_eq!(pasted, COPIED);
            println!("clipboard: round trip");
        }
    }

    // Before the game stops: its log goes with it.
    let kept = directory.join("editor.log");
    fs::copy(log, &kept).expect("the editor's log copied");
    println!("log: {}", kept.display());

    let (stopped, _) = session.tool("stop_game", json!({}));
    assert!(stopped[0].contains("the game ended"), "{stopped:?}");
    drop(session);
    let status = child.wait().expect("the server ends with its input");
    assert!(status.success(), "{status}");
    println!("test compositor ... ok");
}
