//! The editor's operations: every action that its menus, its shortcuts, its palette and agents run,
//! declared once to `uwui` (`docs/adr/0156-the-editors-window-and-its-operations.md`,
//! `docs/adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md`).
//!
//! An operation is added in one line of the table below: what matches on [`Operation`] then refuses
//! to compile until it says what runs it.

use std::sync::{Arc, LazyLock};

use uwui::declaration::{Actions, Asks, Call, Declaration, Parameter, ParameterKind, Value};

use crate::panels::{EDGES, FLOAT, PANELS};

/// What an operation changes, which gives its family, by which agents find it, what it asks of who
/// runs it, and whether undo takes it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changes {
    /// It moves through the history, undoing or doing again a step, and enters it no more than
    /// that.
    History,
    /// The level's file, or which level is open.
    File,
    /// What is selected, which is not a step.
    Selection,
    /// The level, by a step of the history that it makes.
    Level,
    /// What the editor copied, and the system's clipboard.
    Clipboard,
    /// The game that Play runs.
    Play,
    /// What the editor's window shows.
    Window,
    /// The program: quitting it.
    Program,
    /// What the person set for every run of the editor: their keys, their panels' places.
    Settings,
    /// Which agents reach the editor.
    Agents,
}

impl Changes {
    /// The family of the operations that change it: `history`, `file`, `selection`, `level`,
    /// `clipboard`, `play`, `window`, `program`, `settings`, `agents`.
    pub fn family(self) -> &'static str {
        match self {
            Self::History => "history",
            Self::File => "file",
            Self::Selection => "selection",
            Self::Level => "level",
            Self::Clipboard => "clipboard",
            Self::Play => "play",
            Self::Window => "window",
            Self::Program => "program",
            Self::Settings => "settings",
            Self::Agents => "agents",
        }
    }

    /// What it asks of who changes it: an agent that the person lets act changes all but the
    /// person's settings, which outlive the run and which no undo gives back
    /// (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`), and
    /// who reaches the editor. Turning the listening on would open the door to every agent that the
    /// person once granted always
    /// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    pub fn asks(self) -> Asks {
        match self {
            Self::Settings | Self::Agents => Asks::Person,
            Self::History
            | Self::File
            | Self::Selection
            | Self::Level
            | Self::Clipboard
            | Self::Play
            | Self::Window
            | Self::Program => Asks::Act,
        }
    }
}

/// Makes [`Operation`] of its table, a line for each: its variant, its name, its label, what it
/// changes, and what it does.
macro_rules! operations {
    ($($(#[$note:meta])* $variant:ident: $name:literal, $label:literal, $changes:ident,
        $does:literal;)*) => {
        /// An operation of the editor.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Operation {
            $($(#[$note])* #[doc = $does] $variant,)*
        }

        impl Operation {
            /// Every operation, in the order in which the palette and agents list them.
            pub const ALL: &[Self] = &[$(Self::$variant),*];

            /// The name that runs it, which the tables of shortcuts and agents give: `file.save`.
            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)* }
            }

            /// What a person reads in a menu or the palette: `Save`.
            pub fn label(self) -> &'static str {
                match self { $(Self::$variant => $label,)* }
            }

            /// What it changes.
            pub fn changes(self) -> Changes {
                match self { $(Self::$variant => Changes::$changes,)* }
            }

            /// What it does, in a sentence, which agents read.
            fn does(self) -> &'static str {
                match self { $(Self::$variant => $does,)* }
            }
        }
    };
}

