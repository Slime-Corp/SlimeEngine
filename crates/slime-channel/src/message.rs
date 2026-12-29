//! The messages of the protocol, and their encoding.

use serde::{Deserialize, Serialize};
use uwui_agent::{Fault, Level, Value, actions, interface};

use uwui_agent::AgentError;
use uwui_agent_channel::ChannelError;

use crate::EDITING;

/// What a person's decision leaves an agent in a game that an editor plays
/// ([`Request::LimitAgent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AgentLimit {
    /// It looks alone, until the person lets it act in the game itself.
    LookOnly,
    /// It is let go, and no secret that it holds lets it in again.
    Detached,
}

/// What a tool asks a game once its hello is welcomed, each answered by a [`Reply`]: requests of
/// the families of play, the world, editing, the interface and the declared actions
/// ([`FAMILIES`](crate::FAMILIES)), each named on the wire by its method, `play/pause`. Its `serde`
/// form writes and reads every request but [`Request::Edit`], [`Request::Interface`] and
/// [`Request::Actions`], which cross as the requests of their families that they hold,
/// `editing/undo`, `interface/elements`, `actions/run`: serializing them alone fails, and reading
/// never gives them.
///
/// Entities are named by their persistent identities, `zone/door`; components by their types'
/// names, `Transform`; parts of components by property paths, `translation.x`; values, given and
/// answered, as text in the engine's notation, `12.5`, `{ x = 1.0, y = 0.0, z = 2.0 }`
/// (`slime_serialize::format`), which the game reads with the types it knows. Keys are named by
/// their position on the keyboard, as `slime_platform::KeyCode` names them: `KeyW`, `Escape`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "method", content = "params")]
pub enum Request {
    /// The game's state: [`Reply::State`].
    #[serde(rename = "play/state")]
    State,
    /// Pauses game time.
    #[serde(rename = "play/pause")]
    Pause,
    /// Lets game time run again, which drops the steps asked for and not run yet.
    #[serde(rename = "play/resume")]
    Resume,
    /// Runs that many fixed steps of game time, while it is paused, over as many frames as they take:
    /// answered once they have all run.
    #[serde(rename = "play/step")]
    Step {
        /// How many.
        steps: u32,
    },
    /// Sets the speed of game time, a number from 0.01 to 100.
    #[serde(rename = "play/speed")]
    Speed {
        /// The speed.
        speed: f64,
    },
    /// Asks the game to stop, as its window closed would.
    #[serde(rename = "play/stop")]
    Stop,
    /// Minimizes the game's window, as the user would, and answers at once: the compositor hides
    /// it. Only the user shows it again: on Wayland, a program cannot. It fails in a run without a
    /// window.
    #[serde(rename = "play/minimize")]
    Minimize,
    /// Takes away, for the rest of the run, what an agent may do in the game, attached to it or not
    /// yet, as the person took it away in the editor that plays the game
    /// (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
    /// It fails for any tool but the one that drives the game for the person
    /// (`uwui_agent_channel::Incoming::for_the_person`).
    #[serde(rename = "play/limit_agent")]
    LimitAgent {
        /// The agent, by the name that it gives itself, its version aside.
        agent: String,
        /// Its client, by the name that it gives itself, its version aside.
        client: String,
        /// What it may do from now on.
        to: AgentLimit,
    },
    /// A page of the entities whose name or persistent identity holds `filter`, whatever its
    /// case, in the order of the world's slots: [`Reply::Entities`], with `next` while more may
    /// follow (`uwui_agent::page`). An entity alive from the first page to the last is listed
    /// once; one spawned or despawned between pages may be or not. A cursor of a world that
    /// another took the place of, as a run loaded, is stale.
    #[serde(rename = "world/entities")]
    Entities {
        /// What to look for; empty for every entity.
        filter: String,
        /// Where the page starts: the `next` of the page before; none for the list's start.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cursor: Option<String>,
        /// The most entities wanted; none for the game's most (`uwui_agent::page::MAX_ITEMS`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        /// The most bytes of JSON that the entities take; none for the game's most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes: Option<u64>,
    },
    /// An entity and its components: [`Reply::Entity`].
    #[serde(rename = "world/entity")]
    Entity {
        /// Its persistent identity.
        entity: String,
    },
    /// Sets a part of a component, as the world's `Command::SetProperty` does.
    #[serde(rename = "world/set_property")]
    SetProperty {
        /// The entity, by its persistent identity.
        entity: String,
        /// The component's type, by its name.
        component: String,
        /// The part, as a property path; empty for the whole component.
        path: String,
        /// The new value, as text in the engine's notation.
        value: String,
    },
    /// Puts a key down, as the player would, from the next frame on, until [`Request::Release`], or
    /// the session ends or may no longer act.
    #[serde(rename = "play/press")]
    Press {
        /// The key, by its position.
        key: String,
    },
    /// Lets a key go.
    #[serde(rename = "play/release")]
    Release {
        /// The key, by its position.
        key: String,
    },
    /// The image that the game shows, or the part of it that one of its views draws:
    /// [`Reply::Image`], once the next frame is drawn. It fails in a run without a window, where
    /// the window's system does not let its images be copied, and for a view that the frame does
    /// not draw.
    #[serde(rename = "play/capture")]
    Capture {
        /// The view, by the name that [`GameState::views`] gives; empty for the whole image.
        view: String,
    },
    /// Sets a part of the settings of one of the game's views, as [`Request::SetProperty`] sets a
    /// part of a component, from the game's next frame: its render scale, anti-aliasing, mode of
    /// debugging or passes, which [`ViewSummary::settings`] gives; a new render scale once the
    /// view's size has held still, as its renderer makes its targets. It fails for a view that the
    /// last frame did not draw, or whose settings the game does not give, and for a value that its
    /// type, or the range of its field, refuses.
    #[serde(rename = "play/set_view_settings")]
    SetViewSettings {
        /// The view, by the name that [`GameState::views`] gives.
        view: String,
        /// The part, as a property path, `debug`; empty for the whole settings.
        path: String,
        /// The new value, as text in the engine's notation, `"Normals"`.
        value: String,
    },
    /// The entity drawn at a pixel of the game's image, or of one of its views: [`Reply::Picked`],
    /// once the game has picked it, a frame or more later (`docs/adr/0130-picking.md`). It fails in
    /// a run without a window, for a view that the frame does not draw, for a pixel outside the
    /// image or the view, and in a game that does not pick, or that gives no answer, as one whose
    /// GPU device was lost.
    #[serde(rename = "play/pick")]
    Pick {
        /// The view, by the name that [`GameState::views`] gives; empty for the whole image, where
        /// the pixel is the last view's that the frame drew there.
        view: String,
        /// The pixel's column, from the left of the image or the view.
        x: u32,
        /// Its row, from the top.
        y: u32,
    },
    /// One of the game's reports, by the name that [`GameState::reports`] gives: [`Reply::Report`].
    /// It fails for a name that the game gives no report under.
    #[serde(rename = "play/report")]
    Report {
        /// The report's name, `assets`.
        name: String,
    },
    /// A page of the lines of the game's log after the line numbered `after`: [`Reply::Logs`],
    /// `partial` when lines kept after them were left for the next page, asked after the last
    /// line given.
    #[serde(rename = "play/logs")]
    Logs {
        /// The number of the last line already read; 0 for the oldest that the game keeps.
        after: u64,
        /// The most lines wanted; none for the game's most (`uwui_agent::page::MAX_ITEMS`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        /// The most bytes of JSON that the lines take; none for the game's most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes: Option<u64>,
    },
    /// Saves the run to a file, as the game saves its own runs. It fails for a game that does not
    /// save its runs.
    #[serde(rename = "play/save")]
    Save {
        /// The file, a path on the game's machine.
        file: String,
    },
    /// Loads the run of the save in a file in place of the run, as the game resumes its own saves.
    /// It fails for a game that does not save its runs, and for a save that it does not resume,
    /// which leaves the run as it is.
    #[serde(rename = "play/load")]
    Load {
        /// The file, a path on the game's machine.
        file: String,
    },
    /// Applies `commands`, each the text of a command of the world (`slime_world::Command::write`),
    /// read as the game's world is when it comes and applied through the game's rules, in their
    /// order: what an editor sends the game that it plays (`docs/adr/0165-editing-while-playing.md`).
    /// It fails at the first command that the game refuses, saying which and why, those before it
    /// applied and those after it not. An editor makes each command a step of its own.
    #[serde(rename = "world/apply")]
    Apply {
        /// The commands, as text.
        commands: Vec<String>,
    },
    /// Asks an editor, a program that edits a level rather than plays it
    /// (`docs/adr/0135-the-editors-program.md`). It fails in a game, which is not an editor.
    #[serde(skip)]
    Edit {
        /// What it asks.
        edit: Edit,
    },
    /// Asks the interface of the game, as its family says
    /// (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`),
    /// answered by [`Reply::Interface`]. It fails in a game that has no interface, as one that runs
    /// without a window.
    #[serde(skip)]
    Interface {
        /// What it asks.
        request: interface::Request,
    },
    /// Asks for the actions that the program declares, as their family says
    /// (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`),
    /// answered by [`Reply::Actions`]: an editor's, its operations; a game's, what its interface
    /// declares, none in a game without one.
    #[serde(skip)]
    Actions {
        /// What it asks.
        request: actions::Request,
    },
}

