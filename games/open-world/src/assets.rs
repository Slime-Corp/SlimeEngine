//! Where the game finds its cooked data. No path of the machine that built the program is in it.

use std::path::{Path, PathBuf};

use slime_assets::MANIFEST_FILE;

/// How to make the cooked data that the game reads, for its messages.
pub const HOW_TO_COOK: &str = "from the repository's root, fetch the place's pieces with \
     `scripts/fetch-assets.sh --game open-world`, then cook them with `cargo run -p slime-cook -- cook \
     games/open-world/assets target/cooked/open-world`; or name a directory with --assets";

/// The directory of cooked data that the game reads unless told another: the one beside the program
/// `program`, `open-world-assets`, as where the game is handed out; or else the one that
/// [`HOW_TO_COOK`] makes in the build's directory, which holds the program.
pub fn default_directory(program: &Path) -> Option<PathBuf> {
    let beside = program.parent()?.join("open-world-assets");
    let built = program
        .ancestors()
        .skip(1)
        .map(|directory| directory.join("cooked").join("open-world"));
    std::iter::once(beside)
        .chain(built)
        .find(|directory| directory.join(MANIFEST_FILE).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cooked_data_is_found_beside_the_program_then_in_the_build() {
        let root = std::env::temp_dir().join(format!("open-world-found-{}", std::process::id()));
        let program = root.join("target").join("debug").join("open-world");
        assert_eq!(default_directory(&program), None, "nothing is cooked");
        let built = root.join("target").join("cooked").join("open-world");
        let beside = root.join("target").join("debug").join("open-world-assets");
        for directory in [built, beside] {
            std::fs::create_dir_all(&directory).expect("a directory");
            std::fs::write(directory.join(MANIFEST_FILE), "").expect("a manifest");
            assert_eq!(default_directory(&program), Some(directory));
        }
        std::fs::remove_dir_all(&root).expect("removed");
    }
}