// Their shortcuts are the editor's table of shortcuts' ([`SHORTCUTS`]), the one place that binds
// keys.
operations! {
    FileChoose: "file.choose", "Open a level…", Window,
        "Opens the system's dialog to choose a level's file, or a field to type its path where there is none.";
    FileOpen: "file.open", "Open a level", File,
        "Opens the level of a scene file in place of the one open, whose steps its journal keeps.";
    FileSave: "file.save", "Save", File,
        "Writes the level to its scene file.";
    // The files of a level (`docs/adr/0362-levels-of-several-files.md`).
    FileNewPart: "file.new_part", "Make a file of the level", Level,
        "Adds a file to the level, empty, which the next save makes beside the level's own.";
    FileNamePart: "file.name_part", "Make a file of the level…", Window,
        "Asks for the name of a file to add to the level.";
    // The person's door to agents that the editor did not start: each that comes is asked about
    // (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    FileListenForAgents: "file.listen_for_agents", "Listen for agents", Agents,
        "Starts or stops listening for agents that the editor did not start; the person answers for each that comes.";
    FileQuit: "file.quit", "Quit", Program,
        "Quits the editor; the steps not written to the level's file stay in its journal.";
    EditUndo: "edit.undo", "Undo", History,
        "Undoes the last step, whoever made it.";
    EditRedo: "edit.redo", "Redo", History,
        "Does again the step undone last.";
    EditSelectNone: "edit.select_none", "Select nothing", Selection,
        "Selects nothing.";
    EditCreate: "edit.create", "Create an entity", Level,
        "Creates an entity at the level's root, at the middle of what is selected or at the origin, and selects it.";
    EditDelete: "edit.delete", "Delete", Level,
        "Deletes what is selected, with what lies below it in the hierarchy.";
    EditDuplicate: "edit.duplicate", "Duplicate", Level,
        "Copies what is selected, in the same place, without touching the clipboard, and selects the copy.";
    EditCopy: "edit.copy", "Copy", Clipboard,
        "Copies what is selected to the clipboard; an agent's copy goes to one of its own, not to the person's.";
    EditPaste: "edit.paste", "Paste", Level,
        "Pastes the entities that the clipboard holds, and selects them; an agent pastes what it copied.";
    EditGroup: "edit.group", "Group", Level,
        "Puts what is selected under a new entity, `group`, at its middle, each entity staying where it is, and selects the group.";
    EditRepeat: "edit.repeat", "Repeat the last operation", Level,
        "Runs again the last operation that made a step, on what is selected now.";
    EditNudgeLeft: "edit.nudge_left", "Nudge left", Level,
        "Moves what is selected by 0.25 metres towards the world's -X.";
    EditNudgeRight: "edit.nudge_right", "Nudge right", Level,
        "Moves what is selected by 0.25 metres towards the world's +X.";
    EditNudgeForward: "edit.nudge_forward", "Nudge forward", Level,
        "Moves what is selected by 0.25 metres towards the world's -Z.";
    EditNudgeBack: "edit.nudge_back", "Nudge back", Level,
        "Moves what is selected by 0.25 metres towards the world's +Z.";
    EditNudgeUp: "edit.nudge_up", "Nudge up", Level,
        "Moves what is selected by 0.25 metres towards the world's +Y.";
    EditNudgeDown: "edit.nudge_down", "Nudge down", Level,
        "Moves what is selected by 0.25 metres towards the world's -Y.";
    EditChoosePrefab: "edit.choose_prefab", "Place a prefab…", Window,
        "Opens the palette on the prefabs that the level can place.";
    EditPlace: "edit.place", "Place a prefab", Level,
        "Places a prefab at the level's root, at the middle of what is selected or at the origin, and selects it.";
    EditGoToStep: "edit.go_to_step", "Go to a step of the history", History,
        "Undoes or does again as many steps as it takes to stand at one of the history's.";
    EditDrop: "edit.drop", "Drop on what lies below", Level,
        "Moves what is selected down until its origin meets what lies below.";
    EditDropBottom: "edit.drop_bottom", "Drop its bottom on what lies below", Level,
        "Moves what is selected down until its meshes' lowest point meets what lies below.";
    EditHandlesMove: "edit.handles_move", "Move", Window,
        "Shows the handles that move what is selected.";
    EditHandlesTurn: "edit.handles_turn", "Turn", Window,
        "Shows the handles that turn what is selected.";
    EditHandlesScale: "edit.handles_scale", "Scale", Window,
        "Shows the handles that scale what is selected.";
    EditHandlesLocal: "edit.handles_local", "Handles in the selection's axes", Window,
        "Turns the handles to the selection's own axes, or back to the world's.";
    EditSnap: "edit.snap", "Snap", Window,
        "Has the handles move, turn and scale by steps of 0.25 metres, 15 degrees and 0.1, or freely again.";
    PlayStart: "play.start", "Play", Play,
        "Starts the game on the level as it is now, written or not.";
    PlayPause: "play.pause", "Pause or resume", Play,
        "Pauses the game that plays, or resumes it.";
    PlayStep: "play.step", "Step", Play,
        "Runs one step of the game that plays, and pauses it.";
    PlaySpeed: "play.speed", "Speed of game time", Play,
        "Runs the game that plays faster or slower.";
    PlayStop: "play.stop", "Stop", Play,
        "Stops the game that plays, or the one that starts.";
    ViewFrameSelection: "view.frame_selection", "Frame the selection", Window,
        "Moves the active viewport's camera so that it shows what is selected.";
    ViewShadeLit: "view.shade_lit", "Lit", Window,
        "Draws the active viewport as the game does.";
    ViewShadeBaseColor: "view.shade_base_color", "Base color", Window,
        "Draws the active viewport in the materials' base colors, without light.";
    ViewShadeLight: "view.shade_light", "Light alone", Window,
        "Draws the active viewport with its light alone, without the materials' colors.";
    ViewShadeNormals: "view.shade_normals", "Normals", Window,
        "Draws the active viewport in the directions that the surfaces face.";
    ViewShadeShadows: "view.shade_shadows", "Shadows", Window,
        "Draws the active viewport with its shadows' cascades told apart.";
    ViewWireframe: "view.wireframe", "Wireframe of the selection", Window,
        "Shows or hides the triangles' edges of what is selected, in the active viewport.";
    // The hierarchy's (`docs/adr/0167-the-hierarchy.md`).
    EditRename: "edit.rename", "Rename", Window,
        "Starts the rename of the entity selected, in the hierarchy.";
    HierarchyPrevious: "hierarchy.previous", "Select the row above", Window,
        "Selects the row above in the hierarchy.";
    HierarchyNext: "hierarchy.next", "Select the row below", Window,
        "Selects the row below in the hierarchy.";
    HierarchyFold: "hierarchy.fold", "Fold, or select the parent", Window,
        "Folds the row selected in the hierarchy, or selects its parent if it is folded.";
    HierarchyUnfold: "hierarchy.unfold", "Unfold, or select the first child", Window,
        "Unfolds the row selected in the hierarchy, or selects its first child if it is unfolded.";
    // Rearranging it (`docs/adr/0168-rearranging-the-hierarchy.md`).
    HierarchyMoveUp: "hierarchy.move_up", "Move up among the siblings", Level,
        "Moves what is selected before its previous sibling.";
    HierarchyMoveDown: "hierarchy.move_down", "Move down among the siblings", Level,
        "Moves what is selected after its next sibling.";
    HierarchyOutdent: "hierarchy.outdent", "Move out of the parent", Level,
        "Moves what is selected out of its parent, after it.";
    HierarchyIndent: "hierarchy.indent", "Move into the sibling above", Level,
        "Moves what is selected into its previous sibling, last.";
    HierarchyMoveToFile: "hierarchy.move_to_file", "Move to a file of the level", Level,
        "Moves what is selected, children of the level's root, to another file of the level.";
    HierarchyChooseFile: "hierarchy.choose_file", "Move to a file of the level…", Window,
        "Opens the palette on the files of the level that what is selected can move to.";
    ViewSplit: "view.split", "Two viewports", Window,
        "Shows the level in two viewports, or in one again.";
    ViewMovePanel: "view.move_panel", "Move a panel", Window,
        "Moves a panel of the window: beside another as a tab, to an edge, or afloat.";
    ViewClosePanel: "view.close_panel", "Close a panel", Window,
        "Closes a panel of the window.";
    ViewOpenPanel: "view.open_panel", "Open a panel", Window,
        "Shows a panel of the window, where it was when it closed.";
    ViewResetLayout: "view.reset_layout", "Reset layout", Settings,
        "Lays the panels out as the project does.";
    ViewKeysDefault: "view.keys_default", "Keys of most editors", Settings,
        "Uses the keys of most editors, from now on.";
    ViewKeysBlender: "view.keys_blender", "Keys of Blender", Settings,
        "Uses the keys of Blender, from now on.";
    ViewPalette: "view.palette", "Find an operation", Window,
        "Opens the palette, which finds an operation by its name.";
    ViewShortcuts: "view.shortcuts", "Show the shortcuts", Window,
        "Shows every shortcut.";
}

