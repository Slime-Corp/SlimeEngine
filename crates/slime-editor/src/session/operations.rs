//! The operations that the core runs, by their names, for the person and the agents alike; the last
//! of each of them, which `edit.repeat` runs again; and those that it hands to the window.

use std::collections::VecDeque;
use std::ops::ControlFlow;
use std::path::Path;

use slime_app::AppError;
use slime_channel::{Author, Reply};
use slime_math::DVec3;
use slime_world::{Command, World};
use uwui::action::Origin;
use uwui::declaration::Call;

use super::selected::{self, Selected};
use super::{NOT_OPENED, Session};
use crate::arrange::Way;
use crate::operation::{self, Changes, Operation};
use crate::panels;
use crate::shared::{Request, origin_of};
use crate::signature::Signature;

/// The window's operations that the core was asked to run, each with who asked it: the core fills
/// it, and the window takes them out to run them.
#[derive(Debug, Default)]
pub(crate) struct WindowOperations(VecDeque<(Call, Option<Author>)>);

impl WindowOperations {
    /// How many wait for the window.
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    /// Takes them all, the first asked first, for the window to run.
    pub(crate) fn take(&mut self) -> VecDeque<(Call, Option<Author>)> {
        std::mem::take(&mut self.0)
    }
}

/// Of how many people and agents the editor keeps the last operation that made a step, which
/// `edit.repeat` runs again: past it, the agent that made a step the longest ago has none. The
/// person always keeps theirs.
pub(super) const REPEATERS: usize = 16;

/// The last operation that made a step for each of those who asked for one: `edit.repeat` runs again
/// that of who asks it, never another's.
#[derive(Default)]
pub(super) struct Repeats {
    /// The latest last, at most [`REPEATERS`].
    pub(super) last: Vec<(Option<Author>, Call)>,
}

impl Repeats {
    /// The last operation that made a step for `by`.
    pub(super) fn of(&self, by: Option<&Author>) -> Option<&Call> {
        let mut last = self.last.iter();
        last.find(|(author, _)| author.as_ref() == by)
            .map(|(_, call)| call)
    }

    /// Keeps `call`, which made a step as `by` says.
    fn keep(&mut self, call: Call, by: &Signature) {
        self.last.retain(|(author, _)| *author != by.author);
        if self.last.len() == REPEATERS
            && let Some(oldest) = self
                .last
                .iter()
                .position(|(author, _)| matches!(author, Some(Author::Agent(_))))
        {
            self.last.remove(oldest);
        }
        self.last.push((by.author.clone(), call));
    }
}

/// What came of an operation: `Break`, its answer, when nothing more is to be done, or
/// `Continue`, the request that it makes of the core.
type Came = ControlFlow<Reply, Request>;

impl Session {
    /// Runs the operation that `call` names, asked as `by` says, as [`Session::handle`] says.
    pub(super) fn run_operation(
        &mut self,
        world: &mut World,
        call: Call,
        by: &Signature,
    ) -> Result<Reply, AppError> {
        let operation = Operation::of(&call)
            .filter(|_| operation::actions().declares(&call))
            .ok_or_else(|| format!("the editor has no operation `{}`", call.name()))?;
        let origin = origin_of(by.author.as_ref());
        operation::actions().allowed(operation.name(), origin, self.windowed)?;
        let request = match self.asked_by(world, operation, &call, by)? {
            ControlFlow::Break(reply) => return Ok(reply),
            ControlFlow::Continue(request) => request,
        };
        let reply = self.answer(world, request, by)?;
        if operation.changes() == Changes::Level {
            self.repeats.keep(call, by);
        }
        Ok(reply)
    }

