//! The open world's editor: the engine's editor, which knows the game's types, on the game's place.
//! `README.md` beside it says how to run it.

use std::path::PathBuf;
use std::process::ExitCode;

use open_world::{BLOOM, DAY_EXPOSURE, DAY_SKY, assets};

fn main() -> ExitCode {
    slime_editor::run(&program())
}

/// The editor's program on `place.scene`, the game's cooked data beside it, lit as by day, and the
/// game that Play builds and plays.
fn program() -> slime_editor::Program {
    // The editor changes the repository's own files, where it was built: it is no program to hand out.
    let repository = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    slime_editor::Program {
        name: "open-world-editor",
        level: repository.join("games/open-world/assets/place.scene"),
        key: "place",
        assets: std::env::current_exe()
            .ok()
            .and_then(|program| assets::default_directory(&program))
            .unwrap_or_else(|| repository.join("target/cooked/open-world")),
        sources: Some(repository.join("games/open-world/assets")),
        register: open_world_rules::register,
        lighting: slime_editor::Lighting {
            sky: Some(DAY_SKY),
            exposure: DAY_EXPOSURE,
            bloom: BLOOM,
        },
        // A new run saved to Play's own save, or that save resumed once the code changed.
        play: Some(|played| {
            let mut command = std::process::Command::new(played.program("open-world"));
            command.arg("--assets").arg(played.assets);
            if !played.resume {
                command.arg("--new");
            }
            command.arg("--save").arg(played.save);
            command
        }),
        build: Some(slime_editor::Build {
            directory: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            arguments: &["--package", "open-world", "--bin", "open-world"],
        }),
        layout: None,
    }
}