impl Operation {
    /// The operation that `call` runs, if it is one of the editor's.
    pub fn of(call: &Call) -> Option<Self> {
        Self::named(call.name())
    }

    /// The operation named `name`, if there is one.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|operation| operation.name() == name)
    }

    /// The call that runs it, which takes no parameter.
    ///
    /// # Panics
    ///
    /// If it takes one: a mistake of the editor's own code, which gives it none.
    pub fn call(self) -> Call {
        actions()
            .bare_call(self.name())
            .unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// The call that runs it with `arguments`, in the order of its parameters.
    ///
    /// # Panics
    ///
    /// If it takes others: a mistake of the editor's own code, which gives them.
    pub(crate) fn call_with<T: Into<Value>>(self, arguments: impl IntoIterator<Item = T>) -> Call {
        let parameters = self.parameters();
        let named = parameters
            .iter()
            .map(Parameter::name)
            .zip(arguments.into_iter().map(Into::into));
        actions()
            .call(self.name(), named)
            .unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// The call that runs it with `words`, its arguments in their order as a command line gives
    /// them, a number written as one.
    ///
    /// # Errors
    ///
    /// When it takes others: which.
    pub(crate) fn call_with_words(
        self,
        words: impl IntoIterator<Item = String>,
    ) -> Result<Call, String> {
        let parameters = self.parameters();
        let words: Vec<String> = words.into_iter().collect();
        if words.len() != parameters.len() {
            let names: Vec<&str> = parameters.iter().map(Parameter::name).collect();
            return Err(format!(
                "`{}` takes {} arguments, {}, not {}",
                self.name(),
                names.len(),
                names.join(", "),
                words.len()
            ));
        }
        let arguments = parameters.iter().zip(words).map(|(parameter, word)| {
            let value = match parameter.kind() {
                ParameterKind::Whole => word.parse().ok().map(Value::Whole),
                ParameterKind::Number => word.parse().ok().map(Value::Number),
                _ => None,
            };
            (parameter.name(), value.unwrap_or(Value::Text(word)))
        });
        actions()
            .call(self.name(), arguments)
            .map_err(|refused| refused.to_string())
    }

    /// Whether it changes, copies or renames what is selected, whichever entities those are, or
    /// selects from there: an agent runs it on the selection that it saw last alone.
    pub(crate) fn is_on_the_selection(self) -> bool {
        matches!(
            self,
            Self::EditDelete
                | Self::EditDuplicate
                | Self::EditCopy
                | Self::EditGroup
                | Self::EditNudgeLeft
                | Self::EditNudgeRight
                | Self::EditNudgeForward
                | Self::EditNudgeBack
                | Self::EditNudgeUp
                | Self::EditNudgeDown
                | Self::EditDrop
                | Self::EditDropBottom
                | Self::EditRename
                | Self::HierarchyMoveUp
                | Self::HierarchyMoveDown
                | Self::HierarchyOutdent
                | Self::HierarchyIndent
                | Self::HierarchyMoveToFile
                | Self::HierarchyPrevious
                | Self::HierarchyNext
                | Self::HierarchyFold
                | Self::HierarchyUnfold
        )
    }

    /// Its parameters, in their order.
    fn parameters(self) -> Vec<Parameter> {
        let panels = || PANELS.iter().map(|&(name, _)| name);
        match self {
            Self::FileOpen => vec![Parameter::path(
                "path",
                "The level's scene file; a relative path starts from the directory that the editor was \
                 started in.",
            )],
            Self::FileNewPart => vec![Parameter::text(
                "name",
                "The file's name in the level, `north` for north.scene.",
            )],
            Self::HierarchyMoveToFile => vec![Parameter::text(
                "file",
                "The file's name in the level, or `.` for the level's own.",
            )],
            Self::EditPlace => vec![Parameter::text(
                "prefab",
                "The prefab's asset ID, or its name: the source file that it is cooked from.",
            )],
            Self::EditGoToStep => vec![Parameter::whole(
                "steps",
                "How many steps are done once there, counted from the first that the history keeps.",
            )],
            Self::PlaySpeed => vec![Parameter::number(
                "speed",
                "How many times faster than real time, from 0.01 to 100: 1 for real time.",
            )],
            Self::ViewMovePanel => vec![
                Parameter::one_of("panel", "The panel.", panels()),
                Parameter::one_of(
                    "to",
                    "The panel to lie with, the edge of the window, or afloat.",
                    panels()
                        .chain(EDGES.iter().map(|&(name, _)| name))
                        .chain([FLOAT]),
                ),
            ],
            Self::ViewClosePanel | Self::ViewOpenPanel => {
                vec![Parameter::one_of("panel", "The panel.", panels())]
            }
            _ => Vec::new(),
        }
    }

    /// What the editor declares of it.
    fn declared(self) -> Declaration {
        let changes = self.changes();
        // What an agent must have seen, which the session asks (`crate::seen`).
        let asked = if changes == Changes::History {
            " An agent that did not see the history as it is now is refused."
        } else if self.is_on_the_selection() {
            " An agent that did not see what is selected now is refused."
        } else {
            ""
        };
        let mut declared = Declaration::new(self.name(), self.label(), changes.family())
            .described(format!("{}{asked}", self.does()));
        for parameter in self.parameters() {
            declared = declared.takes(parameter);
        }
        if changes.asks() == Asks::Act {
            declared = declared.for_agents();
        }
        if changes == Changes::Level {
            declared = declared.undoable();
        }
        if matches!(
            changes,
            Changes::Window | Changes::Settings | Changes::Agents
        ) {
            declared = declared.in_the_window();
        }
        match self {
            Self::EditUndo => declared.undoes(),
            Self::EditRedo => declared.redoes(),
            _ => declared,
        }
    }
}

/// The editor's operations, declared.
pub fn actions() -> &'static Arc<Actions> {
    static ACTIONS: LazyLock<Arc<Actions>> = LazyLock::new(|| {
        let declared = Operation::ALL.iter().map(|operation| operation.declared());
        Arc::new(Actions::new(declared).expect("the editor's operations make a set"))
    });
    &ACTIONS
}

