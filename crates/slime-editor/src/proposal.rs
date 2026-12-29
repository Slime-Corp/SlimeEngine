//! What agents propose: steps that change nothing until the person keeps them, tried on a copy of
//! the level's world that the viewports show
//! (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`).

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

use slime_assets::AssetId;
use slime_channel::Agent;
use slime_reflect::Value;
use slime_world::{Command, Entity, PersistentId, SceneLibrary, Tick, World};

use crate::history::Held;
use crate::{EditError, Editor};

/// The most characters of a proposal's title, and of the agent's words.
pub(crate) const MAX_TITLE: usize = 120;
pub(crate) const MAX_WORDS: usize = 2_000;

/// The most commands of a proposal, and the most bytes of their texts together.
pub(crate) const MAX_COMMANDS: usize = 1_024;
pub(crate) const MAX_BYTES: usize = 256 << 10;

/// The most entities that a proposal makes, deletes and changes, counted before each command is
/// applied: a few bytes of text place a prefab of thousands.
pub(crate) const MAX_ENTITIES: usize = 16_384;

/// How many of a proposal's commands the bar says one by one, the others counted.
const SAID: usize = 3;

/// The time that checking a proposal takes at most, past the copy of the world: the editor stands
/// still meanwhile. Trying it again as the level changes under the person's look takes twice as
/// long at most, so that one accepted at the limit does not come to be refused by a busy machine.
const MAX_CHECK: Duration = Duration::from_millis(50);

/// How many times as long as a check took the next one waits after it, and so for a look tried
/// again: whatever agents propose or change, each takes a tenth of the editor's time at most.
const RESTS: u32 = 9;

/// How many outcomes the editor keeps of each session, the oldest forgotten first.
const OUTCOMES: usize = 8;

/// What one command found of what it changes, before it was applied: what tells that the level
/// changed since the proposal was made.
#[derive(Clone, Debug, PartialEq)]
enum Before {
    /// A new entity: nothing was there.
    New,
    /// `count` entities, which it deletes: `what` names their root, and the hash is of all that
    /// they hold.
    Deleted {
        what: String,
        count: usize,
        hash: u64,
    },
    /// A value, a component or a parent, which `what` names, `Light.intensity of yard/lamp`: its
    /// hash, and the value written, for a number, a text or a boolean.
    Held {
        what: String,
        hash: u64,
        value: Option<String>,
    },
}

/// What trying a proposal's commands on a copy of the level's world changed of it, gathered as
/// they apply ([`Editor::try_on`]).
#[derive(Debug, Default)]
pub(crate) struct Trial {
    /// The entities made, those deleted that the level held, and those changed.
    made: HashSet<Entity>,
    deleted: HashSet<Entity>,
    changed: HashSet<Entity>,
    /// How many files the commands add to the level.
    files: usize,
    /// The roots of what was made.
    made_roots: Vec<Entity>,
    /// How many entities the commands made, deleted and changed, each time counted.
    counted: usize,
    before: Vec<Before>,
    /// What the first commands that delete some of the level do, then what the first of the others
    /// do, at most [`SAID`] of each, as the person reads it.
    said_deleted: Vec<String>,
    said: Vec<String>,
}

/// What a command is about to change, read before it is applied.
#[derive(Debug, Default)]
pub(crate) struct Expected {
    /// The entities that it deletes, its root first, and the hash of all that they hold.
    deleted: Vec<Entity>,
    hash: u64,
    /// The value that it replaces, written, when it is a number, a text or a boolean.
    value: Option<String>,
    /// The entity's parent before it, and the file of the level that held it.
    parent: Option<Entity>,
    file: Option<String>,
    /// Whether the entity holds already the component that it puts in it, whole.
    replaces: bool,
}

impl Trial {
    /// Counts `more` entities, or refuses the proposal past [`MAX_ENTITIES`].
    fn count(&mut self, more: usize) -> Result<(), EditError> {
        self.counted = self.counted.saturating_add(more);
        if self.counted > MAX_ENTITIES {
            return Err(EditError::Proposal(format!(
                "it makes, deletes and changes more than {MAX_ENTITIES} entities: propose it in \
                 parts"
            )));
        }
        Ok(())
    }