/// What a tool asks an editor ([`Request::Edit`]). Entities are named by their persistent
/// identities; commands are given as text, each a document of the engine's notation that
/// `slime_world::Command::write` writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "method", content = "params")]
pub enum Edit {
    /// Makes a step of `commands`, whole or not at all, named `label`, and selects `selection`
    /// after it, if it is given.
    #[serde(rename = "editing/step")]
    Step {
        /// The step's name, which the history shows.
        label: String,
        /// The commands, as text, applied in their order.
        commands: Vec<String>,
        /// What to select after the step; none to keep what is selected.
        selection: Option<Vec<String>>,
    },
    /// Undoes the last step done. It fails when no step is done.
    #[serde(rename = "editing/undo")]
    Undo,
    /// Does again the last step undone. It fails when no step is undone.
    #[serde(rename = "editing/redo")]
    Redo,
    /// The editor's level, history and selection: [`Reply::History`].
    #[serde(rename = "editing/history")]
    History,
    /// A page of the editor's journal, as text: [`Reply::Journal`], with `next` while the journal
    /// goes on past it (`uwui_agent::page`), else `end`, a cursor at its end, from which the
    /// entries written later are read
    /// (`docs/adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md`,
    /// `docs/adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md`).
    /// A page holds whole lines, read from the journal's file within the entries that the editor
    /// wrote whole: it ends just after its last line's end, `\n`, when it holds one and the
    /// journal goes on, else at a character's boundary, as within the level's text, one line that
    /// may be larger than the page; it gives one character at least, whatever `bytes`. The pages
    /// joined are the journal's bytes, but those that are not UTF-8 ([`Reply::Journal`]'s
    /// `lossy`).
    ///
    /// Its `params` are given, `{}` for the journal's start. A cursor of a journal that the
    /// editor made anew since, as it opened a level, or whose file was cut apart from the editor,
    /// is stale; one whose place falls inside a character or past what the editor wrote faults
    /// as a bad parameter. A journal's start is refused while its file is cut, as listing it
    /// again would not help; every page is refused once a write of the journal failed, as the
    /// editor then stops. A file replaced apart from the editor by one as long or longer is read
    /// as the journal, with no fault.
    ///
    /// With `wait`, a cursor at the journal's end is answered once the editor wrote an entry past
    /// it, as a request in flight that holds its place until then, and that its tool cancels
    /// (`docs/adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md`):
    /// stale once the editor made its journal anew, as it opened a level, and refused once a
    /// write of the journal failed. A game holds at most [`MAX_WAITS`](crate::MAX_WAITS) requests
    /// that wait of one connection, of every family, so that its other requests pass: one more
    /// that would wait is answered `BUSY`. Its edits that wait for a person's gesture to end hold
    /// places too. A cursor that the journal goes on past, or none, is answered at once. A
    /// selection made alone is written with the entry after it, which answers the wait.
    #[serde(rename = "editing/journal")]
    Journal {
        /// Where the page starts: the `next` of the page before, or the `end` of the last; none for
        /// the journal's start.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cursor: Option<String>,
        /// The most bytes of JSON that the page's text takes, its quotes included; none for the
        /// editor's most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes: Option<u64>,
        /// Whether a cursor at the journal's end waits for the entries written after it, rather
        /// than being answered at once with none.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        wait: bool,
    },
    /// Selects entities, which is not a step.
    #[serde(rename = "editing/select")]
    Select {
        /// The entities selected.
        selection: Vec<String>,
    },
    /// Writes the level back to its file: [`Reply::Written`].
    #[serde(rename = "editing/write")]
    Write,
    /// Where the game that the editor plays listens, and the pass that lets the agent in there at
    /// the level that it has in the editor now: [`Reply::Played`]. It fails while no game plays, or
    /// one starts.
    #[serde(rename = "editing/played")]
    Played,
    /// Proposes a step to the person at the editor, which changes nothing of the level, its
    /// history, its journal nor the game that it plays: [`Reply::Proposed`], once the editor
    /// checked it as it checks [`Edit::Step`], on a copy of the level. The person sees it in the
    /// viewports, then keeps it, whole, as a step that the agent made, or refuses it, which
    /// [`Edit::Proposal`] tells. One waits for each session: a newer one takes its place, but
    /// while the person looks at it. It goes with its session, and as another level opens
    /// (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).
    /// It fails where the editor would refuse the step, past the bounds that its refusal says, and
    /// in an editor without a window, where nobody answers.
    #[serde(rename = "editing/propose")]
    Propose {
        /// The step's name, on one line, which the person reads and the history shows once it is
        /// kept.
        title: String,
        /// What the agent says of it to the person, shown as text alone; empty for nothing.
        words: String,
        /// The commands, as text, applied in their order, as [`Edit::Step`]'s.
        commands: Vec<String>,
    },
    /// What became of a proposal of any session attached, one of the last of each:
    /// [`Reply::Proposal`].
    #[serde(rename = "editing/proposal")]
    Proposal {
        /// Its number, which [`Reply::Proposed`] gave.
        proposal: u64,
        /// Whether to answer only once the person kept or refused it, it went, or their look found
        /// that the level refuses it now, as [`Edit::Journal`]'s `wait` holds its request.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        wait: bool,
    },
}

