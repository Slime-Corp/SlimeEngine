//! The hierarchy (`docs/adr/0167-the-hierarchy.md`): the world's entities as a tree of rows, which
//! the editor flattens from the world's children and builds only where they show, folded and
//! unfolded, selected, searched and renamed.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use slime_devui::entity_name;
use slime_look as look;
use slime_reflect::{Reflect, Value};
use slime_world::{Command, Entity, Name, PersistentId, Tick, World};
use uwui::action::{Action, ActionKind, FieldValue, Intent, Origin};
use uwui::style::{Align, Dimension, FlexDirection, StyleBuilder};
use uwui::tree::{Element, ElementId, Role, Ui};

use crate::arrange::{self, Spot};
use crate::eyes::Eyes;
use crate::handles;
use crate::operation::Operation;
use crate::shared::Request;

/// The height of a row, in logical pixels.
const ROW_HEIGHT: f32 = 22.0;

/// How far a level of the tree indents its rows, in logical pixels.
const INDENT: f32 = 14.0;

/// The width of the mark that folds and unfolds a row, in logical pixels, which a row without
/// children leaves empty.
const FOLD_WIDTH: f32 = 18.0;

/// How long the hierarchy's search waits once the typing paused before it runs
/// ([`Hierarchy::set_search`]).
pub const SEARCH_PAUSE: Duration = Duration::from_millis(125);

/// The class of the hierarchy's list, the scope of its shortcuts, `scope hierarchy` of
/// `editor.keys.kdl`.
pub(crate) const SCOPE: &str = "hierarchy";

/// A row of the hierarchy: an entity, its depth, and whether it has children.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    entity: Entity,
    depth: usize,
    children: bool,
}

/// Where what is dropped on a row goes: before its entity, among its siblings, after it, or into
/// it, as its last children (`docs/adr/0168-rearranging-the-hierarchy.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Before,
    After,
    Into,
}

impl Place {
    /// The place of a drop `at` a row's height from its top, 0, to its bottom, 1: its top quarter
    /// before, its bottom quarter after, between into.
    fn at(at: f32) -> Self {
        if at < 0.25 {
            Self::Before
        } else if at > 0.75 {
            Self::After
        } else {
            Self::Into
        }
    }

    /// The parent under which what is dropped on `target`'s row goes, and its spot among the
    /// parent's children; none before or after a root.
    fn spot(self, world: &World, target: Entity) -> Option<(Entity, Spot)> {
        Some(match self {
            Self::Before => (world.parent(target)?, Spot::Before(target)),
            Self::After => (world.parent(target)?, Spot::After(target)),
            Self::Into => (target, Spot::Last),
        })
    }
}

/// How a row shows: whether a field renames its entity, whether the search found it, whether its
/// children show, and where a drag would drop on it.
#[derive(Clone, Copy, Debug)]
struct Look {
    renaming: bool,
    found: bool,
    open: bool,
    drop: Option<Place>,
    /// Whether the user hid or locked the entity itself, if it has an identity that keeps it, and
    /// whether it is hidden, by itself or by an ancestor.
    eye: Option<(bool, bool)>,
    hidden: bool,
}

/// The elements of a row built last.
#[derive(Clone, Copy, Debug)]
struct Built {
    entity: Entity,
    item: ElementId,
    fold: Option<ElementId>,
    name: ElementId,
    /// The buttons of the eye and the lock, for an entity with an identity.
    eye: Option<(ElementId, ElementId)>,
}

/// What the rows built last showed, which a change of builds them again.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    rows: u64,
    names: Tick,
    selection: Vec<Entity>,
    renaming: Option<Entity>,
    drop: Option<(Entity, Place)>,
    eyes: u64,
}