    /// What `command` is about to change of `draft`, counted.
    pub(crate) fn expects(
        &mut self,
        draft: &World,
        command: &Command,
    ) -> Result<Expected, EditError> {
        let mut expected = Expected::default();
        let found = draft.find(command.entity());
        match command {
            Command::Place { prefab, .. } => self.count(prefab.len())?,
            Command::Delete { .. } => {
                let mut next: Vec<Entity> = found.into_iter().collect();
                while let Some(entity) = next.pop() {
                    self.count(1)?;
                    expected.deleted.push(entity);
                    next.extend(draft.children(entity));
                }
                expected.hash = fingerprint(draft, &expected.deleted);
            }
            Command::Insert { component, .. } => {
                self.count(1)?;
                expected.replaces =
                    found.is_some_and(|entity| draft.component_value(entity, component).is_some());
            }
            Command::SetProperty {
                component, path, ..
            } => {
                self.count(1)?;
                expected.value = found
                    .and_then(|entity| draft.component_value(entity, component))
                    .and_then(|value| value.get(path).and_then(written));
            }
            _ => {
                self.count(1)?;
                expected.parent = found.and_then(|entity| draft.parent(entity));
                expected.file = found
                    .and_then(|entity| draft.file_of(entity))
                    .map(str::to_owned);
            }
        }
        Ok(expected)
    }

    /// Notes what `command`, just applied to `draft`, changed of it: `inverse` undoes it, and
    /// `expected` is what it found.
    pub(crate) fn applied(
        &mut self,
        draft: &World,
        command: &Command,
        inverse: &Held,
        expected: Expected,
    ) {
        let entity = draft.find(command.entity());
        let of_the_level = expected.deleted.iter();
        let of_the_level = of_the_level.filter(|entity| !self.made.contains(entity));
        let said = match of_the_level.count() {
            0 => &mut self.said,
            _ => &mut self.said_deleted,
        };
        if said.len() < SAID {
            said.push(done(command, &expected));
        }
        let before = match command {
            Command::Create { .. } | Command::Place { .. } => {
                let mut next: Vec<Entity> = entity.into_iter().collect();
                self.made_roots.extend(entity);
                while let Some(entity) = next.pop() {
                    self.made.insert(entity);
                    next.extend(draft.children(entity));
                }
                Before::New
            }
            Command::Delete { .. } => {
                let count = expected.deleted.len();
                for entity in expected.deleted {
                    if !self.made.contains(&entity) {
                        self.deleted.insert(entity);
                    }
                }
                Before::Deleted {
                    what: named(command),
                    count,
                    hash: expected.hash,
                }
            }
            // Not a change of the level's root, which the command names.
            Command::AddPart { .. } => {
                self.files += 1;
                Before::New
            }
            // Its rank changes with each sibling that the person adds: its parent and its file
            // alone count.
            Command::Reparent { .. } => {
                self.changed.extend(entity);
                Before::Held {
                    what: named(command),
                    hash: hashed(&(
                        expected
                            .parent
                            .and_then(|parent| draft.persistent_id(parent)),
                        &expected.file,
                    )),
                    value: None,
                }
            }
            _ => {
                self.changed.extend(entity);
                let hash = match inverse {
                    Held::Text(text) => hashed(text),
                    Held::Restore(_) => 0,
                };
                Before::Held {
                    what: named(command),
                    hash,
                    value: expected.value,
                }
            }
        };
        self.before.push(before);
    }

    /// Every command applied to `draft`: what the later ones made of what the first ones did.
    pub(crate) fn ends(&mut self, draft: &World) {
        self.made_roots.retain(|&root| draft.contains(root));
        self.made.retain(|&entity| draft.contains(entity));
        let made = &self.made;
        self.changed
            .retain(|entity| draft.contains(*entity) && !made.contains(entity));
    }

    /// The hash of all that the commands found of what they change, and of where what they change
    /// and make stands in `draft`, its transforms made anew: the person saw the same for the same
    /// hash.
    fn found(&self, draft: &World) -> u64 {
        let mut hasher = DefaultHasher::new();
        for before in &self.before {
            match before {
                Before::New => 0.hash(&mut hasher),
                Before::Deleted { hash, .. } | Before::Held { hash, .. } => hash.hash(&mut hasher),
            }
        }
        // By their identities, not by their numbers, which another entity made or deleted in the
        // level changes.
        let marked = marked(&self.made_roots, &self.changed).into_iter();
        let mut marked: Vec<_> = marked
            .map(|entity| (draft.persistent_id(entity), entity))
            .collect();
        marked.sort_unstable();
        for (identity, entity) in marked {
            let place = draft.interpolated_transform(entity, 1.0);
            identity.hash(&mut hasher);
            let _ = write!(HashWriter(&mut hasher), "{place:?}");
        }
        hasher.finish()
    }

    /// The entities of `world`, the level's, that the commands delete and whose parent stays.
    fn deleted_roots(&self, world: &World) -> Vec<Entity> {
        let stays = |entity: &&Entity| {
            let parent = world.parent(**entity);
            parent.is_none_or(|parent| !self.deleted.contains(&parent))
        };
        self.deleted.iter().filter(stays).copied().collect()
    }
}

