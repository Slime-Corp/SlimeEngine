//! What the window starts with, which the core has no part in.

use std::path::PathBuf;

use crate::program::{Lighting, Program};
use crate::session::DIRECTORY;

/// What the window is of, and the files of the user's state directory that keep its settings.
#[derive(Clone, Debug, Default)]
pub(crate) struct Setup {
    /// The name of the editor's program, which the window's title says.
    pub(super) program: &'static str,
    /// How the viewport lights the level.
    pub(super) lighting: Lighting,
    /// The project's default layout, which the program gives ([`Program::layout`]); none for the
    /// editor's own.
    pub(super) default_layout: Option<&'static str>,
    /// Whether the window opens the system's dialogs: not in a program that a tool started with a
    /// token, whose agent gives paths and could not see a dialog on its own compositor
    /// (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`).
    pub(super) dialogs: bool,
    /// The file that keeps which keys the user chose, Blender's way or not; none in tests and
    /// without a state directory.
    pub(super) keys: Option<PathBuf>,
    /// The file that keeps the flying speed last used in each level (`crate::speeds`); none in
    /// tests and without a state directory.
    pub(super) speeds: Option<PathBuf>,
    /// The file that keeps the window's layout
    /// (`docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`); none in tests, the
    /// image tests among them, and without a state directory; and none from the window's start, so
    /// that nothing writes over it, when the project's default cannot be read, the file can be
    /// neither read nor set aside, or it holds a layout of a later format.
    pub(super) layout: Option<PathBuf>,
}

impl Setup {
    /// That of the window of `program`, which keeps nothing of the user's, opening the system's
    /// dialogs if `dialogs`.
    pub(crate) fn of(program: &Program, dialogs: bool) -> Self {
        Self {
            program: program.name,
            lighting: program.lighting,
            default_layout: program.layout,
            dialogs,
            ..Self::default()
        }
    }

    /// The same, its settings kept in the user's state directory, if the environment gives one.
    pub(crate) fn kept(self) -> Self {
        let Some(directory) = slime_files::state_directory() else {
            return self;
        };
        let directory = directory.join(DIRECTORY);
        Self {
            // One choice of keys for every program of the editor: a person's hands are the same.
            keys: Some(directory.join("keys")),
            // One file of speeds for every program, by level.
            speeds: Some(directory.join("speeds")),
            // A layout for each program, the project's.
            layout: Some(directory.join(format!("{}.layout.kdl", self.program))),
            ..self
        }
    }
}