impl Request {
    /// The level that it asks of its session
    /// (`docs/adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md`):
    /// what the person could do in the game's window is [`Level::Act`]; a run saved or loaded at any
    /// path, what another agent may do, and what would hide the mark that names the agent,
    /// [`Level::Everything`].
    pub fn asks(&self) -> Level {
        match self {
            Self::State
            | Self::Entities { .. }
            | Self::Entity { .. }
            | Self::Capture { .. }
            | Self::Pick { .. }
            | Self::Report { .. }
            | Self::Logs { .. } => Level::Look,
            Self::Pause
            | Self::Resume
            | Self::Step { .. }
            | Self::Speed { .. }
            | Self::Stop
            | Self::SetProperty { .. }
            | Self::Press { .. }
            | Self::Release { .. }
            | Self::SetViewSettings { .. }
            | Self::Apply { .. } => Level::Act,
            Self::Minimize | Self::LimitAgent { .. } | Self::Save { .. } | Self::Load { .. } => {
                Level::Everything
            }
            Self::Edit { edit } => edit.asks(),
            Self::Interface { request } => request.asks(),
            Self::Actions { request } => request.asks(),
        }
    }
}

impl Edit {
    /// The level that it asks of its session ([`Request::asks`]). [`Edit::Played`] asks to look:
    /// the game that the editor plays lets the agent in at the level that it has in the editor. So
    /// does [`Edit::Propose`], which changes nothing until the person keeps it.
    pub fn asks(&self) -> Level {
        match self {
            Self::History
            | Self::Journal { .. }
            | Self::Played
            | Self::Propose { .. }
            | Self::Proposal { .. } => Level::Look,
            Self::Step { .. } | Self::Undo | Self::Redo | Self::Select { .. } | Self::Write => {
                Level::Act
            }
        }
    }
}