/// The editor's table of shortcuts, a document of `uwui`'s notation
/// (`uwui::shortcuts`), whose every command is an operation's name, but those of the scope
/// `viewport`, which are [`GESTURES`].
pub const SHORTCUTS: &str = include_str!("../editor.keys.kdl");

/// What the buttons of the mouse do over the viewport, by the commands that the tables of shortcuts
/// name, each with what the sheet of shortcuts reads for it: no operations, as a button is held.
pub const GESTURES: &[(&str, &str)] = &[
    ("fly", "Fly"),
    ("orbit", "Orbit"),
    ("pan", "Pan"),
    ("select", "Select, Shift adding"),
    ("through", "Select what lies behind"),
];

/// What Blender's way changes of [`SHORTCUTS`], laid over it when a person turns it on, *View* >
/// *Keys of Blender* (`view.keys_blender`): the middle button orbits, Alt and a click go through
/// what lies behind, and a few keys are Blender's
/// (`docs/adr/0160-two-viewports-and-blenders-way.md`).
pub const BLENDER_SHORTCUTS: &str = include_str!("../editor-blender.keys.kdl");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_is_declared_told_and_found_by_its_name() {
        assert_eq!(actions().iter().len(), Operation::ALL.len());
        for (&operation, declared) in Operation::ALL.iter().zip(actions().iter()) {
            assert_eq!(declared.name(), operation.name());
            assert_eq!(Operation::named(operation.name()), Some(operation));
            assert!(declared.description().ends_with('.'), "{operation:?}");
            assert_eq!(
                declared.is_undoable(),
                operation.changes() == Changes::Level,
                "{operation:?}"
            );
        }
        assert_eq!(Operation::named("file.nothing"), None);
        for (gesture, _) in GESTURES {
            assert_eq!(Operation::named(gesture), None, "a gesture is no action");
        }
    }

    #[test]
    fn the_persons_alone_are_their_settings_and_who_reaches_the_editor() {
        let persons: Vec<&str> = actions()
            .iter()
            .filter(|declared| declared.asks() == Asks::Person)
            .map(Declaration::name)
            .collect();
        let expected = [
            "file.listen_for_agents",
            "view.reset_layout",
            "view.keys_default",
            "view.keys_blender",
        ];
        assert_eq!(persons, expected);
    }
}
