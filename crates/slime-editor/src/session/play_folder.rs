//! Play's folder: the level as the editor has it, which the game played reads, and the run that it
//! saves.

use std::fs;
use std::io;
use std::path::Path;

use slime_assets::AssetId;

/// Makes `directory`, which holds what is the person's where every account of the machine reads: on
/// Unix, for them alone. It fails where something has that name already.
pub(super) fn make_private(directory: &Path) -> io::Result<()> {
    let mut private = fs::DirBuilder::new();
    private.recursive(false);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    private.create(directory)
}

/// Writes `texts`, the scene files of a level by their asset IDs, into Play's directory, where the
/// game reads them in place of its cooked ones: every one beside its place first, so that a disk
/// without room leaves those of before. One that cannot be renamed then leaves some of each, and
/// the game is not started, nor told.
pub(crate) fn write_scenes(directory: &Path, texts: Vec<(AssetId, String)>) -> io::Result<()> {
    let mut beside = Vec::with_capacity(texts.len());
    for (id, text) in texts {
        let file = directory.join(format!("{id}.scene"));
        let part = directory.join(format!("{id}.scene.part"));
        fs::write(&part, text)?;
        beside.push((part, file));
    }
    beside
        .into_iter()
        .try_for_each(|(part, file)| fs::rename(part, file))
}