/// What a game answers to a [`Request`]. Its `serde` form writes and reads every reply but
/// [`Reply::Interface`] and [`Reply::Actions`], which cross as the replies of uwui's families that
/// they hold: serializing them alone fails, and reading never gives them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum Reply {
    /// The request is done.
    Done,
    /// The request failed: why. The connection stays open. On the wire, an error of the core's,
    /// of its code: [`Fault::REFUSED`] when the game refused it, [`Fault::STALE`] for a cursor
    /// that no longer holds, and the others as the core and the families give them.
    #[cfg_attr(test, schemars(skip))]
    Failed {
        /// What kind of failure, as [`Fault::code`].
        code: i64,
        /// Why.
        message: String,
    },
    /// The game's state.
    State {
        /// The state.
        state: GameState,
    },
    /// The entities found.
    Entities {
        /// They, in the order of the world's slots.
        entities: Vec<EntitySummary>,
        /// The cursor to the rest, while more may follow; none at the list's end.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next: Option<String>,
    },
    /// An entity and its components.
    Entity {
        /// The entity.
        entity: EntitySummary,
        /// The persistent identity of its parent; empty for none.
        parent: String,
        /// Its components, by their types' names, in the world's order.
        components: Vec<ComponentText>,
    },
    /// The image that the game shows, or the part of it that a view draws, whose pixels follow the
    /// message: `width` × `height` pixels, rows from top to bottom, four bytes each, red, green, blue
    /// and alpha, sRGB-encoded.
    Image {
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
    },
    /// What a picking found: the entity picked at the pixel, by its persistent identity and its
    /// name, both empty where none is, and its identity alone empty for an entity that has none.
    Picked {
        /// The entity, or nothing.
        entity: EntitySummary,
        /// Whether an entity is picked there: none where nothing is drawn, nor where the game
        /// picks nothing of what it draws, as the editor does what its user locked.
        found: bool,
    },
    /// A report of the game's.
    Report {
        /// The report, as a document in the engine's notation (`slime_serialize::write`).
        text: String,
    },
    /// Lines of the game's log.
    Logs {
        /// The lines, oldest first.
        lines: Vec<LogLine>,
        /// Whether lines kept after them were left for the next page; a game of before gives
        /// every line kept, and none.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        partial: bool,
    },
    /// An editor's level, history and selection.
    History {
        /// The history.
        history: EditorHistory,
    },
    /// A page of an editor's journal.
    Journal {
        /// The page's text, as the editor wrote it.
        text: String,
        /// The cursor to the rest, while the journal goes on; none at its end.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next: Option<String>,
        /// A cursor at the journal's end, when the page reaches it: the entries written later
        /// start there, and a request that waits from it is answered once they come.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end: Option<String>,
        /// Whether bytes of the page that are not UTF-8 were each replaced, by run, with U+FFFD:
        /// then the text is not the file's bytes.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lossy: bool,
    },
    /// An editor's level written back to its files, all of them or none.
    Written {
        /// What the files could not hold as the editor's world holds it, each as a sentence; none
        /// when they hold all of it.
        left_out: Vec<String>,
        /// The files that the save changed, made or withdrew, paths on the editor's machine: of a
        /// level of several files, those alone whose entities changed.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        files: Vec<String>,
        /// The files that the system refused to write, each as a sentence: the save is made, and
        /// the next one writes them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        waiting: Vec<String>,
        /// The files that another program changed, each as a sentence, which the save left as they
        /// are.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        apart: Vec<String>,
    },
    /// Where the game that an editor plays listens, and a pass drawn from its token.
    Played {
        /// Its address, as [`Address`](crate::Address) writes it:
        /// `/run/user/1000/uwui-agents/hunnawood-41899.sock` on Linux.
        address: String,
        /// The pass, as text: what an editor's simulation gives as the token whole, and its host
        /// draws the pass from.
        token: String,
    },
    /// A step proposed, which waits for the person's answer ([`Edit::Propose`]).
    Proposed {
        /// Its number, given to no other proposal of the run.
        proposal: u64,
    },
    /// What became of a proposal ([`Edit::Proposal`]).
    Proposal {
        /// `waiting` for the person's answer; `kept`, a step of the history that the agent made;
        /// `refused`; `replaced` by a newer one of its session; or `gone`, with its level.
        state: String,
        /// Why it is gone, or why the level as it is now refuses it, while it waits: the person
        /// cannot keep it so.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// What the game's interface answers to a [`Request::Interface`]: on the wire, the family's
    /// own reply, which a game gives this way; a tool reads it as an `interface::Reply`, having
    /// sent the request with [`Client::send_call`](crate::Client::send_call).
    #[serde(skip)]
    Interface {
        /// The reply.
        reply: interface::Reply,
    },
    /// What the program answers of the actions that it declares, to a [`Request::Actions`]: crosses,
    /// and is read, as [`Reply::Interface`] is.
    #[serde(skip)]
    Actions {
        /// The reply.
        reply: actions::Reply,
    },
}

/// What a level written says to who reads words, of what [`Reply::Written`] holds: its `files`, then
/// what they could not hold, those that wait and those left as they are, a list each.
pub fn written_in_words(
    left_out: &[String],
    files: &[String],
    waiting: &[String],
    apart: &[String],
) -> Vec<String> {
    let mut whole = "the level is written".to_owned();
    if left_out.is_empty() && waiting.is_empty() && apart.is_empty() {
        whole.push_str(", whole");
    }
    if !files.is_empty() {
        whole.push_str(&format!(": {}", files.join(", ")));
    }
    let mut said = vec![whole];
    for (what, those) in [
        ("its files could not hold:", left_out),
        ("files that wait to be written:", waiting),
        ("files left as they are:", apart),
    ] {
        if !those.is_empty() {
            said.push(format!("{what}\n{}", those.join("\n")));
        }
    }
    said
}

/// A file of an editor's level.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EditorFile {
    /// How a command names it, as `Reparent`'s `file` does: the part's ID, `north`, or `.` for the
    /// level's own.
    pub id: String,
    /// Its path on the editor's machine.
    pub path: String,
}