    /// What `operation`, called by `call` as `by` says, asks of the core, or does at once.
    fn asked_by(
        &mut self,
        world: &mut World,
        operation: Operation,
        call: &Call,
        by: &Signature,
    ) -> Result<Came, AppError> {
        let origin = origin_of(by.author.as_ref());
        let label = operation.label().to_owned();
        let step = |label, commands: Vec<Command>| Request::Apply {
            label,
            commands,
            selection: None,
        };
        let done = Ok(ControlFlow::Break(Reply::Done));
        Ok(ControlFlow::Continue(match operation {
            Operation::FileOpen => {
                self.open_other(world, Path::new(call.text("path")))?;
                return done;
            }
            Operation::FileQuit => {
                self.quit = true;
                return done;
            }
            Operation::FileSave => Request::Write,
            Operation::EditUndo => Request::Undo,
            Operation::EditRedo => Request::Redo,
            Operation::EditSelectNone => Request::Select(Vec::new()),
            Operation::EditDrop | Operation::EditDropBottom => {
                let bottom = operation == Operation::EditDropBottom;
                let shown = &self.shared.borrow().level;
                let dropped = self
                    .dropper
                    .drops(self.editor.as_ref(), world, shown, bottom);
                step(label, dropped?)
            }
            Operation::EditCopy => {
                let text = self.selected(world)?.copied()?;
                if let Some(text) = self.agents.copied(origin, text) {
                    self.shared.borrow_mut().clipboard.copy(text);
                }
                return done;
            }
            // A window pastes what the system's clipboard holds, which it reads.
            Operation::EditPaste if self.windowed && !origin.is_agent() => {
                self.repeats.keep(call.clone(), by);
                return self.run_in_the_window(call, by);
            }
            Operation::EditPaste => Request::Paste {
                label,
                text: self.pasted(origin)?,
            },
            Operation::EditDuplicate => Request::Paste {
                label,
                text: self.selected(world)?.copied()?,
            },
            Operation::EditCreate => self.selected(world)?.created()?,
            Operation::EditDelete => self.selected(world)?.deleted(label)?,
            Operation::EditGroup => self.selected(world)?.grouped()?,
            Operation::FileNewPart => {
                let editor = self.editor.as_ref().ok_or(NOT_OPENED)?;
                let part = editor.new_part(world, call.text("name").trim())?;
                step(label, vec![part])
            }
            Operation::HierarchyMoveToFile => {
                let selected = self.selected(world)?;
                step(label, selected.moved_to_file(call.text("file"))?)
            }
            Operation::HierarchyMoveUp => self.selected(world)?.rearranged(label, Way::Up)?,
            Operation::HierarchyMoveDown => self.selected(world)?.rearranged(label, Way::Down)?,
            Operation::HierarchyOutdent => self.selected(world)?.rearranged(label, Way::Out)?,
            Operation::HierarchyIndent => self.selected(world)?.rearranged(label, Way::In)?,
            Operation::EditPlace => {
                let prefabs = &self.shared.borrow().level;
                let prefabs = prefabs.prefabs();
                selected::placed(self.editor.as_mut(), world, prefabs, call.text("prefab"))?
            }
            Operation::EditNudgeLeft => self.selected(world)?.nudged(label, DVec3::NEG_X)?,
            Operation::EditNudgeRight => self.selected(world)?.nudged(label, DVec3::X)?,
            Operation::EditNudgeForward => self.selected(world)?.nudged(label, DVec3::NEG_Z)?,
            Operation::EditNudgeBack => self.selected(world)?.nudged(label, DVec3::Z)?,
            Operation::EditNudgeUp => self.selected(world)?.nudged(label, DVec3::Y)?,
            Operation::EditNudgeDown => self.selected(world)?.nudged(label, DVec3::NEG_Y)?,
            Operation::EditGoToStep => {
                return self.go_to_step(world, call.whole("steps"), by);
            }
            Operation::PlayStart => {
                self.play.start(self.editor.as_mut(), world, &self.shared)?;
                return done;
            }
            Operation::PlayPause
            | Operation::PlayStep
            | Operation::PlaySpeed
            | Operation::PlayStop => {
                self.play.control(operation, call, &self.shared)?;
                return done;
            }
            Operation::EditRepeat => {
                let last = self.repeats.of(by.author.as_ref());
                let last = last.ok_or("no operation that you ran made a step yet")?;
                return self
                    .run_operation(world, last.clone(), by)
                    .map(ControlFlow::Break);
            }
            Operation::FileChoose
            | Operation::FileListenForAgents
            | Operation::EditChoosePrefab
            | Operation::FileNamePart
            | Operation::HierarchyChooseFile
            | Operation::EditHandlesMove
            | Operation::EditHandlesTurn
            | Operation::EditHandlesScale
            | Operation::EditHandlesLocal
            | Operation::EditSnap
            | Operation::ViewFrameSelection
            | Operation::ViewShadeLit
            | Operation::ViewShadeBaseColor
            | Operation::ViewShadeLight
            | Operation::ViewShadeNormals
            | Operation::ViewShadeShadows
            | Operation::ViewWireframe
            | Operation::EditRename
            | Operation::HierarchyPrevious
            | Operation::HierarchyNext
            | Operation::HierarchyFold
            | Operation::HierarchyUnfold
            | Operation::ViewSplit
            | Operation::ViewMovePanel
            | Operation::ViewClosePanel
            | Operation::ViewOpenPanel
            | Operation::ViewResetLayout
            | Operation::ViewKeysDefault
            | Operation::ViewKeysBlender
            | Operation::ViewPalette
            | Operation::ViewShortcuts => {
                return self.run_in_the_window(call, by);
            }
        }))
    }