/// The editor's hierarchy (`docs/adr/0167-the-hierarchy.md`): the world's entities as a tree of
/// rows, depth first from its roots, the world's roots unfolded as it is first built, which the
/// editor's window shows, folds, selects, searches and renames, and which `slime-benches` measures
/// over a world of 100 000 entities. It makes its rows again only when the world's structure, the
/// folds or the search change, and builds only those that show, their names read as they are built,
/// so that a rename builds again the rows in sight alone.
#[derive(Debug, Default)]
pub struct Hierarchy {
    rows: Vec<Row>,
    /// The world's structure, and the count of the folds and the search, when the rows were made.
    made: Option<(Tick, u64)>,
    /// The entities whose children show, the user's.
    open: HashSet<Entity>,
    /// Whether the world's roots were opened, as the level opened.
    rooted: bool,
    /// Counted up each time the folds or what the search found change.
    changes: u64,
    /// The search's text, when it was last typed while it waits, what it found while it holds
    /// text, and the world's structure and names that it ran on.
    search: String,
    typed: Option<Instant>,
    found: Option<Vec<Entity>>,
    searched: (Tick, Tick),
    /// An entity whose row is to show at the next build, its ancestors unfolded.
    reveal: Option<Entity>,
    /// Where the last row selected stood, from which the arrows go on once its entity is gone.
    stood: Option<usize>,
    /// The row last clicked, from which Shift and a click select.
    anchor: Option<Entity>,
    /// The entity whose row holds a field of its name, while it is renamed.
    renaming: Option<Entity>,
    /// Who asked the rename, in whose name its field takes the focus.
    renaming_by: Origin,
    /// The rename's field once it was given the focus, and the one that it took the place of, which
    /// went as the rows moved or scrolled, giving what was typed in it as its commit; and
    /// that text, with who the commit came of, while no field holds the rename, which the next one
    /// built takes back
    /// (`docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md`).
    rename_field: Option<ElementId>,
    rename_gone: Option<ElementId>,
    rename_typed: Option<(String, Origin)>,
    /// The entity whose row takes the focus once it is built, as the arrows or a rename's end ask, in
    /// the name of who asked.
    focus: Option<(Entity, Origin)>,
    /// Whether the selection that the core shows next is the hierarchy's own, which it shows
    /// already.
    quiet: bool,
    /// The count of the builds of the hierarchy's elements and of its rows, and what was shown.
    revision: u64,
    rows_revision: u64,
    made_rows: u64,
    shown: Option<Shown>,
    search_field: Option<ElementId>,
    list: Option<ElementId>,
    built: Vec<Built>,
    /// The element that the drag under way started from, and its entity, which the drag keeps once
    /// its row is built away, scrolled out of sight.
    dragged: Option<(ElementId, Entity)>,
    /// What the user hid and locked, the entities hidden, by themselves or by an ancestor, and the
    /// count of the window's sets that they are (`docs/adr/0169-the-eye-and-the-lock.md`).
    eyes: Eyes,
    hidden: HashSet<Entity>,
    eyes_made: u64,
    /// The drag's entity, its target and the place in it, with the world's structure and what is
    /// selected, and where what it carries would go, which a drag asks once for each.
    drop_spot: Option<(DropAsked, Option<(Entity, Spot)>)>,
}

/// What the place of a drop depends on: the entity dragged, the target, the place in it, the
/// world's structure and what is selected.
type DropAsked = (Entity, Entity, Place, Tick, Vec<Entity>);

impl Hierarchy {
    /// A level opened in place of the other: nothing folded or searched of the other is kept; the
    /// counts of the builds go on, so that the elements of the other are built again.
    pub(crate) fn opened(&mut self) {
        *self = Self {
            revision: self.revision + 1,
            rows_revision: self.rows_revision + 1,
            made_rows: self.made_rows + 1,
            ..Self::default()
        };
    }

    /// Shows `eyes`, what the user hid and locked, and `hidden`, the entities that it hides, the
    /// window's set of number `made`, from the next build on.
    pub(crate) fn set_eyes(&mut self, eyes: Eyes, hidden: HashSet<Entity>, made: u64) {
        (self.eyes, self.hidden, self.eyes_made) = (eyes, hidden, made);
    }