/// An editor's level, history and selection, as [`Reply::History`] gives them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EditorHistory {
    /// The level's file, a path on the editor's machine: its own, in a level of several.
    pub level: String,
    /// The files that hold the level's entities, its own first, with those that the next save
    /// makes; empty from an editor that did not say them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<EditorFile>,
    /// The labels of the steps done, the oldest first.
    pub done: Vec<String>,
    /// The labels of the steps undone, the next to be done again first.
    pub undone: Vec<String>,
    /// Who made each step of `done`, in its order; empty from an editor that kept no author.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done_by: Vec<StepAuthors>,
    /// Who made each step of `undone`, in its order; empty from an editor that kept no author.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undone_by: Vec<StepAuthors>,
    /// The agents that `done_by` and `undone_by` name, each once ([`StepAuthor::agent`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<StepAgent>,
    /// What is selected, by persistent identity.
    pub selection: Vec<String>,
    /// How many entries of a journal that a crash, or a stop without writing, left the editor
    /// played again as it started: what it recovered.
    pub recovered: u64,
    /// The editor's journal, a path on its machine.
    pub journal: String,
    /// How many steps the level's file does not hold, as the editor counts them
    /// (`slime_editor::Editor::unwritten`).
    pub unwritten: u64,
}

/// Who made a step of an editor's history, and who undid it or did it again last.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct StepAuthors {
    /// Who made it, and when.
    pub made: StepAuthor,
    /// Who undid it, or did it again after undoing it, last, and when; none for a step that was
    /// never undone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<StepAuthor>,
}

/// Who made, undid or did again a step of an editor's, and when.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct StepAuthor {
    /// `person`, the person at the editor; `agent`; or `unknown`, as for a step of a journal
    /// written before journals named authors.
    pub author: String,
    /// The agent, by its place among the history's agents ([`EditorHistory::agents`]); none but
    /// for an agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<u32>,
    /// When, in milliseconds since 1970-01-01, UTC, by the editor's machine's clock; none when it
    /// is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
}

/// An agent that made, undid or did again a step of an editor's, as `uwui_agent::Agent` holds it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct StepAgent {
    /// The agent's name, as it names itself, which nothing proves.
    pub name: String,
    /// The agent's version, as it writes it; empty when it gave none.
    pub version: String,
    /// The name of the program that carried its requests, as it names itself.
    pub client: String,
    /// That program's version, as it writes it; empty when it gave none.
    pub client_version: String,
    /// The executable of the process that connected, as the system names it; none where it names
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<String>,
    /// The number of its session in the run of the editor that it drove.
    pub session: u64,
}

/// A game's state, as a frame's steps and commands leave it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct GameState {
    /// The frames run so far.
    pub frame: u64,
    /// Whether game time is paused.
    pub paused: bool,
    /// Whether the game holds game time, apart from the pause, as while its zone loads: it stands
    /// still then, but for the steps asked for while paused.
    pub held: bool,
    /// The speed of game time.
    pub speed: f64,
    /// The fixed steps of game time run so far.
    pub steps: u64,
    /// The game time that they covered, in seconds.
    pub game_seconds: f64,
    /// The real time that the frames covered, in seconds.
    pub real_seconds: f64,
    /// The average time between the starts of the last frames, up to 120 of them, in milliseconds:
    /// in a headless run, the time that its frames simulate, a fixed step each.
    pub frame_ms: f64,
    /// The longest of those times, in milliseconds.
    pub longest_frame_ms: f64,
    /// The entities of the world.
    pub entities: u64,
    /// The views that the last frame drew into the window's image, which a capture and a change
    /// of settings name ([`Request::Capture`], [`Request::SetViewSettings`]); none for a game that
    /// names none, or without a window.
    pub views: Vec<ViewSummary>,
    /// The names of the reports that the game gives, which [`Request::Report`] reads: `assets`, its
    /// asset cache's, `views`, its views' statistics; none for a game that gives none.
    pub reports: Vec<String>,
}

/// A view that a frame drew, as a game's state lists it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ViewSummary {
    /// Its name, `map`.
    pub name: String,
    /// Its settings, as a document in the engine's notation (`slime_serialize::write`), the
    /// renderer's `ViewSettings` for a view of `slime-render`; empty for a view whose settings the
    /// game does not give.
    pub settings: String,
}

/// An entity, as a list of entities names it, or a picking, or an entity's components. In a list,
/// each of its texts is cut where it is longer than a page holds, and `cut` names it; elsewhere it
/// is whole.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EntitySummary {
    /// Its persistent identity; empty for an entity that has none. An identity cut names no
    /// entity.
    pub identity: String,
    /// Its name; empty for none.
    pub name: String,
    /// The fields whose texts were cut, by their names, `name`; none for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cut: Vec<String>,
}

/// A component of an entity, as text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ComponentText {
    /// Its type's name.
    pub name: String,
    /// Its value, as a document in the engine's notation (`slime_serialize::write`).
    pub value: String,
}

/// A line of a game's log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct LogLine {
    /// Its number, from 1 at the game's start, one more for each line.
    pub number: u64,
    /// The line, as the log writes it, without its time; cut where it is longer than
    /// [`MAX_LOG_LINE`](crate::MAX_LOG_LINE) as the game keeps it, or than its page holds.
    pub text: String,
    /// Whether the line was cut.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

/// What a game tells a connection that subscribed to it, each event a state: its current value
/// once the subscription is answered, then each change, a newer value replacing one not yet written
/// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
/// Each is named on the wire by its method, `play/time`, which its family declares
/// ([`FAMILIES`](crate::FAMILIES)).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "method", content = "params")]
pub enum Event {
    /// How game time stands.
    #[serde(rename = "play/time")]
    Time(GameTime),
}

/// How game time stands, as [`Event::Time`] tells it: three values that change seldom.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct GameTime {
    /// Whether game time is paused.
    pub paused: bool,
    /// The speed of game time, a number from 0.01 to 100.
    pub speed: f64,
    /// Whether the game holds game time, apart from the pause, as while its zone loads
    /// ([`GameState::held`]): the first time that tells it false gives the player control.
    pub held: bool,
}

impl Event {
    /// The name of [`Event::Time`], which a tool subscribes to.
    pub const TIME: &'static str = "play/time";
}

