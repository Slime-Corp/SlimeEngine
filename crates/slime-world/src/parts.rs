//! The files of a level spawned in a world: which of them holds each entity, and the parts that
//! commands add and take out (`docs/adr/0362-levels-of-several-files.md`).
//!
//! A level's files are numbered: 0 for its own, then its parts, from 1, in their order. A part
//! taken out keeps its number, so that those of the entities of the others hold.

use std::collections::HashSet;

use slime_assets::AssetId;

use crate::entity::Entity;
use crate::error::WorldError;
use crate::identity::PersistentId;
use crate::library::{AssetName, PartFile, ResolvedScene};
use crate::scene_file::valid_id;
use crate::world::{Identity, SpawnedScene, World};
use crate::write_back::places;

/// How a command names a level's own file, which no part can be named.
pub(crate) const OWN_FILE: &str = ".";

/// The number of a level's own file.
pub(crate) const OWN: u32 = 0;

/// A part of a level spawned in a world.
#[derive(Clone, Debug)]
pub(crate) struct SpawnedPart {
    pub(crate) file: PartFile,
    /// How the level's own table of assets names it, if a command added it since the level was
    /// read.
    pub(crate) asset: Option<AssetName>,
    /// Whether a command took it out.
    pub(crate) gone: bool,
}

/// A part of a level as a world holds it ([`World::parts`]): another file that holds its entities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part<'w> {
    /// Its ID in the level, `north`, by which commands name it.
    pub id: &'w str,
    /// The asset ID of its scene file.
    pub scene: AssetId,
    /// Where its scene file is, relative to the level's own and written with `/`, as the level's
    /// table of assets says it, if it does.
    pub path: Option<&'w str>,
}

impl SpawnedScene {
    /// Its parts as `scene` was read with them.
    pub(crate) fn parts_of(scene: &ResolvedScene) -> Vec<SpawnedPart> {
        let parts = scene.0.parts.iter();
        parts
            .map(|file| SpawnedPart {
                file: file.clone(),
                asset: None,
                gone: false,
            })
            .collect()
    }

    /// The number of the file that commands name `name`.
    fn number(&self, name: &str) -> Option<u32> {
        if name == OWN_FILE {
            return Some(OWN);
        }
        let mut parts = self.parts.iter();
        let index = parts.position(|part| !part.gone && part.file.id == name)?;
        Some(u32::try_from(index).expect("a level's parts fit a file") + 1)
    }

    /// How commands name the file numbered `number`.
    fn name(&self, number: u32) -> &str {
        match number.checked_sub(1) {
            None => OWN_FILE,
            Some(index) => &self.parts[index as usize].file.id,
        }
    }
}