    /// Builds the hierarchy under `slot`, an element made by a slot of its parent
    /// (`uwui::tree::Children::add_slot`), from `world`, the rows of `selection` selected, at
    /// `now`, which a search typed waits a pause from: its search field and its list, then the
    /// rows that show, which the list's layout knows once it is laid out, a frame later.
    ///
    /// # Panics
    ///
    /// If `slot` names nothing.
    pub fn build(
        &mut self,
        ui: &mut Ui,
        slot: ElementId,
        world: &World,
        selection: &[Entity],
        now: Instant,
    ) {
        if !self.rooted {
            self.rooted = true;
            self.open.extend(roots(world));
            self.changes += 1;
        }
        self.run_search(world, now);
        // The focus follows its row's entity where the structure moved it, as a drop or Alt and
        // an arrow do: the rows are built again by their places.
        if self
            .made
            .is_some_and(|(structure, _)| structure != world.structure())
            && let Some(focused) = ui.focus()
            && let Some(row) = self.built.iter().find(|row| row.name == focused)
        {
            self.focus = Some((row.entity, ui.focus_given_by()));
            // A selection made elsewhere meanwhile shows first.
            self.reveal.get_or_insert(row.entity);
        }
        if let Some(entity) = self.reveal {
            for ancestor in ancestors(world, entity) {
                if self.open.insert(ancestor) {
                    self.changes += 1;
                }
            }
        }
        let made = Some((world.structure(), self.changes));
        if self.made != made {
            self.rows = match &self.found {
                Some(found) => found
                    .iter()
                    .filter(|&&entity| world.contains(entity))
                    .map(|&entity| Row {
                        entity,
                        depth: 0,
                        children: false,
                    })
                    .collect(),
                None => flatten(world, &self.open),
            };
            self.made = made;
            self.made_rows += 1;
            self.revision += 1;
        }
        let (mut field, mut list) = (self.search_field, self.list);
        let rows = self.rows.len();
        let search = self.search.clone();
        ui.build(slot, self.revision, |children| {
            let field_element = Element::search_field(search.as_str())
                .placeholder("Search: a name, c:component, p:prefab")
                .named("search the hierarchy");
            field = Some(children.add("search", field_element, |_| {}));
            let element = Element::list(rows, ROW_HEIGHT)
                .style(|s| s.grow(1.0).min_height(Dimension::Pixels(0.0)))
                .role(Role::Tree)
                .class(SCOPE)
                .named("hierarchy");
            list = Some(children.add_slot("rows", element));
        });
        (self.search_field, self.list) = (field, list);
        let Some(list) = self.list else {
            return;
        };
        let dragging = ui.dragging();
        if dragging.is_none() {
            // The row of its element shows another entity next, perhaps.
            self.dragged = None;
        }
        let drop = dragging.and_then(|dragging| {
            let source = self.source_of(dragging.source)?;
            let target = self.entity_of(dragging.target?)?;
            let place = Place::at(dragging.at);
            let asked = (source, target, place, world.structure(), selection.to_vec());
            let spot = match &self.drop_spot {
                Some((before, spot)) if *before == asked => *spot,
                _ => {
                    let spot = drop_spot(world, &dragged(world, source, selection), target, place);
                    self.drop_spot = Some((asked, spot));
                    spot
                }
            };
            spot.map(|_| (target, place))
        });
        let shown = Shown {
            rows: self.made_rows,
            names: world.names(),
            selection: selection.to_vec(),
            renaming: self.renaming,
            drop,
            eyes: self.eyes_made,
        };
        if self.shown.as_ref() != Some(&shown) {
            self.rows_revision += 1;
            self.shown = Some(shown);
        }
        if let Some(&entity) = selection.last() {
            self.stood = self.index_of(entity).or(self.stood);
        }
        let mut built = None;
        ui.build(list, self.rows_revision, |children| {
            let mut rows = Vec::new();
            for index in children.rows() {
                let Some(&row) = self.rows.get(index) else {
                    continue;
                };
                let look = Look {
                    renaming: self.renaming == Some(row.entity),
                    found: self.found.is_some(),
                    open: self.open.contains(&row.entity),
                    drop: drop
                        .filter(|&(target, _)| target == row.entity)
                        .map(|(_, place)| place),
                    eye: world
                        .persistent_id(row.entity)
                        .map(|id| (self.eyes.is_hidden(&id), self.eyes.is_locked(&id))),
                    hidden: self.hidden.contains(&row.entity),
                };
                rows.push(build_row(children, index, row, world, look));
            }
            built = Some(rows);
        });
        if let Some(built) = built {
            self.built = built;
            for row in &self.built {
                let selected = selection.contains(&row.entity);
                let expanded = self.open.contains(&row.entity);
                for (element, expanded) in [(row.item, expanded), (row.name, false)] {
                    let mut state = ui.state(element).unwrap_or_default();
                    (state.selected, state.expanded) = (selected, expanded);
                    ui.set_state(element, state);
                }
            }
        }
        // The rename's field takes the focus once, and again when it is built in the place of one
        // that went as the rows moved or scrolled, taking back what the person typed there; the
        // rename ends once the focus left it, as a click elsewhere does, the field committing what
        // was typed, or once its entity is gone.
        if self.renaming.is_some_and(|entity| !world.contains(entity)) {
            self.end_rename();
        }
        if let Some(entity) = self.renaming
            && let Some(row) = self.built.iter().find(|row| row.entity == entity)
        {
            if self.rename_field != Some(row.name) {
                ui.as_origin(self.renaming_by, |ui| ui.set_focus(Some(row.name)));
                self.rename_gone = self.rename_field.replace(row.name);
                if let Some((text, _)) = self.rename_typed.take() {
                    ui.restore_typed(row.name, &text);
                }
            } else if ui.focus() != Some(row.name) {
                self.end_rename();
            }
        }
        if let Some((entity, by)) = self.focus
            && let Some(row) = self.built.iter().find(|row| row.entity == entity)
        {
            ui.as_origin(by, |ui| ui.set_focus(Some(row.name)));
            self.focus = None;
        }
        if let Some(entity) = self.reveal.take()
            && let Some(index) = self.rows.iter().position(|row| row.entity == entity)
        {
            ui.show_row(list, index);
        }
    }

    /// Ends the rename, what it kept with it.
    fn end_rename(&mut self) {
        self.renaming = None;
        self.rename_field = None;
        self.rename_gone = None;
        self.rename_typed = None;
    }

    /// Searches `text`, typed at `at`, as the search field does: the search runs at the first build
    /// once the typing paused, [`SEARCH_PAUSE`] after `at`; an empty text shows the tree again.
    pub fn set_search(&mut self, text: &str, at: Instant) {
        text.clone_into(&mut self.search);
        self.typed = Some(at);
    }

    /// Shows the row of `entity` at the next build, its ancestors unfolded, as a selection made
    /// elsewhere asks.
    pub(crate) fn reveal(&mut self, entity: Entity) {
        if !std::mem::take(&mut self.quiet) {
            self.reveal = Some(entity);
        }
    }