impl Request {
    /// The method and the parameters that carry the request. A request of one of uwui's families
    /// is refused, in words that say how to send it: a tool sends it at the core's level
    /// ([`Client::send_call`]), and reads its answer as its family's reply, whose JSON may read as
    /// one of the game's own, as an image.
    ///
    /// [`Client::send_call`]: crate::Client::send_call
    pub(crate) fn call(&self) -> Result<(String, Value), ChannelError> {
        Ok(match self {
            Self::Edit { edit } => uwui_agent::call(edit)?,
            Self::Interface { .. } | Self::Actions { .. } => {
                return Err(ChannelError::Session(uwui_agent::AgentError::Unwritable(
                    "a request of uwui's families is sent with `Client::send_call`, its \
                     answer read as the family's reply"
                        .into(),
                )));
            }
            request => uwui_agent::call(request)?,
        })
    }

    /// The request that `method` of `family`, `play`, and `params` make, or why none.
    pub(crate) fn read(family: &str, method: &str, params: Value) -> Result<Self, Fault> {
        match family {
            EDITING => uwui_agent::read_call(method, params).map(|edit| Self::Edit { edit }),
            interface::FAMILY => {
                uwui_agent::read_call(method, params).map(|request| Self::Interface { request })
            }
            actions::FAMILY => {
                uwui_agent::read_call(method, params).map(|request| Self::Actions { request })
            }
            _ => uwui_agent::read_call(method, params),
        }
    }
}

impl From<Fault> for Reply {
    /// The reply that says `fault`, its code kept: [`Reply::Failed`].
    fn from(fault: Fault) -> Self {
        Self::Failed {
            code: fault.code,
            message: fault.message,
        }
    }
}

impl Reply {
    /// A refusal of the game's, saying why: [`Reply::Failed`] of the code [`Fault::REFUSED`].
    pub fn refused(message: impl Into<String>) -> Self {
        Self::Failed {
            code: Fault::REFUSED,
            message: message.into(),
        }
    }

    /// The outcome that carries the reply: [`Reply::Failed`] as a fault of its code.
    pub(crate) fn outcome(&self) -> Result<Result<Value, Fault>, AgentError> {
        Ok(match self {
            Self::Failed { code, message } => Err(Fault::new(*code, message.clone())),
            Self::Interface { reply } => Ok(uwui_agent::write(reply)?),
            Self::Actions { reply } => Ok(uwui_agent::write(reply)?),
            reply => Ok(uwui_agent::write(reply)?),
        })
    }

    /// How many bytes of JSON it writes as [`Reply::outcome`] writes it, a reply of uwui's families
    /// counted as its family writes it: what the listener counts of an answer that waits.
    pub(crate) fn json_size(&self) -> usize {
        match self {
            Self::Interface { reply } => uwui_agent::json_size(reply),
            Self::Actions { reply } => uwui_agent::json_size(reply),
            reply => uwui_agent::json_size(reply),
        }
    }

    /// The reply that an outcome carries, to a request of the game's own families: every error as
    /// [`Reply::Failed`], with its code and its message.
    pub(crate) fn read(outcome: Result<Value, Fault>) -> Result<Self, ChannelError> {
        match outcome {
            Ok(value) => uwui_agent::read(value).map_err(|fault| {
                ChannelError::Malformed(format!("a reply that does not read: {}", fault.message))
            }),
            Err(fault) => Ok(Self::from(fault)),
        }
    }
}

#[cfg(test)]
mod tests {
    use uwui_agent_channel::Families;

    use super::*;
    use crate::Engine;