/// `roots` and `others`, each once, in an order of their own.
fn marked<'e>(roots: &[Entity], others: impl IntoIterator<Item = &'e Entity>) -> Vec<Entity> {
    let mut marked: Vec<Entity> = roots.to_vec();
    marked.extend(others);
    marked.sort_unstable_by_key(|entity| entity.to_bits());
    marked.dedup();
    marked
}

/// Hashes what is written to it, a text that is never held.
struct HashWriter<'h>(&'h mut DefaultHasher);

impl std::fmt::Write for HashWriter<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0.write(text.as_bytes());
        Ok(())
    }
}

/// The hash of all that `entities` hold in `world`: their identities, their parents and the values
/// of their components.
fn fingerprint(world: &World, entities: &[Entity]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for &entity in entities {
        world.persistent_id(entity).hash(&mut hasher);
        let parent = world.parent(entity);
        parent
            .and_then(|parent| world.persistent_id(parent))
            .hash(&mut hasher);
        for name in world.component_names(entity) {
            name.hash(&mut hasher);
            if let Some(value) = world.component_value(entity, name) {
                hash_value(world, &value, &mut hasher);
            }
        }
    }
    hasher.finish()
}

/// Hashes `value`, which `world` holds: an entity it names by its identity, not by its number,
/// which changes as the entity is deleted and made again.
fn hash_value(world: &World, value: &Value, hasher: &mut DefaultHasher) {
    std::mem::discriminant(value).hash(hasher);
    match value {
        Value::Entity(bits) => Entity::from_bits(*bits)
            .and_then(|entity| world.persistent_id(entity))
            .hash(hasher),
        Value::Struct(fields) => hash_fields(world, fields, hasher),
        Value::Enum(variant, fields) => {
            variant.hash(hasher);
            hash_fields(world, fields, hasher);
        }
        Value::Option(held) => {
            held.is_some().hash(hasher);
            if let Some(held) = held {
                hash_value(world, held, hasher);
            }
        }
        Value::List(values) => {
            values.len().hash(hasher);
            for value in values {
                hash_value(world, value, hasher);
            }
        }
        plain => {
            let _ = write!(HashWriter(hasher), "{plain:?}");
        }
    }
}

/// Hashes `fields`, each by its name and its value.
fn hash_fields(world: &World, fields: &[(String, Value)], hasher: &mut DefaultHasher) {
    fields.len().hash(hasher);
    for (name, value) in fields {
        name.hash(hasher);
        hash_value(world, value, hasher);
    }
}

/// What `command` changes, as the person reads it, on one line: `Light.intensity of yard/lamp`.
fn named(command: &Command) -> String {
    let entity = entity_name(command.entity());
    match command {
        Command::SetProperty {
            component, path, ..
        } if !path.is_empty() => {
            format!("{} of {entity}", one_line(&format!("{component}.{path}")))
        }
        Command::SetProperty { component, .. }
        | Command::Insert { component, .. }
        | Command::Remove { component, .. } => format!("{} of {entity}", one_line(component)),
        Command::Reparent { .. } => format!("parent or file of {entity}"),
        Command::AddPart { part, .. } | Command::RemovePart { part, .. } => {
            format!("the file {}", shown_name(part))
        }
        _ => entity,
    }
}

/// The identity of an entity as the person reads it: cleaned, and cut in its middle when it is
/// long, since neighbours differ at their end. An agent may choose it: one that could read as a
/// sentence of the editor's, by its spaces or its signs, stands between quotes.
fn entity_name(entity: &PersistentId) -> String {
    shown_name(&entity.to_string())
}

/// `name`, an entity's or a file's of the level, as [`entity_name`] says.
fn shown_name(name: &str) -> String {
    let name = uwui::agents::consent::shown_path(name);
    let plain = |c: char| c.is_alphanumeric() || "/_-.#…".contains(c);
    if name.chars().all(plain) {
        isolated(name)
    } else {
        format!("“{}”", isolated(unquoted(&name)))
    }
}

/// `text`, which an agent may choose, without the quotes that would end those it stands between.
fn unquoted(text: &str) -> String {
    text.replace(['“', '”', '"'], "'")
}

/// `text`, which an agent may choose, set apart from the direction of what stands around it, so
/// that no text written from right to left turns the sentence that holds it.
pub(crate) fn isolated(text: String) -> String {
    if text.is_ascii() {
        text
    } else {
        format!("\u{2068}{text}\u{2069}")
    }
}