    /// Takes from `actions`, taken from `ui`, those of the hierarchy's elements: the search typed,
    /// a row pressed, which selects as the modifiers held say, with `selection` selected now, a fold
    /// pressed, the rename's field committed or given up, or gone with what the person typed, which
    /// the field in its place takes back, or the rename ended with it as the focus goes elsewhere
    /// while its row is out of sight, a row dropped on another, and an eye or a lock pressed.
    /// Gives the core's requests that they make, each with who made it.
    pub(crate) fn act(
        &mut self,
        ui: &mut Ui,
        actions: &mut Vec<Action>,
        world: &World,
        selection: &[Entity],
        now: Instant,
    ) -> Vec<(Origin, Request)> {
        let modifiers = ui.held_modifiers();
        let mut requests = Vec::new();
        actions.retain(|action| {
            let Some(element) = action.element else {
                return true;
            };
            if let ActionKind::Committed(FieldValue::Text(text)) = &action.kind
                && self.renaming.is_some()
                && [self.rename_field, self.rename_gone].contains(&Some(element))
                && !self.built.iter().any(|row| row.name == element)
            {
                match self.rename_field {
                    Some(field) if field != element => {
                        ui.restore_typed(field, text);
                    }
                    _ => self.rename_typed = Some((text.clone(), action.origin)),
                }
                self.rename_gone = None;
                return false;
            }
            // What else reaches its elements, a shortcut's command among them, goes on to the
            // window.
            if Some(element) == self.search_field {
                let ActionKind::Changed(FieldValue::Text(text)) = &action.kind else {
                    return true;
                };
                self.set_search(text, now);
                return false;
            }
            if let ActionKind::Dropped { source, at } = action.kind {
                let (Some(source), Some(target)) =
                    (self.source_of(source), self.entity_of(element))
                else {
                    return true;
                };
                self.dragged = None;
                let request = self.dropped(world, selection, source, target, Place::at(at));
                requests.extend(request.map(|request| (action.origin, request)));
                return false;
            }
            // The eye and the lock turn, the core keeping what the user hid and locked.
            if let Some((row, eye)) = self.built.iter().find_map(|row| {
                let (eye, lock) = row.eye?;
                (element == eye || element == lock).then_some((row.entity, element == eye))
            }) {
                if action.kind != ActionKind::Press {
                    return true;
                }
                if let Some(entity) = world.persistent_id(row) {
                    let request = if eye {
                        let hidden = !self.eyes.is_hidden(&entity);
                        Request::Hide { entity, hidden }
                    } else {
                        let locked = !self.eyes.is_locked(&entity);
                        Request::Lock { entity, locked }
                    };
                    requests.push((action.origin, request));
                }
                return false;
            }
            if let Some(row) = self.built.iter().find(|row| row.fold == Some(element)) {
                if action.kind != ActionKind::Press {
                    return true;
                }
                let entity = row.entity;
                if !self.open.remove(&entity) {
                    self.open.insert(entity);
                }
                self.changes += 1;
                return false;
            }
            let Some(row) = self.built.iter().find(|row| row.name == element).copied() else {
                return true;
            };
            if self.renaming == Some(row.entity) {
                match &action.kind {
                    ActionKind::Committed(FieldValue::Text(text)) => {
                        let request = rename(world, row.entity, text);
                        requests.extend(request.map(|request| (action.origin, request)));
                    }
                    ActionKind::Intent(Intent::Cancel | Intent::Accept) => {}
                    _ => return true,
                }
                self.end_rename();
                self.focus = Some((row.entity, action.origin));
                return false;
            }
            if action.kind != ActionKind::Press {
                return true;
            }
            // The keys held are the person's: an agent's press selects the row alone.
            let held = match action.origin.is_agent() {
                true => slime_platform::Modifiers::default(),
                false => modifiers,
            };
            let chosen = self.select(row.entity, selection, held);
            // Its own selection needs no showing.
            self.quiet = true;
            let request = Request::Select(identities(world, &chosen));
            requests.push((action.origin, request));
            false
        });
        // The rename's row out of sight, its field gone, and the focus given to another element,
        // as a click elsewhere gives it: the rename ends, with what was typed, as a field in sight
        // commits it then.
        if let Some(entity) = self.renaming
            && !self.built.iter().any(|row| row.entity == entity)
            && ui
                .focus()
                .is_some_and(|focus| Some(focus) != self.rename_field)
        {
            if let Some((text, origin)) = self.rename_typed.take() {
                let request = rename(world, entity, &text);
                requests.extend(request.map(|request| (origin, request)));
            }
            self.end_rename();
        }
        requests
    }

    /// The step that moves what a drag of `source`'s row carries, `selection` selected, to `place`
    /// in `target`'s row, unfolded when it goes into it, and selects `source` if it was not
    /// (`docs/adr/0168-rearranging-the-hierarchy.md`); none where nothing may or does move.
    fn dropped(
        &mut self,
        world: &World,
        selection: &[Entity],
        source: Entity,
        target: Entity,
        place: Place,
    ) -> Option<Request> {
        let dragged = arrange::tree_order(world, &dragged(world, source, selection));
        let (parent, first) = drop_spot(world, &dragged, target, place)?;
        // In their order: each after the one before it, when they go after the target.
        let mut spot = first;
        let mut moves = Vec::new();
        for &entity in &dragged {
            moves.push((entity, parent, spot));
            if let Spot::After(_) = spot {
                spot = Spot::After(entity);
            }
        }
        let commands = arrange::moved(world, &moves);
        if commands.is_empty() {
            return None;
        }
        if place == Place::Into && self.open.insert(target) {
            self.changes += 1;
        }
        Some(Request::Apply {
            label: "Move in the hierarchy".to_owned(),
            commands,
            selection: (!selection.contains(&source)).then(|| identities(world, &[source])),
        })
    }