    /// What is selected in the level open, which `world` holds.
    ///
    /// # Errors
    ///
    /// Without a level open.
    fn selected<'a>(&'a self, world: &'a World) -> Result<Selected<'a>, AppError> {
        Selected::of(self.editor.as_ref(), world)
    }

    /// The text that `origin` pastes without the system's clipboard: what an agent copied itself,
    /// or what the person copied.
    fn pasted(&mut self, origin: Origin) -> Result<String, AppError> {
        if origin.is_agent() {
            let text = self.agents.clipboard(origin);
            return Ok(
                text.ok_or("the agent that asks copied nothing: it pastes what it copied alone")?
            );
        }
        let shared = self.shared.borrow();
        let text = shared.clipboard.text().ok_or("nothing was copied")?;
        Ok(text.to_owned())
    }

    /// Has the window run `call`, asked as `by` says, at its next frame.
    ///
    /// # Errors
    ///
    /// For a panel moved to itself.
    fn run_in_the_window(&mut self, call: &Call, by: &Signature) -> Result<Came, AppError> {
        if Operation::of(call) == Some(Operation::ViewMovePanel) {
            panels::panel_move(call.text("panel"), call.text("to"))?;
        }
        let asked = (call.clone(), by.author.clone());
        self.shared.borrow_mut().operations.0.push_back(asked);
        Ok(ControlFlow::Break(Reply::Done))
    }

    /// Undoes or does again the steps that bring the level to where `steps`, a count of steps done
    /// after the first kept, puts it, each journaled as an undo or a redo signed `by`: what a row of
    /// the history panel goes to (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
    ///
    /// # Errors
    ///
    /// Without a level open, for a count below zero or above the steps done and undone, and as an undo or a redo fails: the level then stays at the step reached, the
    /// undos and redos before journaled.
    fn go_to_step(
        &mut self,
        world: &mut World,
        steps: i64,
        by: &Signature,
    ) -> Result<Came, AppError> {
        let editor = self.editor.as_ref().ok_or("no level is open")?;
        let (done, undone) = (editor.done().count(), editor.undone().count());
        let steps = usize::try_from(steps)
            .ok()
            .filter(|&steps| steps <= done + undone)
            .ok_or_else(|| {
                format!(
                    "the history holds {} steps, done and undone: none goes to {steps}",
                    done + undone
                )
            })?;
        for moved in 0..steps.abs_diff(done) {
            let next = if steps < done {
                Request::Undo
            } else {
                Request::Redo
            };
            if let Err(error) = self.answer(world, next, by) {
                return Err(match moved {
                    0 => error,
                    _ => format!(
                        "{moved} steps moved, then it stopped: {}",
                        slime_app::error_chain(&*error)
                    )
                    .into(),
                });
            }
        }
        Ok(ControlFlow::Break(Reply::Done))
    }
}