/// What `command` does, as the person reads it, on one line, `expected` what it finds:
/// `Light.intensity of yard/lamp: 400 → 500`, `deletes yard/gate and 2 under it`.
fn done(command: &Command, expected: &Expected) -> String {
    let what = named(command);
    let in_file = |file: &String| match file.as_str() {
        "." => " in the level's own file".to_owned(),
        part => format!(" in the file {}", shown_name(part)),
    };
    match command {
        Command::Create { file, .. } | Command::Place { file, .. } => {
            let file = file.as_ref().map(in_file).unwrap_or_default();
            format!("adds {what}{file}")
        }
        Command::AddPart { .. } => format!("adds {what} to the level"),
        Command::RemovePart { .. } => format!("takes {what} out of the level"),
        Command::Delete { .. } => match expected.deleted.len().saturating_sub(1) {
            0 => format!("deletes {what}"),
            under => format!("deletes {what} and {under} under it"),
        },
        Command::SetProperty { value: new, .. } => match (&expected.value, written(new)) {
            (Some(old), Some(new)) => format!("{what}: {old} → {new}"),
            _ => format!("changes {what}"),
        },
        Command::Insert { .. } if expected.replaces => format!("replaces {what}"),
        Command::Insert { .. } => format!("adds {what}"),
        Command::Remove { .. } => format!("removes {what}"),
        Command::Reparent {
            entity,
            parent,
            file,
            ..
        } => {
            let parent = parent.as_ref().map(entity_name).unwrap_or_default();
            let file = file
                .as_ref()
                .filter(|file| expected.file.as_ref() != Some(file));
            let file = file.map(in_file).unwrap_or_default();
            format!("moves {} under {parent}{file}", entity_name(entity))
        }
        Command::Restore(_) => format!("restores {what}"),
    }
}

/// The hash of `value`.
fn hashed(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// `value` written, if it is a number, a text or a boolean, on one line, cut: a text between
/// quotes, which it holds none of, so that it never passes for the editor's words.
fn written(value: &Value) -> Option<String> {
    let text = match value {
        Value::Bool(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::UInt(value) => value.to_string(),
        Value::F32(value) => value.to_string(),
        Value::F64(value) => value.to_string(),
        Value::Text(value) => {
            let text = paragraph(value);
            let mut shown: String = text.chars().take(SHOWN_VALUE).collect();
            if shown.len() < text.len() {
                shown.push('…');
            }
            format!("“{}”", isolated(shown))
        }
        _ => return None,
    };
    Some(text)
}

/// `text` on one line, cleaned and cut as an agent's name is shown.
pub(crate) fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    uwui::agents::consent::shown_name(&words.join(" "))
}

/// The most characters of a text that a proposal reads or writes that the bar shows.
const SHOWN_VALUE: usize = 48;

/// An agent's words, `text`, as the bar shows them between quotes: whole, one paragraph, cleaned as
/// a name is, without quotes of its own; empty for none.
pub(crate) fn paragraph(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let shown = uwui::agents::consent::shown_text(&words.join(" "));
    unquoted(shown.trim())
}

/// Why the level refuses a proposal now, for the person: a command, counted from 0 for tools, is a
/// change, counted from 1.
fn why_refused(error: &EditError) -> String {
    match error {
        EditError::Refused { index, error } => format!("its change {}: {error}", index + 1),
        EditError::Text { index, error } => format!("its change {}: {error}", index + 1),
        EditError::Proposal(why) => why.clone(),
        other => other.to_string(),
    }
}

/// What a proposal does to the level, counted by the editor on the copy: what the person answers.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Effects {
    pub(crate) deleted: usize,
    pub(crate) changed: usize,
    pub(crate) made: usize,
    /// How many files it adds to the level.
    pub(crate) files: usize,
    /// What its first commands do, a sentence each, those that delete some of the level before the
    /// others, and how many more it holds.
    pub(crate) first: Vec<String>,
    pub(crate) more: usize,
    /// What the level holds now that it did not as the proposal was made, of what it changes, a
    /// sentence each.
    pub(crate) moved: Vec<String>,
}

impl Effects {
    /// What it does, in the editor's own words, what it deletes first: `deletes 40001 entities,
    /// changes 3, adds 1`.
    pub(crate) fn said(&self) -> String {
        let mut said = Vec::new();
        for (verb, count) in [
            ("deletes", self.deleted),
            ("changes", self.changed),
            ("adds", self.made),
        ] {
            match (count, said.is_empty()) {
                (0, _) => {}
                (1, true) => said.push(format!("{verb} 1 entity")),
                (count, true) => said.push(format!("{verb} {count} entities")),
                (count, false) => said.push(format!("{verb} {count}")),
            }
        }
        // With its verb always: after `deletes 3 entities`, `1 file` alone would be deleted.
        match self.files {
            0 => {}
            1 => said.push("adds 1 file".to_owned()),
            count => said.push(format!("adds {count} files")),
        }
        if said.is_empty() {
            return "changes nothing".to_owned();
        }
        said.join(", ")
    }
}