    /// What a press of `entity`'s row selects, `selection` selected now: the entity alone; with
    /// Ctrl, the selection with it added or taken out; with Shift, the rows from the one last
    /// pressed to this one.
    fn select(
        &mut self,
        entity: Entity,
        selection: &[Entity],
        modifiers: slime_platform::Modifiers,
    ) -> Vec<Entity> {
        if modifiers.shift
            && let Some(anchor) = self.anchor
            && let (Some(from), Some(to)) = (self.index_of(anchor), self.index_of(entity))
        {
            let (low, high) = (from.min(to), from.max(to));
            return self.rows[low..=high].iter().map(|row| row.entity).collect();
        }
        self.anchor = Some(entity);
        if modifiers.control {
            let mut chosen: Vec<Entity> = selection.to_vec();
            match chosen.iter().position(|&each| each == entity) {
                Some(at) => {
                    chosen.remove(at);
                }
                None => chosen.push(entity),
            }
            return chosen;
        }
        vec![entity]
    }

    /// Runs `operation`, one of the hierarchy's, on what is selected, `selection`: the row above or
    /// below selected, a row folded or its parent selected, unfolded or its first child selected,
    /// the rename of the entity selected started. An agent does nothing of it while the person
    /// renames an entity, whose field it would take away. Gives the core's requests that it makes;
    /// none for an operation that is not the hierarchy's.
    pub(crate) fn run(
        &mut self,
        operation: Operation,
        world: &World,
        selection: &[Entity],
        by: Origin,
    ) -> Option<Vec<Request>> {
        let the_persons = !self.renaming_by.is_agent() || self.rename_typed.is_some();
        if by.is_agent() && self.renaming.is_some() && the_persons {
            return Some(Vec::new());
        }
        let current = selection.last().copied();
        let at = current.and_then(|entity| self.index_of(entity));
        let chosen = match operation {
            // Nothing selected, as after a deletion: from where the last one stood, on the row that
            // took its place, else from an end.
            Operation::HierarchyPrevious => at
                .or(self.stood.map(|stood| stood.min(self.rows.len())))
                .map_or(self.rows.len().checked_sub(1), |at| at.checked_sub(1))
                .map(|index| self.rows[index].entity),
            Operation::HierarchyNext => {
                let last = self.rows.len().saturating_sub(1);
                let next = at.map_or(self.stood.unwrap_or(0).min(last), |at| at + 1);
                self.rows.get(next).map(|row| row.entity)
            }
            Operation::HierarchyFold => {
                let entity = current?;
                if self.open.remove(&entity) && self.has_children(entity) {
                    self.changes += 1;
                    None
                } else {
                    world.parent(entity)
                }
            }
            Operation::HierarchyUnfold => {
                let entity = current?;
                if !self.has_children(entity) {
                    None
                } else if self.open.insert(entity) {
                    self.changes += 1;
                    None
                } else {
                    world.children(entity).next()
                }
            }
            Operation::EditRename => {
                // Again on the entity renamed, its rename goes on, with what was typed.
                if self.renaming != current {
                    self.end_rename();
                    self.renaming = current;
                    self.renaming_by = by;
                }
                if let Some(entity) = current {
                    self.reveal = Some(entity);
                }
                return Some(Vec::new());
            }
            _ => return None,
        };
        Some(match chosen {
            Some(entity) => {
                self.anchor = Some(entity);
                self.reveal = Some(entity);
                self.focus = Some((entity, by));
                vec![Request::Select(identities(world, &[entity]))]
            }
            None => {
                self.focus = current.map(|entity| (entity, by));
                Vec::new()
            }
        })
    }

    /// When the search runs, once the typing paused, which the next frame is asked for; none while
    /// it waits for nothing.
    pub(crate) fn waits(&self) -> Option<Instant> {
        self.typed.map(|typed| typed + SEARCH_PAUSE)
    }

    /// The entity of the drag's row of `element`, the one that the drag under way started from,
    /// kept once its row is built away, or the one of a row built.
    fn source_of(&mut self, element: ElementId) -> Option<Entity> {
        if let Some((started, entity)) = self.dragged
            && started == element
        {
            return Some(entity);
        }
        let entity = self.entity_of(element)?;
        self.dragged = Some((element, entity));
        Some(entity)
    }

    /// The entity of the row of `element`, its item or its name, if it was built.
    fn entity_of(&self, element: ElementId) -> Option<Entity> {
        self.built
            .iter()
            .find(|row| row.item == element || row.name == element)
            .map(|row| row.entity)
    }

    /// The place of `entity`'s row, if it shows.
    fn index_of(&self, entity: Entity) -> Option<usize> {
        self.rows.iter().position(|row| row.entity == entity)
    }

