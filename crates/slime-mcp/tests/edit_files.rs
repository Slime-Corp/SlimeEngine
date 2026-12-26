//! An agent's session that splits a level into several files through the engine's MCP server
//! (`docs/adr/0362-levels-of-several-files.md`,
//! `docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`): it starts
//! the `editor` example on a copy of the examples' yard, makes two files of the level by the
//! operation's name, moves the lamps there in one step, saves, and reads the three files, the
//! yard's comments kept; plays the level before any of it is cooked, in the `world` example;
//! changes a lamp and saves its file alone; stops the editor and opens the level again, whole; then
//! makes a file more and undoes it, once saved.
//!
//! It needs what `tests/edit.rs` needs, and is run as it is.

#[path = "common/session.rs"]
#[expect(dead_code, reason = "this session reads no image")]
mod session;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;

use session::{Session, server};

fn main() {
    let server = server();
    let target = server.parent().expect("the target directory");
    let suffix = std::env::consts::EXE_SUFFIX;
    let example = target.join(format!("examples/editor{suffix}"));
    for built in [&example, &target.join(format!("examples/world{suffix}"))] {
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
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-edit-files");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    for file in ["yard.scene", "yard.scene.meta"] {
        let original = workspace.join("examples/assets").join(file);
        fs::copy(original, directory.join(file)).expect("copied");
    }
    let path = |file: &str| directory.join(file).display().to_string();
    let read = |file: &str| {
        fs::read_to_string(directory.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    };
    let command = json!([
        example.to_str().expect("a path of text"),
        "--headless",
        "--level",
        path("yard.scene"),
        "--assets",
        assets.to_str().expect("a path of text"),
        "--journal",
        path("yard.journal"),
    ]);
    let (mut session, mut child, _) = Session::start(&workspace, "edit-files");
    session.tool("start_game", json!({ "command": command }));

    let new_part = |session: &mut Session, name: &str| {
        let made = json!({ "name": "file.new_part", "arguments": { "name": name } });
        let (said, _) = session.tool("run_action", made);
        assert_eq!(said, ["done"], "{name}");
    };
    new_part(&mut session, "north");
    new_part(&mut session, "south");
    let moved: Vec<String> = [
        ("1", "north"),
        ("2", "north"),
        ("3", "south"),
        ("4", "south"),
    ]
    .iter()
    .map(|(lamp, file)| {
        format!("[Reparent]\nentity = \"yard/lamp {lamp}\"\nparent = \"yard\"\nfile = \"{file}\"\n")
    })
    .collect();
    session.tool(
        "edit",
        json!({ "label": "Split the yard", "commands": moved }),
    );
    let (said, _) = session.tool("editor_history", json!({}));
    for file in ["north", "south"] {
        let line = format!("\nfile {file:?}: {}", path(&format!("{file}.scene")));
        assert!(said[0].contains(&line), "{line}: {said:?}");
        assert!(
            !directory.join(format!("{file}.scene")).exists(),
            "before the save"
        );
    }

    // Played as the editor holds it, two of its files on no disk yet.
    session.tool("run_action", json!({ "name": "play.start" }));
    let started = Instant::now();
    loop {
        let (said, _) = session.tool("read_logs", json!({}));
        if said
            .iter()
            .any(|line| line.contains("Play: the game gave control"))
        {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{said:?}");
        std::thread::sleep(Duration::from_millis(200));
    }
    session.tool("drive_played_game", json!({ "played": true }));
    let (said, _) = session.tool("list_entities", json!({ "filter": "lamp" }));
    for lamp in ["yard/lamp 1", "yard/lamp 4"] {
        assert!(said[0].contains(lamp), "in the game: {said:?}");
    }
    session.tool("drive_played_game", json!({ "played": false }));
    session.tool("run_action", json!({ "name": "play.stop" }));

    let (said, _) = session.tool("write_level", json!({}));
    for file in ["yard.scene", "north.scene", "south.scene"] {
        assert!(said[0].contains(&path(file)), "{file}: {said:?}");
    }
    let (yard, north, south) = (read("yard.scene"), read("north.scene"), read("south.scene"));
    assert!(
        yard.starts_with("# The yard of the `world` example"),
        "{yard}"
    );
    assert!(
        yard.contains("[entities.sample]") && !yard.contains("[entities.\"lamp"),
        "{yard}"
    );
    assert!(
        north.contains("\"lamp 1\"") && north.contains("\"lamp 2\""),
        "{north}"
    );
    assert!(
        north.contains("g = 0.1") && north.contains("6647a9c8-d378"),
        "{north}"
    );
    assert!(
        south.contains("\"lamp 3\"") && south.contains("\"lamp 4\""),
        "{south}"
    );
    for file in ["north.scene.meta", "south.scene.meta"] {
        assert!(directory.join(file).is_file(), "{file}");
    }
    assert!(!directory.join("yard.scene.writing").exists());

    // A change of one file writes that one alone.
    session.tool(
        "set_property",
        json!({
            "entity": "yard/lamp 3",
            "component": "Transform",
            "path": "translation.y",
            "value": "2.0",
        }),
    );
    let (said, _) = session.tool("write_level", json!({}));
    let south_alone = format!("the level is written, whole: {}", path("south.scene"));
    assert_eq!(said, [south_alone]);
    assert_eq!((read("yard.scene"), read("north.scene")), (yard, north));
    assert_ne!(read("south.scene"), south);
    session.tool("stop_game", json!({}));

    // Opened again from its files, whole.
    session.tool("start_game", json!({ "command": command }));
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(said[0].contains("recovered at the start: 0;"), "{said:?}");
    let (said, _) = session.tool("list_entities", json!({ "filter": "yard/lamp" }));
    for lamp in 1..=4 {
        assert!(said[0].contains(&format!("yard/lamp {lamp}")), "{said:?}");
    }
    // A file made and saved, then the step undone: the save sets it aside.
    new_part(&mut session, "west");
    session.tool("write_level", json!({}));
    assert!(directory.join("west.scene").is_file() && read("yard.scene").contains("west"));
    session.tool("undo", json!({}));
    session.tool("write_level", json!({}));
    assert!(!directory.join("west.scene").exists() && !read("yard.scene").contains("west"));
    assert!(directory.join("west.scene.withdrawn").is_file());
    session.tool("stop_game", json!({}));

    drop(session);
    let status = child.wait().expect("the server ends");
    assert!(status.success(), "the server ended with {status}");
    let _ = fs::remove_dir_all(&directory);
}
