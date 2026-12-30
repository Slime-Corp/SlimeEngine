//! The history as the window shows it, and as the development channel says it.

use slime_channel::{
    Author, EditorFile, EditorHistory, StepAgent, StepAuthor, StepAuthors, actions,
};
use slime_world::World;

use crate::editor::Editor;
use crate::history::HistoryStep;
use crate::operation::Operation;
use crate::proposal::one_line;
use crate::shared::named_agent;
use crate::signature::Signature;

/// The steps of the level open, as the window shows them: the core alone changes them.
#[derive(Debug, Default)]
pub(crate) struct ShownHistory {
    done: Vec<ShownStep>,
    undone: Vec<ShownStep>,
    unwritten: usize,
    revision: u64,
}

impl ShownHistory {
    /// The steps done, the oldest first.
    pub(crate) fn done(&self) -> &[ShownStep] {
        &self.done
    }

    /// The steps undone, the next to do again first.
    pub(crate) fn undone(&self) -> &[ShownStep] {
        &self.undone
    }

    /// How many steps the level's file does not hold ([`Editor::unwritten`]).
    pub(crate) fn unwritten(&self) -> usize {
        self.unwritten
    }

    /// Counted up each time the steps done or undone change, which the history panel follows.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    /// The operations that find nothing to do now or may, by their names, each with why it cannot
    /// run, none when it can: what the window's menus grey and agents are told.
    pub(crate) fn unavailable(&self) -> [(&'static str, Option<&'static str>); 2] {
        let why = |steps: &[ShownStep], why| steps.is_empty().then_some(why);
        [
            (
                Operation::EditUndo.name(),
                why(&self.done, "no step is done"),
            ),
            (
                Operation::EditRedo.name(),
                why(&self.undone, "no step is undone"),
            ),
        ]
    }

    /// Follows the steps of `editor`.
    pub(super) fn follow(&mut self, editor: &Editor) {
        let done = ShownStep::follow(&mut self.done, editor.done());
        let undone = ShownStep::follow(&mut self.undone, editor.undone());
        if done || undone {
            self.revision += 1;
        }
        self.unwritten = editor.unwritten();
    }
}

/// A step of the history as its panel shows it.
#[derive(Clone, Debug)]
pub(crate) struct ShownStep {
    /// Its name.
    pub(crate) label: String,
    /// Who made it; none when it is not known.
    pub(crate) author: Option<Author>,
}

impl ShownStep {
    /// Makes `shown` show `steps`, in their order, and says whether it changed: the first of them
    /// that it shows already stay, and those past them alone are copied, as the core asks after
    /// each request, however long the history.
    fn follow<'h>(shown: &mut Vec<Self>, steps: impl Iterator<Item = HistoryStep<'h>>) -> bool {
        let mut steps = steps.peekable();
        let mut kept = 0;
        while let (Some(shown), Some(step)) = (shown.get(kept), steps.peek())
            && shown.label == step.label
            && shown.author == step.made.author
        {
            kept += 1;
            steps.next();
        }
        if kept == shown.len() && steps.peek().is_none() {
            return false;
        }
        shown.truncate(kept);
        shown.extend(steps.map(Self::from));
        true
    }

    /// Its name as the panel shows it: on one line where it fits, cleaned and cut as an agent's
    /// name is, since an agent chooses it as freely, and must not push out of sight who made the
    /// step nor draw a row of its own.
    pub(crate) fn name(&self) -> String {
        one_line(&self.label)
    }

    /// What the panel says of its author: `agent claude-code` ([`named_agent`]); or that the
    /// author is not known; nothing for the person, whose steps the panel leaves bare.
    pub(crate) fn by(&self) -> Option<String> {
        match &self.author {
            Some(Author::Person) => None,
            Some(Author::Agent(agent)) => Some(named_agent(agent)),
            Some(_) | None => Some("unknown author".to_owned()),
        }
    }
}

impl From<HistoryStep<'_>> for ShownStep {
    fn from(step: HistoryStep<'_>) -> Self {
        Self {
            label: step.label.to_owned(),
            author: step.made.author.clone(),
        }
    }
}

/// The history of `editor`, its level as `world` has it and its journal in the file `journal`, as
/// the development channel says it.
pub(super) fn said(editor: &Editor, world: &World, journal: String) -> EditorHistory {
    let mut agents = Vec::new();
    let done_by = editor
        .done()
        .map(|step| authors(step, &mut agents))
        .collect();
    let undone_by = editor
        .undone()
        .map(|step| authors(step, &mut agents))
        .collect();
    EditorHistory {
        level: editor.file().display().to_string(),
        files: files_of(editor, world),
        done: editor.done().map(|step| step.label.to_owned()).collect(),
        undone: editor.undone().map(|step| step.label.to_owned()).collect(),
        done_by,
        undone_by,
        agents,
        selection: editor.selection().iter().map(ToString::to_string).collect(),
        recovered: editor.recovered() as u64,
        journal,
        unwritten: editor.unwritten() as u64,
    }
}

/// Who made `step`, and who undid it or did it again last, as the development channel says it: its
/// agents by their places in `agents`, where each is added once.
fn authors(step: HistoryStep<'_>, agents: &mut Vec<StepAgent>) -> StepAuthors {
    let mut author = |by: &Signature| {
        let agent = by.agent().map(|agent| {
            let agent = StepAgent {
                name: agent.agent.name.clone(),
                version: agent.agent.version.clone(),
                client: agent.client.name.clone(),
                client_version: agent.client.version.clone(),
                executable: agent.executable.clone(),
                session: agent.session,
            };
            let place = agents.iter().position(|each| *each == agent);
            place.unwrap_or_else(|| {
                agents.push(agent);
                agents.len() - 1
            }) as u32
        });
        StepAuthor {
            author: author_word(by).to_owned(),
            agent,
            at: by.at,
        }
    };
    StepAuthors {
        made: author(step.made),
        moved: step.moved.map(author),
    }
}