/// What became of a proposal, or why it still waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Kept,
    Refused,
    /// A newer proposal of its session took its place.
    Replaced,
    /// It went with its session or its level: why.
    Gone(&'static str),
}

/// A step that an agent proposes, which waits for the person's answer.
#[derive(Debug)]
pub(crate) struct Proposal {
    /// Its number, given to no other in the run.
    pub(crate) id: u64,
    pub(crate) agent: Agent,
    pub(crate) title: String,
    /// What the agent says of it, shown as text alone.
    pub(crate) words: String,
    commands: Vec<String>,
    /// What each command found as the proposal was made, by the command's place.
    before: Vec<Before>,
    /// The scenes that checking it brought into the editor's library, which go with it unless it is
    /// kept.
    scenes: HashSet<AssetId>,
    /// What it did when it was last tried.
    pub(crate) effects: Effects,
}

/// Which side of a proposal the viewports show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The level as it is.
    Now,
    /// The level as the proposal would make it.
    Proposed,
}

/// The copy of the level's world that a proposal was tried on, and what the viewports mark.
#[derive(Debug)]
pub(crate) struct Draft {
    pub(crate) world: World,
    /// What the proposal changes and makes, in the copy; what it changes and deletes, in the level:
    /// of what is made or deleted together, the entity above the others.
    pub(crate) proposed: Vec<Entity>,
    pub(crate) now: Vec<Entity>,
    /// Every entity that it makes or changes, in the copy, and every one that it deletes, in the
    /// level.
    pub(crate) touched: Vec<Entity>,
    pub(crate) deleted: Vec<Entity>,
}

/// The person's look at a proposal.
#[derive(Debug)]
pub(crate) struct Look {
    /// The proposal's number.
    pub(crate) id: u64,
    pub(crate) side: Side,
    /// The world and its tick that `tried` was made from.
    pub(crate) level: (u64, Tick),
    /// The copy that the proposal was tried on, or why the level as it is now refuses it.
    pub(crate) tried: Result<Rc<Draft>, String>,
    /// The hash of all that it found ([`Trial::found`]).
    found: u64,
    /// Counted up each time that what the proposal does, or whether it can be done, changed: what
    /// the person answers.
    pub(crate) answer: u64,
    /// Whether the viewports showed what the proposal does, as `answer` counts it.
    pub(crate) seen: bool,
}

/// The proposals of the agents attached, one of each session at most, and what became of the last
/// ones.
#[derive(Debug)]
pub(crate) struct Proposals {
    /// The time that a check takes at most, and how many times as long the next one waits after it:
    /// [`MAX_CHECK`] and [`RESTS`], but in tests, which no busy machine may decide.
    pub(crate) most: Duration,
    pub(crate) resting: u32,
    /// The scenes that a proposal brought into the editor's library, and that it needs no more.
    unused: HashSet<AssetId>,
    /// How many were made in the run.
    made: u64,
    /// Those that wait, the oldest first.
    waiting: Vec<Proposal>,
    /// What became of those that no longer do, each with its session, the oldest first.
    ended: VecDeque<(u64, u64, Outcome)>,
    look: Option<Look>,
    /// Counted up at each answer of a look, so that no two looks share one.
    answers: u64,
    /// Until when the next proposal waits, and until when the look is not tried again, the last
    /// check of each having taken long.
    rests: Option<Instant>,
    look_rests: Option<Instant>,
}

impl Default for Proposals {
    fn default() -> Self {
        Self {
            most: MAX_CHECK,
            resting: RESTS,
            unused: HashSet::new(),
            made: 0,
            waiting: Vec::new(),
            ended: VecDeque::new(),
            look: None,
            answers: 0,
            rests: None,
            look_rests: None,
        }
    }
}

impl Proposals {
    /// Those that wait, the oldest first.
    pub(crate) fn waiting(&self) -> &[Proposal] {
        &self.waiting
    }

    /// The person's look, if one is open.
    pub(crate) fn look(&self) -> Option<&Look> {
        self.look.as_ref()
    }

    /// Until when the next proposal waits, the check of the last one having taken long.
    pub(crate) fn rests(&self) -> Option<Instant> {
        self.rests
    }

    /// Lets go, of `scenes`, the editor's library, those that the proposals that wait no more
    /// brought into it, and that no other needs.
    pub(crate) fn forget_scenes(&mut self, scenes: &mut SceneLibrary) {
        if self.unused.is_empty() {
            return;
        }
        let mut unused = std::mem::take(&mut self.unused);
        for proposal in &self.waiting {
            unused.retain(|id| !proposal.scenes.contains(id));
        }
        scenes.forget(&unused);
    }

