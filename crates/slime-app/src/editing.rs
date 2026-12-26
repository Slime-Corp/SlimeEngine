//! What the run drives: a game's rules alone, or an editor's, which also answer what tools ask of
//! an editor through the development channel.

#[cfg(feature = "development")]
use std::path::Path;
#[cfg(feature = "development")]
use std::time::Instant;

#[cfg(feature = "development")]
use slime_sim::AppError;
use slime_sim::Simulation;
#[cfg(feature = "development")]
use slime_world::{Command, SceneLibrary, World};

/// Why a simulation that is not an editor answers nothing of what a tool asks of an editor.
#[cfg(feature = "development")]
const NOT_AN_EDITOR: &str = "the program is not an editor: it plays its level, and edits none";

/// The simulation of an editor, which answers what tools and agents ask of it through the
/// development channel (`docs/adr/0122-the-development-channel.md`,
/// `docs/adr/0135-the-editors-program.md`): what [`run_editor`](crate::run_editor) runs. A game
/// implements [`Simulation`] alone, which knows neither agents nor the channel.
#[cfg(feature = "development")]
pub trait Editing: Simulation {
    /// Applies `command`, which a tool sent through the development channel, made by `author`: an
    /// editor keeps the author with the step. By default, to the world, for good
    /// ([`World::carry_out`]).
    ///
    /// # Errors
    ///
    /// As [`Simulation::apply`].
    fn apply_for(
        &mut self,
        world: &mut World,
        command: &Command,
        author: &slime_channel::Author,
    ) -> Result<(), AppError> {
        let _ = author;
        world.carry_out(command).map_err(Into::into)
    }

    /// Answers what a tool asks of an editor through the development channel, `author` the agent
    /// that asks, between two steps, once the frame's commands are applied
    /// (`docs/adr/0135-the-editors-program.md`). A page of a list that it gives, the journal's, is
    /// bounded by `page`, the request's, and by `time_up`, which says whether the page's share of
    /// the frame has passed (`slime_channel::page::Pager`). A fault that keeps its code, as a stale
    /// cursor, is answered as [`Reply::Failed`](slime_channel::Reply).
    ///
    /// # Errors
    ///
    /// Why it cannot answer, which a tool reads as a refusal.
    fn edit(
        &mut self,
        world: &mut World,
        edit: &slime_channel::Edit,
        author: &slime_channel::Author,
        page: slime_channel::page::Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<slime_channel::Reply, AppError>;

    /// What agents are told of the actions that the editor declares, its operations: `None`, by
    /// default, leaves them to what its interface declares, as a game's are, none without one
    /// (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).
    fn actions(&self) -> Option<uwui::agents::actions::Offer<'_>> {
        None
    }

    /// Runs `call`, one of [`actions`](Self::actions) that `author` asks through the development
    /// channel, checked against what they declare and against what the interface keeps for the
    /// person: what came of it, as far as the editor knows. By default refused.
    ///
    /// # Errors
    ///
    /// Why it cannot run, which a tool reads as a refusal.
    fn run(
        &mut self,
        world: &mut World,
        call: uwui::declaration::Call,
        author: &slime_channel::Author,
    ) -> Result<slime_channel::actions::Reply, AppError> {
        let _ = (world, author);
        Err(format!("the program does not run `{}`", call.name()).into())
    }