    /// Whether `entity`'s row has children, as the rows were last made.
    fn has_children(&self, entity: Entity) -> bool {
        self.rows
            .iter()
            .find(|row| row.entity == entity)
            .is_some_and(|row| row.children)
    }

    /// Runs the search once the typing paused, at `now`, and again when the world's structure or
    /// names moved since it ran.
    fn run_search(&mut self, world: &World, now: Instant) {
        let paused = self
            .typed
            .is_some_and(|typed| now.duration_since(typed) >= SEARCH_PAUSE);
        let moved = self.found.is_some() && self.searched != (world.structure(), world.names());
        if !paused && !moved {
            return;
        }
        self.typed = None;
        self.found = (!self.search.trim().is_empty()).then(|| search(world, &self.search));
        self.searched = (world.structure(), world.names());
        self.changes += 1;
    }
}

/// Adds `row`, the row of number `index`, to `children`, as `shows` says: its indent, the mark that
/// folds or unfolds it if it has children, and its name, or the field that renames it; a row that
/// the search found says the path of its parent too; a line above or below it, or its box, shows
/// where a drag would drop on it.
fn build_row(
    children: &mut uwui::tree::Children<'_>,
    index: usize,
    row: Row,
    world: &World,
    shows: Look,
) -> Built {
    // The box of a mark: the fold's, the placement's, the eye's and the lock's.
    fn mark_box(s: StyleBuilder) -> StyleBuilder {
        s.width(Dimension::Pixels(FOLD_WIDTH)).shrink(0.0)
    }
    let name = entity_name(world, row.entity);
    let mut item = Element::container()
        .style(|s| s.direction(FlexDirection::Column))
        .role(Role::TreeItem)
        .named(name.clone())
        .level(row.depth + 1)
        .drop_target();
    if row.children {
        item = item.expandable();
    }
    if shows.drop == Some(Place::Into) {
        item = item.class("drop-into");
    }
    // A line where the drop would put what is dragged, from the row's name.
    let line = |children: &mut uwui::tree::Children<'_>, key: &'static str| {
        let line = Element::container()
            .style(|s| {
                s.height(Dimension::Pixels(2.0))
                    .shrink(0.0)
                    .margin_start(row.depth as f32 * INDENT + FOLD_WIDTH)
            })
            .class("drop-line");
        children.add(key, line, |_| {});
    };
    let (mut fold, mut name_element, mut eye_elements) = (None, None, None);
    let element = children.add(index, item, |children| {
        if shows.drop == Some(Place::Before) {
            line(children, "before");
        }
        let content =
            Element::container().style(|s| s.grow(1.0).min_height(Dimension::Pixels(0.0)));
        children.add("content", content, |children| {
            let indent = Element::container().style(|s| {
                s.width(Dimension::Pixels(row.depth as f32 * INDENT))
                    .shrink(0.0)
            });
            children.add("indent", indent, |_| {});
            if row.children {
                let chevron = if shows.open {
                    "chevron-down"
                } else {
                    "chevron-right"
                };
                let icon = look::icon(chevron).map(String::from).unwrap_or_default();
                let name = if shows.open { "fold" } else { "unfold" };
                let button = Element::button(icon)
                    .style(mark_box)
                    .class("row")
                    .class("mark")
                    .named(name);
                fold = Some(children.add("fold", button, |_| {}));
            } else {
                children.add("leaf", Element::container().style(mark_box), |_| {});
            }
            let shown = match world.parent(row.entity) {
                Some(parent) if shows.found => format!("{name}  —  {}", path_of(world, parent)),
                _ => name.clone(),
            };
            let element = if shows.renaming {
                // Its name, or nothing for an entity without one, not its handle.
                let text = world
                    .get::<Name>(row.entity)
                    .map_or_else(String::new, |name| name.0.clone());
                Element::text_field(text)
                    .style(|s| s.grow(1.0))
                    .named("rename")
            } else {
                let button = Element::button(shown)
                    .style(|s| s.grow(1.0))
                    .class("row")
                    .named(name.as_str())
                    .draggable();
                // What is hidden reads dimmed.
                if shows.hidden {
                    button.class("hidden")
                } else {
                    button
                }
            };
            name_element = Some(children.add("name", element, |_| {}));
            // A placement's root, marked as what a prefab placed, in a box as wide as the eye's,
            // its glyph level with it.
            if world.placement(row.entity).is_some() {
                let icon = look::icon("package").map(String::from).unwrap_or_default();
                let mark = Element::label(icon)
                    .style(|s| mark_box(s).align_self(Some(Align::Center)))
                    .class("icon")
                    .named("placement");
                children.add("placement", mark, |_| {});
            }
            // The eye and the lock, each named after what a press does.
            if let Some((hidden, locked)) = shows.eye {
                let mut button = |key: &'static str, (icon, name): (&str, &str)| {
                    let icon = look::icon(icon).map(String::from).unwrap_or_default();
                    let element = Element::button(icon)
                        .style(mark_box)
                        .class("mark")
                        .named(name);
                    children.add(key, element, |_| {})
                };
                let eye = button(
                    "eye",
                    if hidden {
                        ("eye-off", "show")
                    } else {
                        ("eye", "hide")
                    },
                );
                let lock = button(
                    "lock",
                    if locked {
                        ("lock", "unlock")
                    } else {
                        ("lock-open", "lock")
                    },
                );
                eye_elements = Some((eye, lock));
            }
        });
        if shows.drop == Some(Place::After) {
            line(children, "after");
        }
    });
    Built {
        entity: row.entity,
        item: element,
        fold,
        name: name_element.unwrap_or(element),
        eye: eye_elements,
    }
}