/// What the development channel says of who `by` is.
fn author_word(by: &Signature) -> &'static str {
    match by.author {
        Some(Author::Person) => "person",
        Some(Author::Agent(_)) => "agent",
        Some(_) | None => "unknown",
    }
}

/// The steps that the agent of `asking` had undone or done again since `done` were, the last moved
/// first, at most [`actions::MAX_STEPS`], as the actions' family says them; and how many others.
pub(super) fn moved(
    editor: &Editor,
    done: usize,
    asking: &Author,
) -> (Vec<actions::StepMoved>, usize) {
    let now = editor.done().len();
    let moved = done.abs_diff(now);
    let told = moved.min(actions::MAX_STEPS);
    let steps = if now < done {
        let undone = editor.undone().take(told);
        undone.map(|step| step_moved(step, true, asking)).collect()
    } else {
        let again = editor.done().skip(now - told);
        let mut steps: Vec<_> = again.map(|step| step_moved(step, false, asking)).collect();
        steps.reverse();
        steps
    };
    (steps, moved - told)
}

/// `step`, which the agent of `asking` had undone or done again, as the actions' family says it.
fn step_moved(step: HistoryStep<'_>, undone: bool, asking: &Author) -> actions::StepMoved {
    let agent = step.made.agent();
    actions::StepMoved {
        label: step.label.to_owned(),
        undone,
        author: author_word(step.made).to_owned(),
        agent: agent.map(|agent| agent.agent.name.clone()),
        // The sessions' numbers start again at each run.
        yours: !step.recovered
            && matches!((agent, asking), (Some(made), Author::Agent(asks))
                if made.session == asks.session),
    }
}

/// The files of the level of `editor`, as `world` has it, as the development channel says them.
fn files_of(editor: &Editor, world: &World) -> Vec<EditorFile> {
    let ids = world.parts(editor.key()).map(|part| part.id);
    let ids = std::iter::once(".").chain(ids);
    ids.zip(editor.files(world))
        .map(|(id, file)| EditorFile {
            id: id.to_owned(),
            path: file.display().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signature::tests::agent;

    /// An agent cannot name itself so that its steps pass for the person's, or for steps of an
    /// unknown author.
    #[test]
    fn an_agent_s_steps_are_told_as_an_agent_s_whatever_it_names_itself() {
        let by = |name: &str| {
            let step = ShownStep {
                label: "Move".to_owned(),
                author: Some(Author::Agent(agent(name, 1))),
            };
            step.by().expect("an agent's")
        };
        // Braille's blank, which draws nothing.
        for name in ["", "\u{2800}\u{200b}"] {
            assert_eq!(by(name), "agent (no name)");
        }
        assert_eq!(by("unknown author"), "agent unknown author");
    }

    /// A step's name takes one line of bounded length, whatever an agent calls it.
    #[test]
    fn a_step_s_name_is_shown_on_one_line_and_cut() {
        let name = |label: &str| {
            let step = ShownStep {
                label: label.to_owned(),
                author: None,
            };
            step.name()
        };
        assert_eq!(name("Name the well a"), "Name the well a");
        assert_eq!(
            name("Tidy up\n\u{a0}\u{a0} \u{2028}Delete\u{202e} the gate"),
            "Tidy up Delete the gate"
        );
        let long = name(&"W".repeat(400));
        assert_eq!(long.chars().count(), uwui::agents::consent::SHOWN_NAME);
        assert_eq!(name("\n"), "(no name)");
    }

    /// The steps shown follow the history: those shown already stay as they are, not copied, and a
    /// step of the same name by another author is shown again.
    #[test]
    fn the_steps_shown_follow_the_history_and_keep_those_that_stay() {
        let person = Signature::person();
        let agent = Signature::now(Some(Author::Agent(agent("claude-code", 1))));
        let mut shown: Vec<ShownStep> = Vec::new();
        let first = |shown: &[ShownStep]| shown.first().map(|step| step.label.as_ptr());
        // Each history, whether it changes what is shown, and whether the first step shown stays,
        // its text where it was.
        for (now, changes, stays) in [
            (vec![], false, true),
            (vec![("a", &person), ("b", &person)], true, false),
            (vec![("a", &person), ("b", &person)], false, true),
            (
                vec![("a", &person), ("b", &person), ("c", &agent)],
                true,
                true,
            ),
            (vec![("a", &person), ("b", &agent)], true, true),
            (vec![("a", &person)], true, true),
            (vec![("a", &agent)], true, false),
            (vec![], true, false),
        ] {
            let before = first(&shown);
            let steps = now.iter().map(|&(label, made)| HistoryStep {
                label,
                made,
                moved: None,
                recovered: false,
            });
            assert_eq!(ShownStep::follow(&mut shown, steps), changes, "{now:?}");
            if stays {
                assert_eq!(first(&shown), before, "{now:?}");
            }
            assert!(
                shown
                    .iter()
                    .map(|step| (step.label.as_str(), &step.author))
                    .eq(now.iter().map(|&(label, by)| (label, &by.author)))
            );
        }
    }
}
