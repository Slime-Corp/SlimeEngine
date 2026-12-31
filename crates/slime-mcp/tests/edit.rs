//! An agent's session that edits a level through the engine's MCP server
//! (`docs/adr/0134-the-editors-core.md`, `docs/adr/0135-the-editors-program.md`): it starts the
//! `editor` example on a copy of the examples' yard, writes it back unchanged, which gives the file
//! written by hand byte for byte, then makes a step that creates, places, changes and deletes,
//! changes a value as it would in a game, which the editor makes a step of its own, undoes and
//! redoes, reads the history and the journal, by pages, and writes the level; then stops the editor and
//! finds again, as it recovers its journal, the step done after the writing and its history; makes
//! a step that it does not write, and finds it again the same way; and, the level written, starts
//! the editor once more, which opens the level from its file with nothing to recover; there, it
//! raises three lamps in one step, which one undo puts back, and drops one on the ground by the
//! operation's name (`docs/adr/0161-the-open-step-and-the-handles.md`), then duplicates it, copies
//! it and pastes it the same way (`docs/adr/0162-creating-copying-and-arranging.md`), places a
//! lamp by its prefab's file and goes back and forth in the history
//! (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`); and plays the yard in the `world`
//! example, which it pauses, steps and stops, reading the game's log in the editor's
//! (`docs/adr/0164-play.md`), and drives with the game's tools while a step made in the editor,
//! which places a lamp, reaches it, until it stops (`docs/adr/0165-editing-while-playing.md`); and
//! moves a lamp into the one above it and out again by the operations of Alt and the arrows
//! (`docs/adr/0168-rearranging-the-hierarchy.md`).
//!
//! It needs the examples built (`cargo build --example editor --example world`) beside the server
//! and the examples' assets cooked, in the directory that its first argument names, or
//! `target/cooked/examples`. It
//! needs no compositor: the editor has no window. `scripts/check.sh` runs it; it is not in the
//! default run of `cargo test` (`test = false` in Cargo.toml), and has no harness, so that its
//! failures print once.

#[path = "common/journal.rs"]
#[expect(
    dead_code,
    reason = "this session reads the journal by pages of its own"
)]
mod journal;
#[path = "common/session.rs"]
#[expect(dead_code, reason = "this session reads no image")]
mod session;

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::json;

use session::{Session, server};

/// The lamp prefab of the examples, by its asset ID, which the yard places.
const LAMP: &str = "6647a9c8-d378-4f9a-89d7-3ec9fc2b172a";

/// The cursor that a read of the log with `arguments` gives first, `next` or `end`, which names the
/// program whose log it read.
fn log_cursor(session: &mut Session, arguments: serde_json::Value) -> String {
    let (said, _) = session.tool("read_logs", arguments);
    said[0]
        .split_once(": ")
        .and_then(|(_, rest)| rest.split(' ').next())
        .unwrap_or_else(|| panic!("a cursor first: {said:?}"))
        .to_owned()
}

/// What an action that goes on after its answer is told.
const STARTED: &str = "started: it goes on after this answer";

/// The operations that make a step, each with its arguments, what is selected first, and the
/// operations run before it, which it needs.
fn steps() -> Vec<(
    &'static str,
    serde_json::Value,
    &'static str,
    Vec<&'static str>,
)> {
    let bare = |name, selected| (name, json!({}), selected, vec![]);
    let after = |name, selected, before| (name, json!({}), selected, vec![before]);
    vec![
        bare("edit.create", "yard/lamp 3"),
        bare("edit.delete", "yard/lamp 3"),
        bare("edit.duplicate", "yard/lamp 3"),
        after("edit.paste", "yard/lamp 3", "edit.copy"),
        bare("edit.group", "yard/lamp 3"),
        after("edit.repeat", "yard/lamp 3", "edit.nudge_left"),
        bare("edit.nudge_left", "yard/lamp 3"),
        bare("edit.nudge_right", "yard/lamp 3"),
        bare("edit.nudge_forward", "yard/lamp 3"),
        bare("edit.nudge_back", "yard/lamp 3"),
        bare("edit.nudge_up", "yard/lamp 3"),
        bare("edit.nudge_down", "yard/lamp 3"),
        (
            "edit.place",
            json!({ "prefab": "lamp.scene" }),
            "yard/lamp 3",
            vec![],
        ),
        // Lamp 2 stands on the sample's floor.
        after("edit.drop", "yard/lamp 2", "edit.nudge_up"),
        after("edit.drop_bottom", "yard/lamp 2", "edit.nudge_up"),
        bare("hierarchy.move_up", "yard/lamp 2"),
        bare("hierarchy.move_down", "yard/lamp 2"),
        bare("hierarchy.indent", "yard/lamp 3"),
        after("hierarchy.outdent", "yard/lamp 3", "hierarchy.indent"),
        ("file.new_part", json!({ "name": "north" }), "yard", vec![]),
        // The file that the one before made, made again.
        (
            "hierarchy.move_to_file",
            json!({ "file": "north" }),
            "yard/lamp 3",
            vec!["edit.redo"],
        ),
    ]
}