    /// Checks the step of `commands` that `agent` proposes under `title`, saying `words`, as a step
    /// is, on a copy of `world`, and keeps it for the person's answer, in place of the one of its
    /// session that waited. Gives its number.
    ///
    /// # Errors
    ///
    /// As [`Editor::try_on`]; [`EditError::Proposal`] for a title, words or commands past their
    /// bounds, and while the person looks at the one before of its session.
    pub(crate) fn propose(
        &mut self,
        editor: &mut Editor,
        world: &World,
        agent: Agent,
        (title, words, commands): (String, String, Vec<String>),
    ) -> Result<u64, EditError> {
        let refused = |why: String| Err(EditError::Proposal(why));
        for (what, text, most) in [
            ("title is", &title, MAX_TITLE),
            ("words are", &words, MAX_WORDS),
        ] {
            if text.chars().nth(most).is_some() {
                return refused(format!("its {what} longer than {most} characters"));
            }
        }
        if commands.len() > MAX_COMMANDS {
            return refused(format!("it holds more than {MAX_COMMANDS} commands"));
        }
        if commands.iter().map(String::len).sum::<usize>() > MAX_BYTES {
            return refused(format!("its commands take more than {MAX_BYTES} bytes"));
        }
        let session = agent.session;
        let before = self
            .waiting
            .iter()
            .position(|each| each.agent.session == session);
        if let (Some(at), Some(look)) = (before, &self.look)
            && self.waiting[at].id == look.id
        {
            return refused(
                "the person looks at the one before it: wait for their answer".to_owned(),
            );
        }
        let held = editor.scenes().held();
        let start = Instant::now();
        let mut draft = world.copy();
        let copied = Instant::now();
        let most = self.most;
        let tried = editor.try_on(&mut draft, &commands, &mut || copied.elapsed() >= most);
        drop(draft);
        self.rests = Some(Instant::now() + start.elapsed() * self.resting);
        let scenes: HashSet<AssetId> = editor.scenes().held().difference(&held).copied().collect();
        let trial = match tried {
            Ok(trial) => trial,
            Err(error) => {
                self.unused.extend(scenes);
                return Err(error);
            }
        };
        self.made += 1;
        let proposal = Proposal {
            id: self.made,
            agent,
            title,
            words,
            commands,
            effects: effects(&trial, &trial.before),
            before: trial.before,
            scenes,
        };
        match before {
            // At the place of the one before it, so that an agent that proposes again and again
            // does not go behind the others.
            Some(at) => {
                let replaced = std::mem::replace(&mut self.waiting[at], proposal);
                self.end(&replaced, Outcome::Replaced);
            }
            None => self.waiting.push(proposal),
        }
        Ok(self.made)
    }

    /// Keeps `outcome` of `proposal`, which no longer waits.
    fn end(&mut self, proposal: &Proposal, outcome: Outcome) {
        let session = proposal.agent.session;
        if outcome != Outcome::Kept {
            self.unused.extend(&proposal.scenes);
        }
        self.ended.push_back((proposal.id, session, outcome));
        if self.ended.iter().filter(|each| each.1 == session).count() > OUTCOMES
            && let Some(oldest) = self.ended.iter().position(|each| each.1 == session)
        {
            self.ended.remove(oldest);
        }
    }

    /// Takes the proposal numbered `id` out of those that wait, with the look at it, and keeps
    /// `outcome` of it.
    pub(crate) fn answered(&mut self, id: u64, outcome: Outcome) -> Option<Proposal> {
        let at = self.waiting.iter().position(|each| each.id == id)?;
        let proposal = self.waiting.remove(at);
        self.look.take_if(|look| look.id == id);
        self.end(&proposal, outcome);
        Some(proposal)
    }

    /// What became of the proposal numbered `id`: `Ok(None)` while it waits, and why the level
    /// refuses it now, if the person's look found so; none for a number that no proposal kept has.
    pub(crate) fn state(&self, id: u64) -> Option<Result<Option<&str>, &Outcome>> {
        if self.waiting.iter().any(|each| each.id == id) {
            let refused = self
                .look
                .as_ref()
                .filter(|look| look.id == id)
                .and_then(|look| look.tried.as_ref().err());
            return Some(Ok(refused.map(String::as_str)));
        }
        let ended = self.ended.iter().find(|each| each.0 == id)?;
        Some(Err(&ended.2))
    }