/// What a drag of `source`'s row carries, `selection` selected: the outermost of what is selected
/// below the level's root, as the operations move it, when the row is selected; its entity alone
/// otherwise.
fn dragged(world: &World, source: Entity, selection: &[Entity]) -> Vec<Entity> {
    if selection.contains(&source) {
        handles::outermost_below_root(world, selection)
    } else {
        vec![source]
    }
}

/// Where `dragged`, what a drag carries, goes once dropped at `place` in `target`'s row: the parent
/// and the first one's spot among its children, or none where one of them may not go
/// ([`arrange::refusal`]). Dropped before or after one of its own, it goes where that one stands,
/// before the first of its siblings after it that the drag does not carry.
fn drop_spot(
    world: &World,
    dragged: &[Entity],
    target: Entity,
    place: Place,
) -> Option<(Entity, Spot)> {
    let (parent, mut spot) = place.spot(world, target)?;
    if place != Place::Into && dragged.contains(&target) {
        let carried: HashSet<Entity> = dragged.iter().copied().collect();
        spot = world
            .children(parent)
            .skip_while(|&child| child != target)
            .find(|child| !carried.contains(child))
            .map_or(Spot::Last, Spot::Before);
    }
    let allowed = !dragged.is_empty()
        && dragged
            .iter()
            .all(|&entity| arrange::refusal(world, entity, parent, spot).is_none());
    allowed.then_some((parent, spot))
}

/// The world's roots: its entities without a parent, in the world's order.
fn roots(world: &World) -> Vec<Entity> {
    world
        .entities()
        .filter(|&entity| world.parent(entity).is_none())
        .collect()
}

/// The ancestors of `entity`, its parent first.
fn ancestors(world: &World, entity: Entity) -> Vec<Entity> {
    let mut ancestors = Vec::new();
    let mut at = world.parent(entity);
    while let Some(parent) = at {
        ancestors.push(parent);
        at = world.parent(parent);
    }
    ancestors
}

/// The rows of `world`'s tree, depth first from its roots, each parent's children in their order,
/// the children of those that `open` holds alone shown.
fn flatten(world: &World, open: &HashSet<Entity>) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut stack: Vec<(Entity, usize)> = roots(world).into_iter().rev().map(|e| (e, 0)).collect();
    while let Some((entity, depth)) = stack.pop() {
        let children = world.children(entity).len() > 0;
        rows.push(Row {
            entity,
            depth,
            children,
        });
        if children && open.contains(&entity) {
            stack.extend(world.children(entity).rev().map(|child| (child, depth + 1)));
        }
    }
    rows
}

/// The entities of `world` that `text` finds: each of its terms, separated by spaces, holds, any
/// case: a name's text; `c:` and a text, a component whose type's name holds it; `p:` and a text,
/// the prefab that a placement's root places, whose name holds it.
pub(crate) fn search(world: &World, text: &str) -> Vec<Entity> {
    let terms: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    world
        .entities()
        .filter(|&entity| {
            terms.iter().all(|term| {
                if let Some(component) = term.strip_prefix("c:") {
                    world
                        .component_names(entity)
                        .iter()
                        .any(|name| holds(name, component))
                } else if let Some(prefab) = term.strip_prefix("p:") {
                    world
                        .placement(entity)
                        .is_some_and(|placement| holds(placement.prefab().name(), prefab))
                } else {
                    match world.get::<Name>(entity) {
                        Some(name) if !name.0.is_empty() => holds(&name.0, term),
                        _ => holds(&entity_name(world, entity), term),
                    }
                }
            })
        })
        .collect()
}

/// Whether `text` holds `lower`, a text in lower case, whatever the case of `text`: without a copy
/// of `text` where both are ASCII, which a search over 100 000 names spares as many copies
/// (`editor.hierarchy.100k`).
fn holds(text: &str, lower: &str) -> bool {
    if text.is_ascii() && lower.is_ascii() {
        lower.is_empty()
            || text
                .as_bytes()
                .windows(lower.len())
                .any(|window| window.eq_ignore_ascii_case(lower.as_bytes()))
    } else {
        text.to_lowercase().contains(lower)
    }
}

/// The path of `entity`, its ancestors' names and its own, from the root.
fn path_of(world: &World, entity: Entity) -> String {
    let mut names: Vec<String> = ancestors(world, entity)
        .into_iter()
        .rev()
        .map(|ancestor| entity_name(world, ancestor))
        .collect();
    names.push(entity_name(world, entity));
    names.join(" / ")
}

/// The persistent identities of `entities`, those that have one.
fn identities(world: &World, entities: &[Entity]) -> Vec<PersistentId> {
    entities
        .iter()
        .filter_map(|&entity| world.persistent_id(entity))
        .collect()
}

