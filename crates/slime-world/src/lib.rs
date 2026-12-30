#![doc = include_str!("../README.md")]

mod base;
mod change;
mod command;
mod components;
mod copying;
mod deletion;
mod document;
mod entity;
mod error;
mod hierarchy;
mod identity;
mod library;
mod parts;
mod query;
mod reflection;
mod scene;
mod scene_file;
mod scene_upgrade;
mod steps;
mod storage;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
mod transform;
mod unload;
mod world;
mod write_back;

pub use change::{Mut, Removals, Tick, Ticks};
pub use command::{Command, CommandTextError, Identities, Renaming};
pub use components::{Driven, Extras, Hidden, Light, Meshes, Name, Persistence, Unsaved};
pub use deletion::Deleted;
pub use document::{DocumentError, Loaded, SetAside};
pub use entity::Entity;
pub use error::WorldError;
pub use hierarchy::Children;
pub use identity::{ParsePersistentIdError, PersistentId};
#[cfg(feature = "development")]
pub use library::PLAY_SCENES_ENV_VAR;
pub use library::{
    MAX_ENTITIES, MAX_NESTING, MAX_SCENE_SIZE, Placement, ResolvedScene, SceneError, SceneLibrary,
};
pub use parts::Part;
pub use query::{Query, QueryIter, QueryMut};
pub use scene_file::{OutlineAsset, OutlineEntity, OutlinePart, SceneOutline, outline};
pub use scene_upgrade::upgrade_scene;
pub use transform::{GlobalTransform, Transform};
pub use world::{Component, World};
pub use write_back::{Written, WrittenPart};

#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn a_world_its_handles_and_its_errors_can_be_shared_between_threads() {
        send_and_sync::<World>();
        send_and_sync::<Entity>();
        send_and_sync::<PersistentId>();
        send_and_sync::<Command>();
        send_and_sync::<WorldError>();
        send_and_sync::<SceneLibrary>();
        send_and_sync::<ResolvedScene>();
        send_and_sync::<SceneError>();
    }
}