    /// Lets go the proposals and the outcomes of the sessions that `here` no longer holds. Gives
    /// the proposal that the person was looking at, if it is one of them.
    pub(crate) fn sessions(&mut self, here: &dyn Fn(u64) -> bool) -> Option<Proposal> {
        let gone = |each: &Proposal| !here(each.agent.session);
        self.ended.retain(|&(_, session, _)| here(session));
        let left = self.waiting.iter().filter(|each| gone(each));
        self.unused.extend(left.flat_map(|each| &each.scenes));
        let looked = self.look.as_ref().map(|look| look.id);
        let looked = self
            .waiting
            .iter()
            .position(|each| gone(each) && Some(each.id) == looked)
            .map(|at| self.waiting.remove(at));
        self.waiting.retain(|each| !gone(each));
        if looked.is_some() {
            self.look = None;
        }
        looked
    }

    /// Another level took the place of the one that they change: none waits any more.
    pub(crate) fn level_opened(&mut self) {
        self.look = None;
        for proposal in std::mem::take(&mut self.waiting) {
            self.end(&proposal, Outcome::Gone("another level was opened"));
        }
        // The library went with the level.
        self.unused.clear();
    }

    /// Shows `side` of the proposal numbered `id` in the viewports, tried on `world` as it is; ends
    /// the look at another. Gives whether it waits.
    pub(crate) fn show(&mut self, editor: &mut Editor, world: &World, id: u64, side: Side) -> bool {
        if !self.waiting.iter().any(|each| each.id == id) {
            return false;
        }
        match self.look.as_mut().filter(|look| look.id == id) {
            Some(look) => {
                look.side = side;
                self.follow(editor, world);
            }
            None => {
                self.look = None;
                self.look = self.tried(editor, world, id, side);
            }
        }
        if let Some(look) = &mut self.look
            && !look.seen
            && side == Side::Proposed
            && look.tried.is_ok()
        {
            // *Keep* comes, back where it was maybe: another answer to press.
            self.answers += 1;
            look.answer = self.answers;
            look.seen = true;
        }
        true
    }

    /// When the look is to be tried again, `world` having changed since it was tried: later than
    /// now while it rests from the last time; none if the look is up to date, or none is open.
    pub(crate) fn follows_at(&self, editor: &Editor, world: &World) -> Option<Instant> {
        let look = self.look.as_ref()?;
        let behind = look.level != (world.number(), world.tick()) && !editor.in_gesture();
        behind.then(|| self.look_rests.unwrap_or_else(Instant::now))
    }

    /// Tries again the proposal that the person looks at if `world` changed since it was tried, but
    /// during a gesture, which changes it at each frame.
    pub(crate) fn follow(&mut self, editor: &mut Editor, world: &World) {
        let level = (world.number(), world.tick());
        let Some(look) = self.look.as_ref() else {
            return;
        };
        if look.level == level || editor.in_gesture() {
            return;
        }
        let (id, side) = (look.id, look.side);
        let before = self
            .waiting
            .iter()
            .find(|each| each.id == id)
            .map(|each| each.effects.clone());
        let Some(mut next) = self.tried(editor, world, id, side) else {
            self.look = None;
            return;
        };
        let after = self.waiting.iter().find(|each| each.id == id);
        let look = self.look.as_ref().expect("a look, just read");
        let same = after.map(|each| &each.effects) == before.as_ref()
            && look.found == next.found
            && look.tried.as_ref().err() == next.tried.as_ref().err();
        if same {
            next.answer = look.answer;
            next.seen = look.seen;
        } else {
            // What changed while the level showed was not seen.
            next.seen = side == Side::Proposed && next.tried.is_ok();
        }
        self.look = Some(next);
    }

    /// The look at `side` of the proposal numbered `id`, tried on a copy of `world`.
    fn tried(&mut self, editor: &mut Editor, world: &World, id: u64, side: Side) -> Option<Look> {
        let proposal = self.waiting.iter_mut().find(|each| each.id == id)?;
        let held = editor.scenes().held();
        let start = Instant::now();
        let mut draft = world.copy();
        let copied = Instant::now();
        let most = self.most.saturating_mul(2);
        let mut found = 0;
        let mut late = || copied.elapsed() >= most;
        let tried = match editor.try_on(&mut draft, &proposal.commands, &mut late) {
            Ok(trial) => {
                draft.update_transforms();
                found = trial.found(&draft);
                proposal.effects = effects(&trial, &proposal.before);
                Ok(Rc::new(Draft {
                    proposed: marked(&trial.made_roots, &trial.changed),
                    now: marked(&trial.deleted_roots(world), &trial.changed),
                    touched: marked(&[], trial.made.iter().chain(&trial.changed)),
                    deleted: trial.deleted.iter().copied().collect(),
                    world: draft,
                }))
            }
            Err(error) => Err(why_refused(&error)),
        };
        // Those that went with another proposal were read again.
        let scenes = editor.scenes().held();
        proposal.scenes.extend(scenes.difference(&held));
        self.look_rests = Some(Instant::now() + start.elapsed() * self.resting);
        self.answers += 1;
        Some(Look {
            id,
            side,
            level: (world.number(), world.tick()),
            tried,
            found,
            answer: self.answers,
            seen: false,
        })
    }