    #[test]
    fn every_kind_of_message_comes_back_from_its_method_and_its_parameters() {
        let text = |text: &str| text.to_owned();
        let requests = [
            Request::State,
            Request::Pause,
            Request::Resume,
            Request::Step { steps: 3 },
            Request::Speed { speed: 0.25 },
            Request::Stop,
            Request::Minimize,
            Request::LimitAgent {
                agent: text("an agent"),
                client: text("a client"),
                to: AgentLimit::LookOnly,
            },
            Request::Entities {
                filter: text("lant"),
                cursor: None,
                limit: None,
                bytes: None,
            },
            Request::Entities {
                filter: String::new(),
                cursor: Some(text("entities:1:2:3:4")),
                limit: Some(20),
                bytes: Some(32768),
            },
            Request::Entity {
                entity: text("hero"),
            },
            Request::SetProperty {
                entity: "zone/door".to_owned(),
                component: "Transform".to_owned(),
                path: "translation.x".to_owned(),
                value: "1.5".to_owned(),
            },
            Request::Press { key: text("KeyW") },
            Request::Release { key: text("KeyW") },
            Request::Capture { view: text("map") },
            Request::Report {
                name: text("assets"),
            },
            Request::Pick {
                view: text("yard"),
                x: 12,
                y: 34,
            },
            Request::SetViewSettings {
                view: text("map"),
                path: text("debug"),
                value: text("\"Normals\""),
            },
            Request::Logs {
                after: 7,
                limit: None,
                bytes: None,
            },
            Request::Logs {
                after: 0,
                limit: Some(5),
                bytes: Some(1024),
            },
            Request::Save {
                file: text("/tmp/run.toml"),
            },
            Request::Apply {
                commands: vec![text("[Delete]\nentity = \"zone/door\"\n")],
            },
            Request::Edit { edit: Edit::Played },
            Request::Load {
                file: text("/tmp/run.toml"),
            },
            Request::Edit {
                edit: Edit::Step {
                    label: text("Move the door"),
                    commands: vec![text("[Delete]\nentity = \"zone/door\"\n")],
                    selection: Some(vec![text("zone")]),
                },
            },
            Request::Edit {
                edit: Edit::Step {
                    label: text("Light the yard"),
                    commands: Vec::new(),
                    selection: None,
                },
            },
            Request::Edit {
                edit: Edit::Step {
                    label: text("Select nothing"),
                    commands: Vec::new(),
                    selection: Some(Vec::new()),
                },
            },
            Request::Edit { edit: Edit::Undo },
            Request::Edit { edit: Edit::Redo },
            Request::Edit {
                edit: Edit::History,
            },
            Request::Edit {
                edit: Edit::Journal {
                    cursor: None,
                    bytes: None,
                    wait: false,
                },
            },
            Request::Edit {
                edit: Edit::Journal {
                    cursor: Some(text("journal:1:2:3:4")),
                    bytes: Some(4096),
                    wait: false,
                },
            },
            Request::Edit {
                edit: Edit::Journal {
                    cursor: Some(text("journal:1:2:3:4")),
                    bytes: None,
                    wait: true,
                },
            },
            Request::Edit {
                edit: Edit::Select {
                    selection: vec![text("zone/door"), text("zone/well")],
                },
            },
            Request::Edit {
                edit: Edit::Select {
                    selection: Vec::new(),
                },
            },
            Request::Edit { edit: Edit::Write },
            Request::Edit {
                edit: Edit::Propose {
                    title: "Light the gate".to_owned(),
                    words: "It reads better at night.".to_owned(),
                    commands: vec!["[Delete]\nentity = \"yard/lamp\"\n".to_owned()],
                },
            },
            Request::Edit {
                edit: Edit::Proposal {
                    proposal: 3,
                    wait: false,
                },
            },
            Request::Edit {
                edit: Edit::Proposal {
                    proposal: 3,
                    wait: true,
                },
            },
            Request::Actions {
                request: actions::Request::Run {
                    name: text("file.open"),
                    arguments: [(text("path"), text("/levels/yard.scene").into())].into(),
                    target: None,
                },
            },
            Request::Interface {
                request: interface::Request::Elements {
                    role: text("Button"),
                    name: text("open"),
                    cursor: Some(text("elements:1:2:3:4")),
                    limit: None,
                    bytes: None,
                },
            },
            Request::Interface {
                request: interface::Request::Act {
                    element: text("main/tree/rows/#2/name"),
                    action: interface::Action::Drop {
                        onto: text("main/tree/rows/#0/name"),
                        at: 0.75,
                    },
                },
            },
        ];
        for request in requests {
            // A tool sends the requests of uwui's families at the core's level.
            let (method, params) = match &request {
                Request::Interface { request } => uwui_agent::call(request).expect("written"),
                Request::Actions { request } => uwui_agent::call(request).expect("written"),
                request => request.call().expect("written"),
            };
            let (family, _) = method.split_once('/').expect("a family's method");
            assert!(
                crate::FAMILIES.iter().any(|&(name, _, _)| name == family),
                "{method} names a family that the channel serves"
            );
            assert_eq!(Request::read(family, &method, params), Ok(request));
        }
        let summary = EntitySummary {
            identity: text("hero"),
            name: String::new(),
            cut: Vec::new(),
        };
        let replies = [
            Reply::Done,
            Reply::refused(text("game time runs: pause it first")),
            Reply::Failed {
                code: Fault::STALE,
                message: text("list it again"),
            },
            Reply::Failed {
                code: Fault::BAD_PARAMS,
                message: text("not a cursor"),
            },
            Reply::State {
                state: GameState {
                    frame: 9,
                    paused: true,
                    held: false,
                    speed: 1.0,
                    steps: 8,
                    game_seconds: 0.125,
                    real_seconds: 0.15,
                    frame_ms: 16.7,
                    longest_frame_ms: 20.0,
                    entities: 400,
                    views: vec![ViewSummary {
                        name: text("map"),
                        settings: text("render_scale = 0.5\n"),
                    }],
                    reports: vec![text("assets")],
                },
            },
            Reply::Entities {
                entities: vec![
                    summary.clone(),
                    EntitySummary {
                        identity: text("zone/long"),
                        name: text("cut"),
                        cut: vec![text("name")],
                    },
                ],
                next: Some(text("entities:1:2:3:4")),
            },
            Reply::Entities {
                entities: Vec::new(),
                next: None,
            },
            Reply::Entity {
                entity: summary,
                parent: text("zone"),
                components: vec![ComponentText {
                    name: text("Light"),
                    value: text("intensity = 12.5\n"),
                }],
            },
            Reply::Image {
                width: 4,
                height: 2,
            },
            Reply::Report {
                text: text("handles = [6, 0, 0]\n"),
            },
            Reply::Picked {
                entity: EntitySummary {
                    identity: text("yard/sample/crate"),
                    name: text("crate"),
                    cut: Vec::new(),
                },
                found: true,
            },
            Reply::Logs {
                lines: vec![LogLine {
                    number: 3,
                    text: text("INFO the zone is drawn"),
                    cut: false,
                }],
                partial: false,
            },
            Reply::Logs {
                lines: vec![LogLine {
                    number: 4,
                    text: text("INFO a long"),
                    cut: true,
                }],
                partial: true,
            },
            Reply::History {
                history: EditorHistory {
                    level: text("/levels/yard.scene"),
                    files: vec![EditorFile {
                        id: text("north"),
                        path: text("/levels/north.scene"),
                    }],
                    done: vec![text("Move the door")],
                    undone: vec![text("Light the yard")],
                    selection: vec![text("zone/door")],
                    recovered: 4,
                    journal: text("/data/yard.journal"),
                    unwritten: 2,
                    done_by: vec![StepAuthors {
                        made: StepAuthor {
                            author: text("agent"),
                            agent: Some(0),
                            at: Some(1_700_000_000_000),
                        },
                        moved: Some(StepAuthor {
                            author: text("person"),
                            agent: None,
                            at: Some(1_700_000_001_000),
                        }),
                    }],
                    undone_by: vec![StepAuthors {
                        made: StepAuthor {
                            author: text("unknown"),
                            agent: None,
                            at: None,
                        },
                        moved: None,
                    }],
                    agents: vec![StepAgent {
                        name: text("an agent"),
                        version: text("1.0"),
                        client: text("slime-mcp"),
                        client_version: text("0.6.0"),
                        executable: Some(text("/usr/bin/agent")),
                        session: 3,
                    }],
                },
            },
            Reply::Journal {
                text: text("# do\n"),
                next: None,
                end: Some(text("journal:1:2:3:9")),
                lossy: false,
            },
            Reply::Journal {
                text: text("# level\n\u{fffd}"),
                next: Some(text("journal:1:2:3:4")),
                end: None,
                lossy: true,
            },
            Reply::Written {
                left_out: vec![text("zone/door: a component of no known type")],
                files: vec![text("/levels/yard.scene")],
                waiting: vec![text("/levels/north.scene waits: in use")],
                apart: vec![text("/levels/south.scene changed apart from the editor")],
            },
            Reply::Played {
                address: text("/run/user/1000/uwui-agents/hunnawood-41899.sock"),
                token: text("0123"),
            },
            Reply::Proposed { proposal: 3 },
            Reply::Proposal {
                state: text("waiting"),
                why: None,
            },
            Reply::Proposal {
                state: text("gone"),
                why: Some(text("another level was opened")),
            },
        ];
        for reply in replies {
            let outcome = reply.outcome().expect("written");
            assert_eq!(
                outcome.as_ref().err().map(|fault| fault.code),
                match reply {
                    Reply::Failed { code, .. } => Some(code),
                    _ => None,
                },
                "a failure crosses as an error of the core's, of its code"
            );
            if let Ok(value) = &outcome {
                assert_eq!(Engine::reply_size(&reply), uwui_agent::json_size(value));
            }
            assert_eq!(Reply::read(outcome).expect("read"), reply);
        }
        // A reply of uwui's families crosses as its family writes it.
        let image = interface::Reply::Image {
            width: 4,
            height: 2,
        };
        let reply = Reply::Interface {
            reply: image.clone(),
        };
        assert_eq!(Engine::reply_size(&reply), uwui_agent::json_size(&image));
        let outcome = reply.outcome().expect("written");
        assert_eq!(
            outcome.map(uwui_agent::read::<interface::Reply>),
            Ok(Ok(image))
        );
        let ran = actions::Reply::ran(actions::DONE);
        let reply = Reply::Actions { reply: ran.clone() };
        assert_eq!(Engine::reply_size(&reply), uwui_agent::json_size(&ran));
        let outcome = reply.outcome().expect("written");
        assert_eq!(outcome.map(uwui_agent::read::<actions::Reply>), Ok(Ok(ran)));
    }

