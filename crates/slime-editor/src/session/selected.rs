//! The steps that the operations make of what is selected: each the request of a step, which the
//! core then answers as any other.

use std::collections::HashSet;

use slime_app::AppError;
use slime_assets::AssetId;
use slime_math::DVec3;
use slime_reflect::Reflect;
use slime_world::{Command, Entity, GlobalTransform, Name, PersistentId, Transform, World};
use slime_world_render::Picker;

use super::opening::ShownLevel;
use crate::arrange::{self, Way};
use crate::editor::Editor;
use crate::handles;
use crate::shared::Request;

/// What is selected in the level of an editor, as its world stands.
pub(super) struct Selected<'a> {
    editor: &'a Editor,
    world: &'a World,
}

impl<'a> Selected<'a> {
    /// What is selected in `editor`, whose level is in `world`.
    ///
    /// # Errors
    ///
    /// Without a level open.
    pub(super) fn of(editor: Option<&'a Editor>, world: &'a World) -> Result<Self, AppError> {
        let editor = editor.ok_or("no level is open")?;
        Ok(Self { editor, world })
    }

    /// The outermost of the entities selected below the level's root, each without an ancestor
    /// among them (`docs/adr/0162-creating-copying-and-arranging.md`).
    ///
    /// # Errors
    ///
    /// When nothing below the level's root is selected.
    fn outermost(&self) -> Result<Vec<Entity>, AppError> {
        let Self { editor, world } = *self;
        let selected: Vec<Entity> = editor
            .selection()
            .iter()
            .filter_map(|id| world.find(id))
            .collect();
        let outermost = handles::outermost_below_root(world, &selected);
        if outermost.is_empty() {
            return Err("nothing below the level's root is selected".into());
        }
        Ok(outermost)
    }

    /// The middle of the outermost of what is selected, or the world's origin.
    fn middle(&self) -> DVec3 {
        self.outermost()
            .ok()
            .and_then(|selected| handles::middle(self.world, &selected))
            .unwrap_or(DVec3::ZERO)
    }

    /// The text that copies the outermost of what is selected ([`Editor::copy`]).
    pub(super) fn copied(&self) -> Result<String, AppError> {
        let Self { editor, world } = *self;
        let roots: Vec<PersistentId> = self
            .outermost()?
            .into_iter()
            .filter_map(|entity| world.persistent_id(entity))
            .collect();
        Ok(editor.copy(world, &roots)?)
    }

    /// The step that creates an entity named `entity` at the level's root, at the middle of what is
    /// selected or at the origin, and selects it.
    pub(super) fn created(&self) -> Result<Request, AppError> {
        let Self { editor, world } = *self;
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let at = self.middle();
        let id = editor.new_id(world, "entity");
        let transform = Transform {
            translation: handles::into_parent(&handles::placed_at(world, Some(root)), at),
            ..Transform::IDENTITY
        };
        Ok(Request::Apply {
            label: "Create an entity".to_owned(),
            commands: vec![Command::Create {
                entity: id.clone(),
                parent: Some(PersistentId::new([editor.key()])),
                rank: None,
                file: None,
                components: vec![
                    ("Name".to_owned(), Name("entity".to_owned()).to_value()),
                    ("Transform".to_owned(), transform.to_value()),
                ],
            }],
            selection: Some(vec![id]),
        })
    }

    /// The step, `label`, that deletes the outermost of what is selected, and selects nothing.
    ///
    /// # Errors
    ///
    /// As [`Selected::outermost`].
    pub(super) fn deleted(&self, label: String) -> Result<Request, AppError> {
        let commands = self
            .outermost()?
            .into_iter()
            .filter_map(|entity| self.world.persistent_id(entity))
            .map(|entity| Command::Delete { entity })
            .collect();
        Ok(Request::Apply {
            label,
            commands,
            selection: Some(Vec::new()),
        })
    }