/// The step that renames `entity` to `text`, if it has an identity and the text is a new name:
/// its `Name` set, or given where it has none.
fn rename(world: &World, entity: Entity, text: &str) -> Option<Request> {
    let id = world.persistent_id(entity)?;
    let text = text.trim();
    if text.is_empty() || world.get::<Name>(entity).is_some_and(|name| name.0 == text) {
        return None;
    }
    let command = if world.get::<Name>(entity).is_some() {
        Command::SetProperty {
            entity: id,
            component: "Name".to_owned(),
            path: "0".parse().expect("the path of a name's text"),
            value: Value::Text(text.to_owned()),
        }
    } else {
        Command::Insert {
            entity: id,
            component: "Name".to_owned(),
            value: Name(text.to_owned()).to_value(),
        }
    };
    Some(Request::Apply {
        label: format!("Rename to {text}"),
        commands: vec![command],
        selection: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world of a root with two children, the first with a child of its own.
    fn tree() -> (World, [Entity; 4]) {
        let mut world = World::new();
        let names = ["yard", "well", "lamp", "post"];
        let entities = names.map(|name| {
            let entity = world.spawn();
            world.insert(entity, Name(name.to_owned()));
            entity
        });
        let [yard, well, lamp, post] = entities;
        world.set_parent(well, Some(yard)).expect("alive");
        world.set_parent(lamp, Some(yard)).expect("alive");
        world.set_parent(post, Some(well)).expect("alive");
        (world, entities)
    }

    #[test]
    fn the_rows_are_the_tree_depth_first_the_folded_children_left_out() {
        let (world, [yard, well, lamp, post]) = tree();
        let entities = |rows: &[Row]| {
            rows.iter()
                .map(|row| (row.entity, row.depth))
                .collect::<Vec<_>>()
        };
        let open = HashSet::from([yard]);
        assert_eq!(
            entities(&flatten(&world, &open)),
            [(yard, 0), (well, 1), (lamp, 1)]
        );
        let open = HashSet::from([yard, well]);
        assert_eq!(
            entities(&flatten(&world, &open)),
            [(yard, 0), (well, 1), (post, 2), (lamp, 1)]
        );
        assert!(flatten(&world, &open)[1].children);
        assert!(!flatten(&world, &open)[3].children);
    }

    /// The step of a drop: what is selected carried in its order, after a row each after the one
    /// before it, beside one of its own where that one stands; an entity not selected carried
    /// alone, and selected; into one of its own, nothing.
    #[test]
    fn a_drop_carries_what_is_selected_in_its_order() {
        let mut world = World::new();
        let yard = world.spawn();
        let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| {
            let entity = world.spawn();
            world.insert(entity, Name(name.to_owned()));
            world.set_parent(entity, Some(yard)).expect("alive");
            entity
        });
        let mut hierarchy = Hierarchy::default();
        let mut dropping = |world: &mut World, selection: &[Entity], source, target, place| {
            let Some(Request::Apply {
                commands,
                selection: selected,
                ..
            }) = hierarchy.dropped(world, selection, source, target, place)
            else {
                return None;
            };
            for command in &commands {
                world.apply(command).expect("applied");
            }
            Some(selected)
        };
        let names = |world: &World| {
            world
                .children(yard)
                .map(|child| world.get::<Name>(child).expect("named").0.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            dropping(&mut world, &[c, a], a, d, Place::After),
            Some(None)
        );
        assert_eq!(names(&world), ["b", "d", "a", "c"]);
        // Onto a's top quarter, a carried too: where a stands, before c.
        assert_eq!(
            dropping(&mut world, &[b, a], b, a, Place::Before),
            Some(None)
        );
        assert_eq!(names(&world), ["d", "b", "a", "c"]);
        let selected = dropping(&mut world, &[a, c], d, b, Place::Into).expect("a step");
        let d_id = world.persistent_id(d).expect("an identity");
        assert_eq!(selected, Some(vec![d_id]), "the entity dragged selected");
        assert_eq!(world.children(b).collect::<Vec<_>>(), [d]);
        assert_eq!(dropping(&mut world, &[a, c], a, c, Place::Into), None);
        assert_eq!(
            dropping(&mut world, &[b], b, d, Place::Into),
            None,
            "into its child"
        );
        assert!(hierarchy.open.contains(&b), "unfolded as d went into it");
    }

    #[test]
    fn a_text_holds_another_whatever_its_case() {
        assert!(holds("Lamp Post", "post"));
        assert!(holds("anything", ""));
        assert!(!holds("lamp", "post"));
        assert!(holds("Énorme Lampe", "énorme"), "beyond ASCII");
    }

    #[test]
    fn the_search_finds_names_components_and_every_term() {
        let (world, [yard, well, lamp, post]) = tree();
        assert_eq!(search(&world, "WELL"), [well]);
        assert_eq!(search(&world, "c:name"), [yard, well, lamp, post]);
        assert_eq!(search(&world, "c:name l"), [well, lamp]);
        assert!(search(&world, "c:light").is_empty());
        assert!(search(&world, "p:lamp").is_empty(), "no placement");
    }
}