    /// Answers what a tool asks of an editor that waits, a page of the journal from its end or a
    /// proposal, with `wait` ([`Edit::Journal`](slime_channel::Edit::Journal),
    /// [`Edit::Proposal`](slime_channel::Edit::Proposal)): `None` while what it waits for has
    /// not come, which the development channel asks again in each frame that runs, once its phases
    /// ran, until it gives a reply, its tool cancels it or its connection closes. It only reads:
    /// the channel asks it as often as it likes. Its page and `time_up` are as
    /// [`edit`](Self::edit)'s; a fault that keeps its code is answered as
    /// [`Reply::Failed`](slime_channel::Reply)
    /// (`docs/adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md`).
    ///
    /// # Errors
    ///
    /// Why it cannot answer, which a tool reads as a refusal.
    fn wait(
        &self,
        edit: &slime_channel::Edit,
        page: slime_channel::page::Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Option<slime_channel::Reply>, AppError>;

    /// The person took away, at the prompt or the mark, what `agent`, carried by `client`, may do
    /// here, down to `limit`: an editor takes it away in the game that it
    /// plays too
    /// (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
    /// By default, nothing.
    fn limit_agent(
        &mut self,
        agent: &slime_channel::Named,
        client: &slime_channel::Named,
        limit: slime_channel::AgentLimit,
    ) {
        let _ = (agent, client, limit);
    }

    /// Until when a step that an agent proposes waits, checking the last one having taken long: the
    /// development channel keeps the proposals in a line of their own, gives one a frame at most,
    /// the sessions taking turns, once no edit waits, and asks for a frame at that time, so that no
    /// proposal holds up what the agents that act change
    /// (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
    /// By default, none waits.
    fn proposals_wait(&self) -> Option<Instant> {
        None
    }

    /// Which agents' sessions are still there, `here` saying so of each by its number, in each
    /// frame of a run that has a development channel: what an editor holds for a session, a step
    /// that it proposed, goes with it
    /// (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
    /// By default, nothing.
    fn sessions(&mut self, here: &dyn Fn(u64) -> bool) {
        let _ = here;
    }

    /// Whether what a tool asks of an editor that changes its level or what it selects waits: as
    /// an editor's requests do while a person's gesture is under way
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`). The development channel keeps them, the
    /// editor's requests but those that read its history, its journal or the game that it plays,
    /// the actions run, and the values set and commands applied, in their order, and answers them
    /// at the first frame at which it no longer does, through [`edit`](Self::edit),
    /// [`run`](Self::run) and [`apply_for`](Self::apply_for); the tool waits meanwhile. What a tool reads is answered at
    /// once. By default, never.
    fn edits_wait(&self) -> bool {
        false
    }
}

/// The rules that a run drives, with what the development channel asks of them: a game's, which
/// refuse what only an editor answers, or an editor's.
pub(crate) enum Rules<'a> {
    /// [`run`](crate::run)'s.
    Game(&'a mut dyn Simulation),
    /// [`run_editor`](crate::run_editor)'s.
    #[cfg(feature = "development")]
    Editor(&'a mut dyn Editing),
}

impl Rules<'_> {
    /// What the host runs.
    pub(crate) fn simulation(&mut self) -> &mut dyn Simulation {
        match self {
            Self::Game(game) => *game,
            #[cfg(feature = "development")]
            Self::Editor(editor) => *editor,
        }
    }
}

#[cfg(feature = "development")]
impl Rules<'_> {
    /// [`Simulation::save`].
    pub(crate) fn save(&mut self, world: &World, file: &Path) -> Result<(), AppError> {
        self.simulation().save(world, file)
    }

    /// [`Simulation::scenes`].
    pub(crate) fn scenes(&mut self) -> Option<&mut SceneLibrary> {
        self.simulation().scenes()
    }

    /// [`Editing::apply_for`]; a game carries the command out as any other.
    pub(crate) fn apply_for(
        &mut self,
        host: &mut slime_sim::Host,
        command: Command,
        author: &slime_channel::Author,
    ) -> Result<(), AppError> {
        match self {
            Self::Game(game) => host.carry_out(*game, &command.into()),
            Self::Editor(editor) => editor.apply_for(host.world_mut(), &command, author),
        }
    }

    /// [`Editing::edit`], which a game refuses.
    pub(crate) fn edit(
        &mut self,
        world: &mut World,
        edit: &slime_channel::Edit,
        author: &slime_channel::Author,
        page: slime_channel::page::Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<slime_channel::Reply, AppError> {
        match self {
            Self::Game(_) => Err(NOT_AN_EDITOR.into()),
            Self::Editor(editor) => editor.edit(world, edit, author, page, time_up),
        }
    }

    /// [`Editing::actions`]; a game's are those of its interface.
    pub(crate) fn actions(&self) -> Option<uwui::agents::actions::Offer<'_>> {
        match self {
            Self::Game(_) => None,
            Self::Editor(editor) => editor.actions(),
        }
    }

    /// [`Editing::run`], which a game refuses.
    pub(crate) fn run(
        &mut self,
        world: &mut World,
        call: uwui::declaration::Call,
        author: &slime_channel::Author,
    ) -> Result<slime_channel::actions::Reply, AppError> {
        match self {
            Self::Game(_) => Err(NOT_AN_EDITOR.into()),
            Self::Editor(editor) => editor.run(world, call, author),
        }
    }

    /// [`Editing::wait`], which a game refuses.
    pub(crate) fn wait(
        &self,
        edit: &slime_channel::Edit,
        page: slime_channel::page::Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<Option<slime_channel::Reply>, AppError> {
        match self {
            Self::Game(_) => Err(NOT_AN_EDITOR.into()),
            Self::Editor(editor) => editor.wait(edit, page, time_up),
        }
    }

    /// [`Editing::limit_agent`]; a game has no other program to tell.
    pub(crate) fn limit_agent(
        &mut self,
        agent: &slime_channel::Named,
        client: &slime_channel::Named,
        limit: slime_channel::AgentLimit,
    ) {
        if let Self::Editor(editor) = self {
            editor.limit_agent(agent, client, limit);
        }
    }

    /// [`Editing::proposals_wait`]; a game refuses a proposal at once.
    pub(crate) fn proposals_wait(&self) -> Option<Instant> {
        match self {
            Self::Game(_) => None,
            Self::Editor(editor) => editor.proposals_wait(),
        }
    }

    /// [`Editing::sessions`]; a game holds nothing for a session.
    pub(crate) fn sessions(&mut self, here: &dyn Fn(u64) -> bool) {
        if let Self::Editor(editor) = self {
            editor.sessions(here);
        }
    }

    /// [`Editing::edits_wait`]; a game's never wait.
    pub(crate) fn edits_wait(&self) -> bool {
        match self {
            Self::Game(_) => false,
            Self::Editor(editor) => editor.edits_wait(),
        }
    }
}

#[cfg(all(test, feature = "development"))]
mod tests {
    use super::*;

    #[test]
    fn a_simulation_that_is_not_an_editor_refuses_what_a_tool_asks_of_an_editor() {
        let mut world = World::new();
        let mut game = ();
        let mut rules = Rules::Game(&mut game);
        let refused = rules.edit(
            &mut world,
            &slime_channel::Edit::Undo,
            &slime_channel::Author::Person,
            slime_channel::page::Page::new(1, usize::MAX),
            &mut || false,
        );
        let refused = refused.expect_err("refused");
        assert_eq!(refused.to_string(), NOT_AN_EDITOR);
        let refused = rules.wait(
            &slime_channel::Edit::Undo,
            slime_channel::page::Page::new(1, usize::MAX),
            &mut || false,
        );
        assert_eq!(refused.expect_err("refused").to_string(), NOT_AN_EDITOR);
    }
}