    /// The step that puts the outermost of what is selected under a new entity named `group`, at
    /// their middle, under the parent that they share or at the level's root, each where it was in
    /// the world, and selects the group.
    ///
    /// # Errors
    ///
    /// As [`Selected::outermost`], and for an entity that a placement holds but for its root, which
    /// a scene file cannot move out of its place.
    pub(super) fn grouped(&self) -> Result<Request, AppError> {
        let Self { editor, world } = *self;
        let selected = arrange::tree_order(world, &self.outermost()?);
        if let Some(&held) = selected.iter().find(|&&entity| {
            world
                .placement_root(entity)
                .is_some_and(|root| root != entity)
        }) {
            let id = world.persistent_id(held).map(|id| id.to_string());
            return Err(format!(
                "`{}` belongs to a placement, out of which it cannot be moved",
                id.unwrap_or_default()
            )
            .into());
        }
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let first = world.parent(selected[0]);
        let parent = if selected.iter().all(|&entity| world.parent(entity) == first) {
            first.unwrap_or(root)
        } else {
            root
        };
        let parent_id = world
            .persistent_id(parent)
            .ok_or("the parent has no identity")?;
        // The group goes to the file of what it holds, where that is one.
        let file = world.file_of(selected[0]);
        let file = file.filter(|file| {
            let mut selected = selected.iter();
            arrange::in_files(world, parent)
                && selected.all(|&entity| world.file_of(entity) == Some(file))
        });
        let around = handles::placed_at(world, Some(parent));
        let pivot = handles::middle(world, &selected).unwrap_or(around.translation);
        let id = editor.new_id(world, "group");
        // The group turned and scaled as its parent is, where the middle is.
        let group = GlobalTransform {
            translation: pivot,
            ..around
        };
        let mut commands = vec![Command::Create {
            entity: id.clone(),
            parent: Some(parent_id),
            rank: None,
            file: file.map(str::to_owned),
            components: vec![
                ("Name".to_owned(), Name("group".to_owned()).to_value()),
                (
                    "Transform".to_owned(),
                    Transform {
                        translation: handles::into_parent(&around, pivot),
                        ..Transform::IDENTITY
                    }
                    .to_value(),
                ),
            ],
        }];
        for entity in selected {
            let Some(entity_id) = world.persistent_id(entity) else {
                continue;
            };
            commands.push(Command::Reparent {
                entity: entity_id.clone(),
                parent: Some(id.clone()),
                rank: None,
                file: None,
            });
            // Where it was in the world, if it is placed.
            if let Some(moved) = handles::kept(world, entity, &group) {
                commands.push(handles::set_transform(entity_id, &moved));
            }
        }
        Ok(Request::Apply {
            label: "Group".to_owned(),
            commands,
            selection: Some(vec![id]),
        })
    }

    /// The commands that move the outermost of what is selected, children of the level's root, to
    /// the file `file` of the level, as commands name it: a part's ID, or `.` for the level's own.
    ///
    /// # Errors
    ///
    /// As [`Selected::outermost`], for an entity below another, which is in the file of its parent,
    /// and when each is in the file already. A file that the level does not have is refused as the
    /// commands apply.
    pub(super) fn moved_to_file(&self, file: &str) -> Result<Vec<Command>, AppError> {
        let Self { editor, world } = *self;
        let selected = arrange::tree_order(world, &self.outermost()?);
        let root = editor.root(world).ok_or("the level's root is not alive")?;
        let mut commands = Vec::new();
        for entity in selected {
            let id = world.persistent_id(entity).ok_or("it has no identity")?;
            if world.parent(entity) != Some(root) {
                return Err(format!(
                    "`{id}` is below another entity, and in its file: move that one, or take it out of \
                     it first"
                )
                .into());
            }
            if world.file_of(entity) != Some(file) {
                commands.push(Command::Reparent {
                    entity: id,
                    parent: Some(PersistentId::new([editor.key()])),
                    rank: None,
                    file: Some(file.to_owned()),
                });
            }
        }
        if commands.is_empty() {
            return Err("what is selected is in that file already".into());
        }
        Ok(commands)
    }

    /// The step, `label`, that moves the outermost of what is selected the way `way` in the
    /// hierarchy ([`arrange::moves`]).
    ///
    /// # Errors
    ///
    /// As [`Selected::outermost`], and when nothing selected moves, as when what is selected is
    /// first among its siblings already, or belongs to a placement.
    pub(super) fn rearranged(&self, label: String, way: Way) -> Result<Request, AppError> {
        let world = self.world;
        let selected = arrange::tree_order(world, &self.outermost()?);
        let commands = arrange::moved(world, &arrange::moves(world, &selected, way));
        if commands.is_empty() {
            return Err("nothing selected moves so".into());
        }
        Ok(Request::Apply {
            label,
            commands,
            selection: None,
        })
    }

    /// The step, `label`, that moves the outermost of what is selected by a snap's distance
    /// towards `direction`, in the world.
    pub(super) fn nudged(&self, label: String, direction: DVec3) -> Result<Request, AppError> {
        let world = self.world;
        let by = direction * handles::SNAP_DISTANCE;
        let commands = self
            .outermost()?
            .into_iter()
            .filter_map(|entity| {
                let id = world.persistent_id(entity)?;
                let mut moved = *world.get::<Transform>(entity)?;
                let at = world.interpolated_transform(entity, 1.0)?;
                let parent = handles::placed_at(world, world.parent(entity));
                moved.translation = handles::into_parent(&parent, at.translation + by);
                Some(handles::set_transform(id, &moved))
            })
            .collect();
        Ok(Request::Apply {
            label,
            commands,
            selection: None,
        })
    }
}

