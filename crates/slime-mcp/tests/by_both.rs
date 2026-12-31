//! A game drawn by wgpu, then by the engine's own Vulkan, each run a new one: the image of its window, its
//! interface with it, must be the same (`docs/plan/n.md`, N9). An agent's session starts each run through the
//! engine's MCP server and pauses it before its place is loaded, which holds game time at its first step; it
//! captures the window once the log says that the place was drawn whole.
//!
//! ```sh
//! cargo test -p slime-mcp --test by_both -- hunnawood --assets target/cooked/hunnawood --new --save run.toml
//! ```
//!
//! The first argument is the program, built beside the server; the others are its own. It needs a Wayland
//! compositor: `scripts/check.sh` runs it in a headless Yuna, with lavapipe. As such it is not in the
//! default run of `cargo test` (`test = false` in Cargo.toml), and has no harness.

#[path = "common/session.rs"]
#[expect(dead_code, reason = "this session waits for one answer at a time")]
mod session;

use std::path::Path;
use std::time::Duration;

use serde_json::json;

use session::{Session, image, server};

/// The most that a value of a texel may differ by: on lavapipe, which runs the same code for both, nothing.
const TOLERANCE: u8 = 0;

fn main() {
    let mut arguments = std::env::args().skip(1);
    let program = arguments.next().expect("the program, then its arguments");
    let arguments: Vec<String> = arguments.collect();
    let [(theirs, size), (ours, own_size)] =
        ["wgpu", "own"].map(|backend| drawn(&program, &arguments, backend));
    assert_eq!(size, own_size);
    let pairs = theirs.iter().zip(&ours);
    let differences = pairs.map(|(theirs, ours)| theirs.abs_diff(*ours));
    let far = differences.filter(|&by| by > TOLERANCE).count();
    assert_eq!(far, 0, "values that differ, of {}", ours.len());
    println!("test {program} by both ... ok");
}

/// The texels of the window of `program`, started with `arguments` and drawn by `backend`, and its size.
fn drawn(program: &str, arguments: &[String], backend: &str) -> (Vec<u8>, (u32, u32)) {
    let server = server();
    let target = server.parent().expect("the target directory");
    let game = target.join(program);
    assert!(game.is_file(), "{} is not built", game.display());
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut session, mut child, _) = Session::start(&workspace, "by-both");
    // `env` becomes the program, which keeps the pid that the server knows.
    let mut command = vec![
        "env".to_owned(),
        format!("SLIME_GPU_BACKEND={backend}"),
        game.to_str().expect("a path of text").to_owned(),
    ];
    command.extend_from_slice(arguments);
    session.tool("start_game", json!({ "command": command }));
    session.tool("pause", json!({}));
    let log = until_drawn_whole(&mut session);
    let own = log.contains("by the engine's own Vulkan");
    assert_eq!(own, backend == "own", "{log}");
    let (_, captured) = session.tool("capture", json!({}));
    let (width, height, texels) = image(&captured);
    // A place, not a cleared image.
    let colors: std::collections::HashSet<&[u8]> = texels.chunks(4).collect();
    assert!(colors.len() > 1000, "{} colors", colors.len());
    session.tool("stop_game", json!({}));
    drop(session);
    let status = child.wait().expect("the server ends with its input");
    assert!(status.success(), "{status}");
    (texels, (width, height))
}

/// The log of the game, once it says that it drew its place whole.
fn until_drawn_whole(session: &mut Session) -> String {
    let mut log = String::new();
    for _ in 0..600 {
        let (lines, _) = session.tool("read_logs", json!({}));
        log = lines.join("\n");
        if log.contains("the world is drawn whole") {
            return log;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    panic!("the place is not drawn whole within five minutes: {log}");
}