    #[test]
    fn a_level_written_says_what_its_files_do_not_hold() {
        let names = |names: &[&str]| {
            names
                .iter()
                .map(|&name| name.to_owned())
                .collect::<Vec<_>>()
        };
        let none: &[String] = &[];
        assert_eq!(
            written_in_words(none, none, none, none),
            ["the level is written, whole"]
        );
        assert_eq!(
            written_in_words(none, &names(&["yard.scene", "zone.scene"]), none, none),
            ["the level is written, whole: yard.scene, zone.scene"]
        );
        for (left_out, waiting, apart, said) in [
            (
                names(&["a lamp"]),
                vec![],
                vec![],
                "its files could not hold:\na lamp",
            ),
            (
                vec![],
                names(&["b", "c"]),
                vec![],
                "files that wait to be written:\nb\nc",
            ),
            (vec![], vec![], names(&["d"]), "files left as they are:\nd"),
        ] {
            assert_eq!(
                written_in_words(&left_out, none, &waiting, &apart),
                ["the level is written", said],
                "what is left is told, and the level is not said whole"
            );
        }
    }

    #[test]
    fn a_method_that_its_family_lacks_or_parameters_that_do_not_read_are_refused() {
        let refused = |family: &str, method: &str, params: Value| {
            Request::read(family, method, params).map_err(|fault| fault.code)
        };
        assert_eq!(
            refused("play", "play/rewind", Value::Null),
            Err(Fault::NO_METHOD)
        );
        assert_eq!(
            refused("editing", "editing/rewind", Value::Null),
            Err(Fault::NO_METHOD)
        );
        let steps = uwui_agent::write(&"three").expect("written");
        assert_eq!(refused("play", "play/step", steps), Err(Fault::BAD_PARAMS));
        assert_eq!(
            refused("play", "play/step", Value::Null),
            Err(Fault::BAD_PARAMS),
            "a step without its count"
        );
        assert!(
            matches!(
                Reply::read(Ok(Value::Null)),
                Err(ChannelError::Malformed(_))
            ),
            "a result that is no reply"
        );
        assert_eq!(
            Reply::read(Err(Fault::new(Fault::NOT_SERVED, "not served"))).expect("read"),
            Reply::Failed {
                code: Fault::NOT_SERVED,
                message: "not served".to_owned()
            },
            "every error of the core's reads as a failure of its code"
        );
    }

    #[test]
    fn every_event_comes_back_from_its_method_and_is_declared_by_its_family() {
        let events = [Event::Time(GameTime {
            paused: true,
            speed: 0.5,
            held: false,
        })];
        for event in events {
            let (method, params) = Engine::write_event(&event).expect("written");
            assert!(
                Engine::events().contains(&method),
                "{method} is declared by its family"
            );
            assert_eq!(Engine::read_event(&method, params), Ok(event));
        }
        assert_eq!(
            Engine::events(),
            ["play/time"],
            "each declared event has its variant"
        );
    }
}