/// The step that places the prefab `prefab`, its asset ID or its name, as the palette shows
/// it, of `prefabs`, those that the level of `editor` can place, at the level's root, its root at the middle of what is selected or at the world's
/// origin, not turned nor scaled, under an identity named after its file, and selects it
/// (`docs/adr/0163-placing-prefabs-and-the-history-panel.md`).
///
/// # Errors
///
/// Without a level open, for a prefab that the level cannot place, one that cannot be resolved,
/// and one that places the level, which would then hold itself.
pub(super) fn placed(
    editor: Option<&mut Editor>,
    world: &World,
    prefabs: &[(AssetId, String)],
    prefab: &str,
) -> Result<Request, AppError> {
    let asked: Option<AssetId> = prefab.parse().ok();
    let (id, name) = prefabs
        .iter()
        .find(|(id, name)| name == prefab || asked == Some(*id))
        .ok_or_else(|| format!("`{prefab}` is not a prefab that the level can place"))?;
    let editor = editor.ok_or("no level is open")?;
    let at = Selected { editor, world }.middle();
    let root = editor.root(world).ok_or("the level's root is not alive")?;
    let resolved = editor
        .scenes()
        .resolve(world.registry(), *id)
        .map_err(|error| format!("`{name}` cannot be placed: {error}"))?;
    if resolved.places(editor.asset()) {
        return Err(format!("`{name}` places the level, which would then hold itself").into());
    }
    // Named after its file's name, without its directories and its extensions.
    let file = name.split(": ").next().unwrap_or(name);
    let base = file
        .rsplit('/')
        .next()
        .and_then(|file| file.split('.').next())
        .filter(|base| !base.is_empty())
        .unwrap_or("prefab");
    let placement = editor.new_id(world, base);
    let transform = Transform {
        translation: handles::into_parent(&handles::placed_at(world, Some(root)), at),
        ..Transform::IDENTITY
    };
    Ok(Request::Apply {
        label: "Place a prefab".to_owned(),
        commands: vec![
            Command::Place {
                entity: placement.clone(),
                parent: Some(PersistentId::new([editor.key()])),
                rank: None,
                file: None,
                prefab: resolved,
            },
            Command::Insert {
                entity: placement.clone(),
                component: "Transform".to_owned(),
                value: transform.to_value(),
            },
        ],
        selection: Some(vec![placement]),
    })
}

/// What drops what is selected onto what lies below it (`edit.drop`).
#[derive(Default)]
pub(super) struct Dropper {
    /// What casts the rays, made at the first drop in a level from its cooked data.
    picker: Option<Picker>,
}

impl Dropper {
    /// Another level opened, its cooked data read again: what casts the rays reads them too.
    pub(super) fn level_opened(&mut self) {
        self.picker = None;
    }

    /// The commands that drop each entity selected of `editor`, as `shown`, onto what lies below its origin, or below its
    /// meshes' lowest point if `bottom`, as the CPU's ray meets it, without physics
    /// (`docs/adr/0161-the-open-step-and-the-handles.md`): its own meshes and those below it in the
    /// hierarchy let the ray through, and what the user hid, which its lowest point counts all the
    /// same, since it moves whole. An entity with nothing below it stays.
    ///
    /// # Errors
    ///
    /// Without a level open, or when nothing lies below what is selected.
    pub(super) fn drops(
        &mut self,
        editor: Option<&Editor>,
        world: &World,
        shown: &ShownLevel,
        bottom: bool,
    ) -> Result<Vec<Command>, AppError> {
        let assets = shown.assets().cloned().ok_or("no level is open")?;
        let hidden = shown.eyes().hidden_entities(world);
        let picker = self.picker.get_or_insert_with(|| Picker::new(assets));
        let selection: Vec<Entity> = editor
            .ok_or("no level is open")?
            .selection()
            .iter()
            .filter_map(|identity| world.find(identity))
            .collect();
        // What each ray starts from: the origin, or the lowest point of what it draws, what the user
        // hid of it included.
        picker.set_hidden(HashSet::new());
        let starts: Vec<_> = handles::outermost(world, &selection)
            .into_iter()
            .filter_map(|entity| {
                let at = world.interpolated_transform(entity, 1.0)?;
                let local = *world.get::<Transform>(entity)?;
                let id = world.persistent_id(entity)?;
                let from = match bottom.then(|| picker.bounds(world, entity, 1.0)).flatten() {
                    Some((low, _)) => DVec3::new(at.translation.x, low.y, at.translation.z),
                    None => at.translation,
                };
                Some((entity, at, local, id, from))
            })
            .collect();
        // What the user hid is not there to land on; what the user locked is
        // (`docs/adr/0169-the-eye-and-the-lock.md`).
        picker.set_hidden(hidden);
        let mut commands = Vec::new();
        for (entity, at, mut moved, id, from) in starts {
            let own = |hit: &Entity| {
                std::iter::successors(Some(*hit), |&each| world.parent(each))
                    .any(|each| each == entity)
            };
            let Some(hit) = picker
                .cast_through(world, 1.0, (from, DVec3::NEG_Y))
                .into_iter()
                .find(|hit| !own(&hit.entity))
            else {
                continue;
            };
            let parent = handles::placed_at(world, world.parent(entity));
            moved.translation =
                handles::into_parent(&parent, at.translation - DVec3::Y * hit.distance);
            commands.push(handles::set_transform(id, &moved));
        }
        if commands.is_empty() {
            return Err("nothing lies below what is selected".into());
        }
        Ok(commands)
    }
}