impl World {
    /// The parts of the level spawned under `key`, the other files that hold its entities, in their
    /// order: those that its file named as it was read, but for those that commands took out, and
    /// those that commands added ([`Command::AddPart`](crate::Command)). None for a level of one
    /// file, and for a key under which no scene is spawned.
    pub fn parts(&self, key: &str) -> impl Iterator<Item = Part<'_>> {
        let level = self.scenes.get(key);
        level.into_iter().flat_map(|level| {
            let parts = level.parts.iter().filter(|part| !part.gone);
            parts.map(|part| {
                let read = || {
                    let mut assets = level.scene.0.assets.iter();
                    assets.find(|asset| asset.id == part.file.scene)
                };
                Part {
                    id: &part.file.id,
                    scene: part.file.scene,
                    path: (part.asset.as_ref())
                        .or_else(read)
                        .and_then(|asset| asset.path.as_deref()),
                }
            })
        })
    }

    /// The file of its level that holds `entity`, as commands name it: a part's ID, `north`, or
    /// `.`, the level's own file, for the root and in a level of one file. It is that of its
    /// parent, or of the placement that made it; that of a child of the level's root is its own,
    /// which [`Command::Reparent`](crate::Command) changes. `None` for an entity that is not under
    /// the root of a scene spawned under a key.
    pub fn file_of(&self, entity: Entity) -> Option<&str> {
        if self.level_of_root(entity).is_some() {
            return Some(OWN_FILE);
        }
        let (level, number) = self.file_number(entity)?;
        Some(level.name(number))
    }

    /// The scene of which `entity` is the root, spawned under a key.
    fn level_of_root(&self, entity: Entity) -> Option<&SpawnedScene> {
        if !self.contains(entity) {
            return None;
        }
        match &self.nodes[entity.index() as usize].identity {
            Identity::Scene(id) if id.parts().len() == 1 => self.scenes.get(&id.parts()[0]),
            _ => None,
        }
    }

    /// The scene spawned under a key whose root `entity` is below, and the number of its file that
    /// holds `entity`: that of what holds it, as [`World::write_scene`] writes it, up to a child of
    /// the root.
    fn file_number(&self, entity: Entity) -> Option<(&SpawnedScene, u32)> {
        // A placement put under an entity of its own is written under the root: a walk that comes
        // back to where it was ends there.
        let mut walked = Vec::new();
        let mut at = self.placement_root(entity).unwrap_or(entity);
        loop {
            let parent = self.parent(at)?;
            if let Some(level) = self.level_of_root(parent) {
                return Some((level, self.nodes[at.index() as usize].file));
            }
            walked.push(at);
            let holder = self.placement_root(parent).unwrap_or(parent);
            if walked.contains(&holder) {
                let key = self.persistent_id(at)?.parts()[0].clone();
                let level = self.scenes.get(&key)?;
                return Some((level, self.nodes[at.index() as usize].file));
            }
            at = holder;
        }
    }

    /// The name of the file that holds `entity`, for a command that puts it back where it is: only
    /// a child of the root of a level of several files says one.
    pub(crate) fn file_named(&self, entity: Entity) -> Option<String> {
        let level = self.level_of_root(self.parent(entity)?)?;
        let number = self.nodes[entity.index() as usize].file;
        (!level.parts.is_empty()).then(|| level.name(number).to_owned())
    }

    /// The number of the file that a command puts an entity named `id` in, under `parent`: the one
    /// that it names, `file`, else the one that `held` says, else that of the level's own file.
    /// `None` where the parent's file holds it, which `file` may only repeat.
    ///
    /// # Errors
    ///
    /// [`WorldError::NoFile`] for a file that the level does not have, or that is not the parent's.
    pub(crate) fn file_asked(
        &self,
        id: &PersistentId,
        parent: Option<Entity>,
        file: Option<&str>,
        held: Option<u32>,
    ) -> Result<Option<u32>, WorldError> {
        let refused = |file: &str, reason: &'static str| WorldError::NoFile {
            entity: id.clone(),
            file: file.to_owned(),
            reason,
        };
        if let Some(level) = parent.and_then(|parent| self.level_of_root(parent)) {
            return match file {
                None => Ok(Some(held.unwrap_or(OWN))),
                Some(file) => match level.number(file) {
                    Some(number) => Ok(Some(number)),
                    None => Err(refused(file, "the level has no such file")),
                },
            };
        }
        match file {
            Some(file) if parent.and_then(|parent| self.file_of(parent)) != Some(file) => Err(
                refused(file, "an entity below another is in the file of its parent"),
            ),
            _ => Ok(None),
        }
    }

    /// The number of the file that holds `entity`, before a command moves it.
    pub(crate) fn file_held(&self, entity: Entity) -> Option<u32> {
        self.file_number(entity).map(|(_, number)| number)
    }

    /// The rank among the children of `root`, a level's root, that puts `child` in the file
    /// numbered `file` at `rank`, or last: the children that one file holds stay together, in the
    /// order of the files, which is all that the files say of it. It costs a step per child.
    pub(crate) fn rank_in_file(
        &self,
        child: Entity,
        root: Entity,
        file: u32,
        rank: Option<usize>,
    ) -> usize {
        let (mut before, mut last) = (0, 0);
        for sibling in self.children(root).filter(|&sibling| sibling != child) {
            let held = self.nodes[sibling.index() as usize].file;
            before += usize::from(held < file);
            last += usize::from(held <= file);
        }
        rank.map_or(last, |rank| rank.clamp(before, last))
    }

    /// Whether the level of `root` has several files, or had: its children are then kept together
    /// by file.
    pub(crate) fn of_several_files(&self, root: Entity) -> bool {
        self.level_of_root(root)
            .is_some_and(|level| !level.parts.is_empty())
    }

    /// Adds the part `part`, the scene file `scene` at `path`, to the level `level`, last, or where
    /// it was if a command took it out.
    ///
    /// # Errors
    ///
    /// [`WorldError::NoScene`] when `level` is not a key under which a scene is spawned, and
    /// [`WorldError::Part`] for an ID that a file cannot hold or that a part has, or a scene that
    /// is the level, a part of it already, or one that it places.
    pub(crate) fn add_part(
        &mut self,
        level: &PersistentId,
        part: &str,
        scene: AssetId,
        path: &str,
    ) -> Result<(), WorldError> {
        let refused = |reason: String| WorldError::Part {
            part: part.to_owned(),
            reason,
        };
        valid_id(part).map_err(|reason| refused(reason.to_string()))?;
        let key = key_of(level)?;
        let mut placed = self.nodes.iter().filter_map(|node| match &node.identity {
            Identity::Scene(id) if id.parts()[0] == key => node.placement.as_ref(),
            _ => None,
        });
        let mut seen = HashSet::new();
        if placed.any(|placement| places(&placement.prefab, scene, &mut seen)) {
            return Err(refused("the level places its scene, a prefab".to_owned()));
        }
        let level = self
            .scenes
            .get_mut(key)
            .ok_or_else(|| WorldError::NoScene(key.to_owned()))?;
        if level.scene.id() == scene {
            return Err(refused("its scene is the level's own file".to_owned()));
        }
        if let Some(other) = level
            .parts
            .iter()
            .find(|other| !other.gone && (other.file.id == part || other.file.scene == scene))
        {
            return Err(refused(format!(
                "the level has the part `{}`, of the same ID or the same scene",
                other.file.id
            )));
        }
        let taken_out = level
            .parts
            .iter_mut()
            .find(|other| other.file.id == part && other.file.scene == scene);
        if let Some(back) = taken_out {
            back.gone = false;
            if let Some(asset) = &mut back.asset {
                asset.path = Some(path.to_owned());
            }
            self.next_tick();
            return Ok(());
        }
        let hex = format!("{:032x}", scene.as_u128());
        let taken = |name: &String| {
            let mut read = level.scene.0.assets.iter();
            let mut added = level.parts.iter().filter_map(|part| part.asset.as_ref());
            read.any(|asset| asset.name == *name) || added.any(|asset| asset.name == *name)
        };
        let name = std::iter::once(part.to_owned())
            .chain([8, 16, 32].map(|length| format!("{part}-{}", &hex[..length])))
            .find(|name| !taken(name))
            .ok_or_else(|| refused("every name of its scene is taken".to_owned()))?;
        level.parts.push(SpawnedPart {
            file: PartFile {
                id: part.to_owned(),
                scene,
                name: part.to_owned(),
                assets: Vec::new(),
            },
            asset: Some(AssetName {
                name,
                id: scene,
                path: Some(path.to_owned()),
            }),
            gone: false,
        });
        self.next_tick();
        Ok(())
    }

    /// Takes the part `part` out of the level `level`, and gives its scene file and its path.
    ///
    /// # Errors
    ///
    /// [`WorldError::NoScene`] as [`World::add_part`], and [`WorldError::Part`] for a part that the
    /// level does not have, or that holds an entity.
    pub(crate) fn remove_part(
        &mut self,
        level: &PersistentId,
        part: &str,
    ) -> Result<(AssetId, String), WorldError> {
        let refused = |reason: String| WorldError::Part {
            part: part.to_owned(),
            reason,
        };
        let key = key_of(level)?;
        let found = self.parts(key).find(|it| it.id == part);
        let (scene, path) = found
            .map(|it| (it.scene, it.path.unwrap_or_default().to_owned()))
            .ok_or_else(|| refused("the level has no such part".to_owned()))?;
        let number = self.scenes[key].number(part).expect("found just above");
        let root = self
            .find(level)
            .ok_or_else(|| WorldError::NotFound(level.clone()))?;
        let mut children = self.children(root);
        if let Some(held) = children.find(|child| self.nodes[child.index() as usize].file == number)
        {
            let held = self.persistent_id(held).map(|id| format!(" `{id}`"));
            return Err(refused(format!(
                "it holds{}, which moves to another file first",
                held.unwrap_or_default()
            )));
        }
        let level = self.scenes.get_mut(key).expect("found above");
        level.parts[number as usize - 1].gone = true;
        self.next_tick();
        Ok((scene, path))
    }
}

/// The key under which the scene whose root `level` names is spawned.
fn key_of(level: &PersistentId) -> Result<&str, WorldError> {
    match level.parts() {
        [key] => Ok(key),
        _ => Err(WorldError::NoScene(level.to_string())),
    }
}