    /// The proposal that the person keeps, numbered `id`, as the answer `answer` showed it, `world`
    /// as it is now: its author, its title and its commands.
    ///
    /// # Errors
    ///
    /// [`EditError::Proposal`] when it no longer waits, the viewports did not show what it does
    /// now, or the level refuses it: nothing is kept.
    pub(crate) fn kept(
        &mut self,
        editor: &mut Editor,
        world: &World,
        id: u64,
        answer: u64,
    ) -> Result<(Agent, String, Vec<String>), EditError> {
        self.follow(editor, world);
        let refused = |why: &str| Err(EditError::Proposal(why.to_owned()));
        let Some(look) = self.look.as_ref().filter(|look| look.id == id) else {
            return refused("it is not the one that the view shows");
        };
        if let Err(why) = &look.tried {
            return refused(why);
        }
        if look.answer != answer || !look.seen {
            return refused("what it changes is no longer what you saw: look at it again");
        }
        let proposal = self
            .waiting
            .iter()
            .find(|each| each.id == id)
            .expect("a look is at one that waits");
        Ok((
            proposal.agent.clone(),
            proposal.title.clone(),
            proposal.commands.clone(),
        ))
    }
}

/// What `trial` does to the level, against what its commands found as the proposal was made,
/// `before`.
fn effects(trial: &Trial, before: &[Before]) -> Effects {
    let moved = before.iter().zip(&trial.before).filter_map(|pair| {
        let (what, was, now) = match pair {
            (
                Before::Deleted { what, count, hash },
                Before::Deleted {
                    count: count_now,
                    hash: hash_now,
                    ..
                },
            ) => {
                if hash == hash_now {
                    return None;
                }
                let entities = |count: usize| match count {
                    1 => "1 entity".to_owned(),
                    count => format!("{count} entities"),
                };
                let counts = (count != count_now).then_some((count, count_now));
                (
                    what,
                    counts.map(|(was, _)| entities(*was)),
                    counts.map(|(_, now)| entities(*now)),
                )
            }
            (
                Before::Held { what, hash, value },
                Before::Held {
                    hash: hash_now,
                    value: value_now,
                    ..
                },
            ) if hash != hash_now => (what, value.clone(), value_now.clone()),
            _ => return None,
        };
        Some(match (was, now) {
            (Some(was), Some(now)) => format!("{what}: {was} when proposed, {now} now"),
            _ => format!("{what} changed since it was proposed"),
        })
    });
    let mut first = trial.said_deleted.clone();
    first.extend(trial.said.iter().cloned());
    first.truncate(SAID);
    Effects {
        deleted: trial.deleted.len(),
        changed: trial.changed.len(),
        made: trial.made.len(),
        files: trial.files,
        more: trial.before.len() - first.len(),
        first,
        moved: moved.collect(),
    }
}

#[cfg(test)]
mod tests {
    use slime_reflect::Reflect;

    use super::*;

    /// What an entity looks at.
    #[derive(Clone, Copy, Reflect)]
    #[reflect(name = "test::Gaze")]
    struct Gaze {
        at: Option<Entity>,
    }
    impl slime_world::Component for Gaze {}

    #[test]
    fn a_file_added_is_never_told_as_deleted() {
        let said = |deleted, changed, made, files| {
            let effects = Effects {
                deleted,
                changed,
                made,
                files,
                ..Effects::default()
            };
            effects.said()
        };
        assert_eq!(said(3, 0, 0, 1), "deletes 3 entities, adds 1 file");
        assert_eq!(said(0, 1, 2, 2), "changes 1 entity, adds 2, adds 2 files");
        assert_eq!(said(0, 0, 0, 1), "adds 1 file");
        assert_eq!(said(0, 0, 0, 0), "changes nothing");
    }

    /// An entity deleted, then made again by an undo, has another number: what names it holds the
    /// same; another entity named is a change.
    #[test]
    fn a_reference_counts_by_the_identity_it_names() {
        let mut world = World::new();
        let cat = world.spawn_keyed("cat").expect("a key");
        let gate = world.spawn_keyed("gate").expect("a key");
        let bird = world.spawn_keyed("bird").expect("a key");
        let gazing = |world: &mut World, at: Entity| {
            world.insert(cat, Gaze { at: Some(at) });
            fingerprint(world, &[cat])
        };
        let before = gazing(&mut world, gate);
        world.despawn(gate);
        let again = world.spawn_keyed("gate").expect("free again");
        assert_ne!(again, gate);
        assert_eq!(gazing(&mut world, again), before);
        assert_ne!(gazing(&mut world, bird), before);
    }
}