/// The names that a line of `list_actions` gives after `family`.
fn names<'a>(said: &'a str, family: &str) -> Vec<&'a str> {
    let line = said
        .lines()
        .find_map(|line| line.strip_prefix(family)?.strip_prefix(": "));
    line.map_or(Vec::new(), |names| names.split(", ").collect())
}

/// Every operation of the editor run by the agent without a window, by its name: those that make a
/// step undone as a person undoes them, the level then as it was; those that work in the window
/// alone, and the person's, refused saying so; none forgotten. Ends the editor, by the last.
fn every_operation(session: &mut Session, level: &str) {
    let (said, _) = session.tool("list_actions", json!({}));
    // Every family's line, before those of what cannot run now.
    let (declared, _) = said[0].split_once("\nnot now:\n").expect("some barred");
    let mut left: Vec<&str> = declared
        .lines()
        .filter_map(|line| line.split_once(": "))
        .flat_map(|(_, names)| names.split(", "))
        .collect();
    assert!(left.len() > steps().len(), "{said:?}");
    let mut taken = |name: &str| {
        let at = left.iter().position(|each| *each == name);
        left.remove(at.unwrap_or_else(|| panic!("{name} declared once")));
    };
    let run = |session: &mut Session, name: &str, arguments: &serde_json::Value| {
        let (said, _) = session.tool(
            "run_action",
            json!({ "name": name, "arguments": arguments }),
        );
        said[0].clone()
    };

    let mut alone = names(&said[0], "window");
    let persons = [names(&said[0], "settings"), names(&said[0], "agents")].concat();
    assert_eq!(persons.len(), 4, "{persons:?}");
    alone.extend(&persons);
    let why = [
        "it works on what the program's window shows, and this run has no window",
        "the person's alone",
    ];
    let told: Vec<&str> = why.iter().flat_map(|why| names(&said[0], why)).collect();
    let mut barred = told.clone();
    barred.sort_unstable();
    let mut expected = alone.clone();
    expected.sort_unstable();
    assert_eq!(barred, expected, "listed as barred");
    for name in alone {
        let (said, result) = session.try_tool("run_action", json!({ "name": name }));
        assert_eq!(result["isError"], json!(true), "{name}: {said:?}");
        let why = if persons.contains(&name) {
            "the person's alone"
        } else {
            "this run has no window"
        };
        assert!(said[0].contains(why), "{name}: {said:?}");
        taken(name);
    }

    // What the level holds, by its entities and where the lamps that the operations move stand.
    let state = |session: &mut Session| {
        let mut said = session.tool("list_entities", json!({ "filter": "" })).0;
        for lamp in ["yard/lamp 2", "yard/lamp 3"] {
            said.extend(session.tool("inspect_entity", json!({ "entity": lamp })).0);
        }
        said
    };
    let done = |session: &mut Session| {
        let (said, _) = session.tool("editor_history", json!({}));
        let steps = said[0].lines().find_map(|line| {
            line.strip_prefix("steps done, the oldest first: ")
                .map(|steps| steps.matches("; ").count() + 1)
        });
        steps.expect("steps")
    };
    for (name, arguments, selected, before) in steps() {
        session.tool("select", json!({ "selection": [selected] }));
        let (was, stood) = (state(session), done(session));
        for name in before {
            run(session, name, &json!({}));
        }
        // A step done again selects what it selected.
        session.tool("select", json!({ "selection": [selected] }));
        let ran = done(session);
        assert_eq!(run(session, name, &arguments), "done", "{name}");
        assert_eq!(done(session), ran + 1, "{name}: one step");
        let undone = run(session, "edit.undo", &json!({}));
        assert!(undone.starts_with("done\nundone: "), "{name}: {undone}");
        assert!(undone.ends_with(", made by you"), "{name}: {undone}");
        if ran > stood {
            run(session, "edit.go_to_step", &json!({ "steps": stood }));
        }
        assert_eq!(state(session), was, "{name}: undone");
        taken(name);
    }

    // The others, played above for some.
    session.tool("select", json!({ "selection": ["yard/lamp 3"] }));
    for (name, arguments) in [
        ("edit.copy", json!({})),
        ("edit.redo", json!({})),
        ("edit.select_none", json!({})),
        ("file.save", json!({})),
        ("file.open", json!({ "path": level })),
    ] {
        assert!(run(session, name, &arguments).starts_with("done"), "{name}");
        taken(name);
    }
    for name in [
        "edit.undo",
        "edit.go_to_step",
        "play.start",
        "play.pause",
        "play.step",
        "play.speed",
        "play.stop",
        "file.quit",
    ] {
        taken(name);
    }
    assert_eq!(run(session, "file.quit", &json!({})), STARTED);
    assert_eq!(left, [""; 0], "operations that this session runs not");
    let started = std::time::Instant::now();
    while !session.try_tool("game_state", json!({})).0[0].contains("the game ended") {
        assert!(started.elapsed() < Duration::from_secs(30), "it quits");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn main() {
    let server = server();
    let target = server.parent().expect("the target directory");
    let example = target.join(format!("examples/editor{}", std::env::consts::EXE_SUFFIX));
    assert!(
        example.is_file(),
        "{} is not built: `cargo build --example editor --example world` first",
        example.display()
    );
    // The game that the editor's Play runs, beside it.
    let game = target.join(format!("examples/world{}", std::env::consts::EXE_SUFFIX));
    assert!(
        game.is_file(),
        "{} is not built: `cargo build --example editor --example world` first",
        game.display()
    );
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = std::env::args()
        .nth(1)
        .map_or_else(|| workspace.join("target/cooked/examples"), Into::into);
    // A copy of the yard, and a journal, in the build's own directory of temporary files.
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-edit");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    let original = workspace.join("examples/assets/yard.scene");
    let level = directory.join("yard.scene");
    fs::copy(&original, &level).expect("the yard copied");
    fs::copy(
        original.with_extension("scene.meta"),
        directory.join("yard.scene.meta"),
    )
    .expect("its metadata copied");
    let journal = directory.join("yard.journal");
    let written_whole = format!("the level is written, whole: {}", level.display());
    let command = json!([
        example.to_str().expect("a path of text"),
        "--headless",
        "--level",
        level.to_str().expect("a path of text"),
        "--assets",
        assets.to_str().expect("a path of text"),
        "--journal",
        journal.to_str().expect("a path of text"),
    ]);

    let (mut session, mut child, _) = Session::start(&workspace, "edit");
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    // The editor logs the agent that connected, as its MCP client named itself, and the server.
    let (said, _) = session.tool("read_logs", json!({}));
    assert!(
        said.iter().any(|line| {
            line.contains("an agent connected to the channel for agents")
                && line.contains("agent=\"edit 1\"")
                && line.contains("client=\"slime-mcp ")
        }),
        "{said:?}"
    );
    // Read to its end, the log gives a cursor there, from which the lines written later are read,
    // and none of those read already; `after`, which gave way to it, is refused, and told.
    let end = said[0]
        .strip_prefix("end: ")
        .and_then(|rest| rest.split(' ').next())
        .unwrap_or_else(|| panic!("the log's end: {said:?}"))
        .to_owned();
    let (said, _) = session.tool("read_logs", json!({ "cursor": end }));
    assert!(
        !said[0].contains("an agent connected to the channel for agents"),
        "{said:?}"
    );
    let (said, result) = session.try_tool("read_logs", json!({ "after": 0 }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("takes `cursor`"), "{said:?}");
    // Written back unchanged, the yard is the file written by hand.
    let (said, _) = session.tool("write_level", json!({}));
    assert_eq!(said, [written_whole.as_str()]);
    assert_eq!(
        fs::read(&level).expect("written"),
        fs::read(&original).expect("the original")
    );

    let step = json!({
        "label": "Light the yard",
        "commands": [
            "[Create]\nentity = \"yard/torch-0rdx\"\nparent = \"yard\"\n\n[Create.components]\nName = \"torch\"\n",
            format!("[Place]\nentity = \"yard/lamp-k3f9\"\nparent = \"yard\"\nprefab = \"{LAMP}\"\n"),
            "[SetProperty]\nentity = \"yard/lamp 1\"\ncomponent = \"Transform\"\npath = \"translation.x\"\nvalue = 5.0\n",
            "[Delete]\nentity = \"yard/lamp 4\"\n",
        ],
        "selection": ["yard/torch-0rdx"],
    });
    session.tool("edit", step);
    // A value changed as in a game, which the editor makes a step of its own.
    session.tool(
        "set_property",
        json!({
            "entity": "yard/lamp 2",
            "component": "Transform",
            "path": "translation.x",
            "value": "-5.0",
        }),
    );
    let lamp = |session: &mut Session, name: &str| {
        let (said, _) = session.tool(
            "inspect_entity",
            json!({ "entity": format!("yard/{name}") }),
        );
        said[0].clone()
    };
    assert!(lamp(&mut session, "lamp 2").contains("x = -5.0"));
    let (said, _) = session.tool("editor_history", json!({}));
    // Each step with its author, the agent as its MCP client named itself.
    assert!(
        said[0].contains("steps done, the oldest first: \"Light the yard\" by agent 1, ")
            && said[0].contains("; \"SetProperty yard/lamp 2\" by agent 1, ")
            && said[0].contains("\nagent 1: \"edit\" ")
            && !said[0].contains("\nagent 2: ")
            && said[0].contains("selected: `yard/torch-0rdx`"),
        "{said:?}"
    );
    session.tool("undo", json!({}));
    let said = lamp(&mut session, "lamp 2");
    assert!(
        said.contains("x = -3.5") && !said.contains("-5.0"),
        "undone: {said}"
    );
    // Undone by the operation's name, as a person undoes it from the menu or with Ctrl+Z.
    let (said, _) = session.tool("list_actions", json!({ "text": "open" }));
    assert!(
        said[0].contains("edit.undo undoes the last thing done")
            && said[0].contains("file.open — Open a level: ")
            && said[0].contains(r#""path":{"description":"#),
        "{said:?}"
    );
    let (said, _) = session.tool("run_action", json!({ "name": "edit.undo" }));
    assert_eq!(said, ["done\nundone: \"Light the yard\", made by you"]);
    let (said, _) = session.tool("list_entities", json!({ "filter": "torch" }));
    assert!(!said[0].contains("yard/torch-0rdx"), "undone: {said:?}");
    // Without a window, the window's operations are refused, and no step enters the history.
    let (said, result) = session.try_tool("run_action", json!({ "name": "view.palette" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("this run has no window"), "{said:?}");
    let (said, result) = session.try_tool("run_action", json!({ "name": "file.open" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("needs `path`"), "{said:?}");
    session.tool("redo", json!({}));
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("steps done, the oldest first: \"Light the yard\" by agent 1, ")
            && said[0].contains(", done again by agent 1, ")
            && said[0]
                .contains("steps undone, the next to redo first: \"SetProperty yard/lamp 2\"")
            && said[0].contains(", undone by agent 1, "),
        "{said:?}"
    );
    // The editor's log says what the agent did, and none of the values that it gave.
    let (said, _) = session.tool("read_logs", json!({}));
    for what in [
        "made a step of 4 commands",
        "set `translation.x` of `Transform` of \"yard/lamp 2\"",
        "asked for \"edit.undo\"",
        "did a step again",
    ] {
        assert!(
            said.iter().any(|line| {
                line.contains(&format!("an agent {what}")) && line.contains("agent=\"edit 1\"")
            }),
            "{what}: {said:?}"
        );
    }
    assert!(!said.iter().any(|line| line.contains("-5.0")), "{said:?}");
    let (said, _) = session.tool("inspect_entity", json!({ "entity": "yard/lamp-k3f9" }));
    assert!(said[0].contains("named lamp-k3f9"), "{said:?}");
    // The journal, by pages of 2 KiB, each that more follow giving its `next` first, the last
    // its `end`, read whole.
    let (mut read, mut pages) = (String::new(), 0);
    let mut cursor = None;
    let end = loop {
        pages += 1;
        let (said, _) = session.tool("editor_journal", json!({ "cursor": cursor, "bytes": 2048 }));
        let [first, page] = &said[..] else {
            panic!("{said:?}");
        };
        assert!(page.len() <= 2048, "{}", page.len());
        read.push_str(page);
        match first.strip_prefix("next: ") {
            Some(_) => cursor = journal::cursor(first, "next"),
            None => break journal::cursor(first, "end").expect("next or end"),
        }
    };
    assert_eq!(
        read,
        fs::read_to_string(&journal).expect("the journal"),
        "read whole by pages"
    );
    assert!(pages > 1, "{pages} pages");
    assert!(read.starts_with("# journal 4\n# level\n"), "{read:?}");
    for entry in [
        "# level\n",
        "# do\n",
        "# command\n",
        "# undo\n",
        "# redo\n",
        "# written\n",
    ] {
        assert!(read.contains(entry), "{entry}: {read:?}");
    }
    // Two steps made, two undone and one done again, each signed.
    assert_eq!(read.matches("agent = \"edit\"\n").count(), 5, "{read:?}");
    // From its end, a wait of a second that no entry answers gives the cursor back; one answered
    // by an entry that another call makes gives that entry, and a new end, from which nothing more
    // is read: each entry seen once
    // (`docs/adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md`).
    let (said, _) = session.tool("editor_journal", json!({ "cursor": end, "wait": 1 }));
    assert!(
        said[0].starts_with(&format!("cursor: {end} (no entry came within 1 s")),
        "{said:?}"
    );
    // The step undone, done again by another call while the wait is held, then undone again.
    let waiting = session.send_tool("editor_journal", json!({ "cursor": end, "wait": 30 }));
    // So that the editor holds the wait before the step comes; were it not, the wait would be
    // answered at once, by the same page.
    std::thread::sleep(Duration::from_millis(500));
    let (said, _) = session.tool("redo", json!({}));
    assert_eq!(said, ["done"]);
    let (said, result) = session.tool_answer(waiting);
    assert_ne!(result["isError"], json!(true), "{said:?}");
    let [first, page] = &said[..] else {
        panic!("{said:?}");
    };
    // Whole, its seal last.
    let (redo, seal) = page.split_once("# end ").expect("a seal");
    assert!(
        redo.contains("# redo\nat = ") && redo.ends_with("author = \"agent\"\n"),
        "{page:?}"
    );
    assert_eq!(seal.trim_end().len(), 16, "{page:?}");
    let end = journal::cursor(first, "end").expect("the new end");
    let (said, _) = session.tool("editor_journal", json!({ "cursor": end }));
    assert_eq!(said[1], "no entry after this cursor yet", "{said:?}");
    // A wait of fewer bytes than the entries written: the editor's page ends after the
    // selection's first line, and the tool gathers the pages after it, as for a list.
    let (said, _) = session.tool(
        "select",
        json!({ "selection": ["yard/lamp 1", "yard/lamp 2", "yard/lamp 3", "yard/torch-0rdx"] }),
    );
    assert_eq!(said, ["done"]);
    let waiting = session.send_tool(
        "editor_journal",
        json!({ "cursor": end, "bytes": 64, "wait": 30 }),
    );
    std::thread::sleep(Duration::from_millis(500));
    session.tool("undo", json!({}));
    let (said, result) = session.tool_answer(waiting);
    assert_ne!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].starts_with("next: "), "{said:?}");
    assert!(said[1].starts_with("# select\nselection = "), "{said:?}");
    session.tool("select", json!({ "selection": ["yard/torch-0rdx"] }));
    let (said, _) = session.tool("run_action", json!({ "name": "file.save" }));
    assert_eq!(said, [format!("done\n{written_whole}")]);
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("steps that the level's file does not hold: 0;"),
        "{said:?}"
    );
    let written = fs::read_to_string(&level).expect("written");
    assert!(
        written.contains("torch-0rdx")
            && written.contains("lamp-k3f9")
            && !written.contains("\"lamp 4\"")
            && written.contains(
                "[entities.\"lamp 1\".changed.\".\".Transform]\ntranslation = { x = 5.0, z = 3.5 }"
            ),
        "{written}"
    );
    // The value changed, undone before the writing, done again after it; nothing more to redo.
    session.tool("redo", json!({}));
    let (said, result) = session.try_tool("redo", json!({}));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("no step is undone"), "{said:?}");
    session.tool("stop_game", json!({}));

    // Started again, the editor recovers its journal: it opens the yard as the journal's first entry
    // holds it, and plays every entry again, the step done again after the writing with them.
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("\"Light the yard\" by agent 1, ")
            && said[0].contains("; \"SetProperty yard/lamp 2\" by agent 1, ")
            && said[0].contains("\nagent 1: \"edit\" ")
            && !said[0].contains("recovered at the start: 0;"),
        "{said:?}"
    );
    let (said, _) = session.tool("inspect_entity", json!({ "entity": "yard/torch-0rdx" }));
    assert!(said[0].contains("named torch"), "{said:?}");
    // A step not written, then the editor stopped: started again, it recovers that one too.
    session.tool(
        "edit",
        json!({
            "label": "Put out the torch",
            "commands": ["[Delete]\nentity = \"yard/torch-0rdx\"\n"],
        }),
    );
    session.tool("stop_game", json!({}));
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(said[0].contains("\"Put out the torch\""), "{said:?}");
    let (said, _) = session.tool("list_entities", json!({ "filter": "torch" }));
    assert!(!said[0].contains("yard/torch-0rdx"), "{said:?}");
    // Written, then started again: the editor opens the yard from its file, with nothing to recover.
    let (said, _) = session.tool("write_level", json!({}));
    assert_eq!(said, [written_whole.as_str()]);
    session.tool("stop_game", json!({}));
    let (said, _) = session.tool("start_game", json!({ "command": command }));
    assert!(said[0].contains("editor runs"), "{said:?}");
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("steps done, the oldest first: none\n")
            && said[0].contains("recovered at the start: 0;"),
        "{said:?}"
    );
    assert!(lamp(&mut session, "lamp 1").contains("x = 5.0"));
    let (said, _) = session.tool("list_entities", json!({ "filter": "torch" }));
    assert!(!said[0].contains("yard/torch-0rdx"), "{said:?}");
    // Three lamps raised in one step, which one undo puts back
    // (`docs/adr/0161-the-open-step-and-the-handles.md`).
    let raised: Vec<String> = ["lamp 1", "lamp 2", "lamp 3"]
        .iter()
        .map(|name| {
            format!(
                "[SetProperty]\nentity = \"yard/{name}\"\ncomponent = \"Transform\"\npath = \"translation.y\"\nvalue = 2.0\n"
            )
        })
        .collect();
    session.tool(
        "edit",
        json!({ "label": "Raise three lamps", "commands": raised, "selection": ["yard/lamp 2"] }),
    );
    for name in ["lamp 1", "lamp 2", "lamp 3"] {
        assert!(lamp(&mut session, name).contains("y = 2.0"), "{name}");
    }
    session.tool("undo", json!({}));
    for name in ["lamp 1", "lamp 2", "lamp 3"] {
        assert!(!lamp(&mut session, name).contains("y = 2.0"), "{name}");
    }
    // Lamp 2 put up over the sample's floor, then dropped on what lies below by the operation's
    // name, as End drops it.
    let over_the_floor: Vec<String> = [("x", 0.5), ("y", 3.0), ("z", 1.5)]
        .iter()
        .map(|(axis, value)| {
            format!(
                "[SetProperty]\nentity = \"yard/lamp 2\"\ncomponent = \"Transform\"\npath = \"translation.{axis}\"\nvalue = {value:?}\n"
            )
        })
        .collect();
    session.tool(
        "edit",
        json!({ "label": "Put a lamp up", "commands": over_the_floor, "selection": ["yard/lamp 2"] }),
    );
    assert!(lamp(&mut session, "lamp 2").contains("y = 3.0"));
    let (said, _) = session.tool("run_action", json!({ "name": "edit.drop" }));
    assert_eq!(said, ["done"]);
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(said[0].contains("\"Drop on what lies below\""), "{said:?}");
    // On the sample's floor, which lies at the ground's height: no more than a few centimetres up.
    let dropped = lamp(&mut session, "lamp 2");
    let height: f64 = dropped
        .split("translation = { x = 0.5, y = ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .and_then(|y| y.parse().ok())
        .unwrap_or_else(|| panic!("a height: {dropped}"));
    assert!((0.0..0.1).contains(&height), "{dropped}");
    // Lamp 2 duplicated, then copied and pasted, by the operations' names, each a step that
    // selects what it created, a placement of the lamp beside the others.
    for (name, label) in [
        ("edit.duplicate", "Duplicate"),
        ("edit.copy", ""),
        ("edit.paste", "Paste"),
    ] {
        let (said, _) = session.tool("run_action", json!({ "name": name }));
        assert_eq!(said, ["done"], "{name}");
        if label.is_empty() {
            continue;
        }
        let (said, _) = session.tool("editor_history", json!({}));
        assert!(said[0].contains(&format!("{label:?}")), "{said:?}");
        assert!(said[0].contains("selected: `yard/lamp 2-"), "{said:?}");
    }
    let (said, _) = session.tool("list_entities", json!({ "filter": "lamp 2-" }));
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        said[0].matches(" (lamp 2-").count(),
        2,
        "two placements: {said:?}"
    );
    // A lamp placed by its prefab's source file, as the palette of prefabs places it; the history
    // gone one step back, then forth (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "edit.place", "arguments": { "prefab": "lamp.scene" } }),
    );
    assert_eq!(said, ["done"]);
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("\"Place a prefab\"") && said[0].contains("selected: `yard/lamp-"),
        "{said:?}"
    );
    // Placed again by its asset ID, as the palette places it, where the lamp just placed stands;
    // the level itself, and what the cooked data does not hold, refused.
    let (said, _) = session.tool(
        "run_action",
        json!({ "name": "edit.place", "arguments": { "prefab": LAMP } }),
    );
    assert_eq!(said, ["done"]);
    for refused in ["yard.scene", "nothing.scene"] {
        let (said, result) = session.try_tool(
            "run_action",
            json!({ "name": "edit.place", "arguments": { "prefab": refused } }),
        );
        assert_eq!(result["isError"], json!(true), "{refused}: {said:?}");
        assert!(
            said[0].contains("is not a prefab that the level can place"),
            "{said:?}"
        );
    }
    session.tool("undo", json!({}));
    let (said, _) = session.tool("editor_history", json!({}));
    let done = said[0]
        .split("steps done, the oldest first: ")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .map_or(0, |steps| steps.matches('"').count() / 2);
    for (steps, placed, moved) in [(done - 1, false, "undone"), (done, true, "done again")] {
        let (said, _) = session.tool(
            "run_action",
            json!({ "name": "edit.go_to_step", "arguments": { "steps": steps } }),
        );
        assert_eq!(
            said,
            [format!("done\n{moved}: \"Place a prefab\", made by you")]
        );
        let (said, _) = session.tool("editor_history", json!({}));
        // The last of the line of the steps done.
        let last_done = said[0]
            .lines()
            .nth(1)
            .and_then(|done| done.rsplit("; \"").next())
            .is_some_and(|last| last.starts_with("Place a prefab\""));
        assert_eq!(last_done, placed, "{said:?}");
    }
    // Play: the `world` example plays the yard as the editor holds it, steps not written included,
    // without a window, its log in the editor's; paused, stepped, at another speed, then stopped,
    // by the operations' names (`docs/adr/0164-play.md`).
    let (said, result) = session.try_tool("drive_played_game", json!({ "played": true }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("no game plays"), "{said:?}");
    let (said, _) = session.tool("run_action", json!({ "name": "play.start" }));
    assert_eq!(said, [STARTED]);
    let played = |session: &mut Session, what: &str| {
        let started = std::time::Instant::now();
        loop {
            let (said, _) = session.tool("read_logs", json!({}));
            if said.iter().any(|line| line.contains(what)) {
                return;
            }
            assert!(
                started.elapsed() < std::time::Duration::from_secs(60),
                "{what}: {said:?}"
            );
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    };
    played(&mut session, "Play: the game runs");
    played(&mut session, "INFO game:");
    played(&mut session, "Play: the game gave control");
    let editor_log = log_cursor(&mut session, json!({}));
    // The game's tools drive the game that the editor plays, the editor's the editor still: a step
    // made meanwhile reaches the game, a value set reaches the game alone; then the editor again
    // (`docs/adr/0165-editing-while-playing.md`).
    let (said, _) = session.tool("drive_played_game", json!({ "played": true }));
    assert!(
        said[0].contains("drive the game that the editor plays"),
        "{said:?}"
    );
    // The game's token, 32 hexadecimal digits, is the server's alone.
    let token = |said: &str| {
        said.split(|c: char| !c.is_ascii_hexdigit())
            .any(|word| word.len() >= 32)
    };
    assert!(!token(&said[0]), "{said:?}");
    // The log read is the played game's now: a cursor of the editor's log is refused, and the
    // game's own, once the game's tools drive the editor again.
    let game_log = log_cursor(&mut session, json!({}));
    assert_ne!(game_log, editor_log, "the game's log, not the editor's");
    let (said, result) = session.try_tool("read_logs", json!({ "cursor": editor_log }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("another program"), "{said:?}");
    session.tool("drive_played_game", json!({ "played": false }));
    let (said, result) = session.try_tool("read_logs", json!({ "cursor": game_log }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("another program"), "{said:?}");
    log_cursor(&mut session, json!({ "cursor": editor_log }));
    session.tool("drive_played_game", json!({ "played": true }));
    // A step that raises a lamp and places another, which the game places through its own
    // library of scenes.
    session.tool(
        "edit",
        json!({
            "label": "Raise a lamp while it plays",
            "commands": [
                "[SetProperty]\nentity = \"yard/lamp 3\"\ncomponent = \"Transform\"\npath = \"translation.y\"\nvalue = 4.0\n",
                format!("[Place]\nentity = \"yard/lamp-p1ay\"\nparent = \"yard\"\nprefab = \"{LAMP}\"\n"),
            ],
        }),
    );
    let started = std::time::Instant::now();
    while !lamp(&mut session, "lamp 3").contains("y = 4.0") {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "the step reaches the game"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let (said, _) = session.tool("list_entities", json!({ "filter": "lamp-p1ay" }));
    assert!(
        said[0].contains("yard/lamp-p1ay"),
        "placed in the game: {said:?}"
    );
    session.tool(
        "set_property",
        json!({
            "entity": "yard/lamp 3",
            "component": "Transform",
            "path": "translation.z",
            "value": "9.0",
        }),
    );
    assert!(lamp(&mut session, "lamp 3").contains("z = 9.0"));
    // The game's log names the agent for what it set, and nobody for the editor's step, which the
    // editor makes for the person, by the pass for it.
    let (said, _) = session.tool("read_logs", json!({}));
    let logged = |what: &str| said.iter().any(|page| page.contains(what));
    assert!(logged("an agent set `translation.z`"), "{said:?}");
    assert!(!logged("an agent applied"), "{said:?}");
    // An agent's calls go side by side: a read asked while a step of many frames runs is answered
    // first (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`).
    session.tool("pause", json!({}));
    let tool = |name: &str, arguments| json!({ "name": name, "arguments": arguments });
    // On a loaded machine, the read may be sent once the steps have run: one try that passes them
    // shows it, which calls answered in turn never would.
    let passes = |session: &mut Session| {
        let stepping = session.send("tools/call", tool("step", json!({ "steps": 600 })));
        let reading = session.send("tools/call", tool("game_state", json!({})));
        let mut answered = Vec::new();
        while answered.len() < 2 {
            let message = session.next_message("a step and a read");
            if let Some(id) = message["id"].as_u64() {
                assert!(
                    message["error"].is_null() && message["result"]["isError"] != json!(true),
                    "{message}"
                );
                answered.push(id);
            }
        }
        answered == [reading, stepping]
    };
    assert!(
        (0..5).any(|_| passes(&mut session)),
        "the read passes the step"
    );
    // The editor's toolbar follows the pause that the game's tools made, told by the game: its
    // Pause then lets game time run again, which the game tells too
    // (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
    session.tool("drive_played_game", json!({ "played": false }));
    played(&mut session, "Play: game time paused, at the speed 1");
    let (said, _) = session.tool("run_action", json!({ "name": "play.pause" }));
    assert_eq!(said, [format!("{STARTED}\nit resumes")]);
    played(&mut session, "Play: game time runs, at the speed 1");
    session.tool("drive_played_game", json!({ "played": true }));
    session.tool("resume", json!({}));
    let (said, _) = session.tool("drive_played_game", json!({ "played": false }));
    assert_eq!(said, ["the game's tools drive the editor again"]);
    let in_editor = lamp(&mut session, "lamp 3");
    assert!(
        in_editor.contains("y = 4.0") && !in_editor.contains("z = 9.0"),
        "{in_editor}"
    );
    for (name, arguments, told) in [
        ("play.pause", json!({}), "\nit pauses"),
        ("play.step", json!({}), ""),
        ("play.speed", json!({ "speed": 0.5 }), ""),
    ] {
        let (said, _) = session.tool(
            "run_action",
            json!({ "name": name, "arguments": arguments }),
        );
        assert_eq!(said, [format!("{STARTED}{told}")], "{name}");
    }
    let (said, result) = session.try_tool(
        "run_action",
        json!({ "name": "play.speed", "arguments": { "speed": 1e9 } }),
    );
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("from 0.01 to 100"), "{said:?}");
    // Stopped while the game's tools drive it: the first that finds it gone points them back at
    // the editor, once the game, which says that it stopped meanwhile, closed its channel.
    session.tool("drive_played_game", json!({ "played": true }));
    // The game's own actions, none without a window, and the editor's all along.
    let (said, _) = session.tool("list_actions", json!({ "played": true }));
    assert_eq!(
        said,
        ["the game that the editor plays:", "no action on this page"]
    );
    let (said, _) = session.tool("run_action", json!({ "name": "play.stop" }));
    assert_eq!(said, [STARTED]);
    let started = std::time::Instant::now();
    loop {
        let (said, result) = session.try_tool("game_state", json!({}));
        if result["isError"] == json!(true) && said[0] != "the program has stopped" {
            assert!(said[0].contains("drive the editor again"), "{said:?}");
            break;
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "the game stops"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    played(&mut session, "Play: the game stopped");
    // What a placement holds but its root cannot be grouped out of it.
    session.tool(
        "select",
        json!({ "selection": ["yard/lamp 1/post", "yard/lamp 3"] }),
    );
    let (said, result) = session.try_tool("run_action", json!({ "name": "edit.group" }));
    assert_eq!(result["isError"], json!(true), "{said:?}");
    assert!(said[0].contains("belongs to a placement"), "{said:?}");
    // A lamp moved into the one above it and out again by the keys' operations, each a step
    // (`docs/adr/0168-rearranging-the-hierarchy.md`).
    session.tool("select", json!({ "selection": ["yard/lamp 3"] }));
    for name in ["hierarchy.indent", "hierarchy.outdent"] {
        let (said, _) = session.tool("run_action", json!({ "name": name }));
        assert_eq!(said, ["done"], "{name}");
    }
    let (said, _) = session.tool("editor_history", json!({}));
    assert!(
        said[0].contains("Move into the sibling above")
            && said[0].contains("Move out of the parent"),
        "{said:?}"
    );
    every_operation(&mut session, &level.display().to_string());

    drop(session);
    let status = child.wait().expect("the server ends");
    assert!(status.success(), "the server ended with {status}");
    let _ = fs::remove_dir_all(&directory);
}
