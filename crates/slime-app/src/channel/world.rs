//! The family `world`: the entities of the running game, read by pages and changed by commands.

use slime_channel::page::{Listing, Page, Pager, cut};
use slime_channel::{Author, ComponentText, EntitySummary, Fault, Incoming, Reply};
use slime_reflect::{Kind, Path, Registry, Value};
use slime_serialize::{Composer, Document, Mode};
use slime_world::{Command, Entity, Identities, Name, PersistentId, SceneLibrary, World};

use super::{DevChannel, Reach, author, failed};
use crate::editing::Rules;

impl DevChannel {
    /// Sets the part at `path` of the component of the entity `entity` to `value`, for `incoming`.
    pub(super) fn set_property(
        &self,
        reach: &mut Reach<'_, '_>,
        incoming: &Incoming,
        entity: &str,
        component: &str,
        path: &str,
        value: &str,
    ) -> Reply {
        let author = author(incoming);
        let host = &mut reach.host.sim;
        match set_part(reach.rules, host, &author, entity, component, path, value) {
            Ok(()) => {
                self.log(
                    incoming,
                    format_args!("set `{path}` of `{component}` of {entity:?}"),
                );
                Reply::Done
            }
            Err(why) => failed(why),
        }
    }

    /// Applies the texts of `commands` to the world in their order, for `incoming`.
    pub(super) fn apply(
        &self,
        reach: &mut Reach<'_, '_>,
        incoming: &Incoming,
        commands: &[String],
    ) -> Reply {
        let (applied, reply) = apply_in_order(
            &mut reach.host.sim,
            reach.rules,
            &author(incoming),
            commands,
        );
        if applied > 0 {
            self.log(
                incoming,
                format_args!("applied {applied} commands to the world"),
            );
        }
        reply
    }
}

/// The entity of `world` and its name, as a list of entities gives it.
pub(super) fn summary(world: &World, entity: Entity) -> EntitySummary {
    EntitySummary {
        identity: world
            .persistent_id(entity)
            .map(|id| id.to_string())
            .unwrap_or_default(),
        name: world
            .get::<Name>(entity)
            .map(|name| name.0.clone())
            .unwrap_or_default(),
        cut: Vec::new(),
    }
}

/// A page of the entities of `world` whose name or identity holds `filter`, whatever its case,
/// from `cursor`, none for the list's start, in the order of the world's slots: bounded by `page`
/// and `time_up`, each slot read counted as a visit, its texts cut to fit
/// (`docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md`).
pub(super) fn entities(
    world: &World,
    filter: &str,
    cursor: Option<&str>,
    page: Page,
    time_up: impl FnMut() -> bool,
) -> Result<Reply, Fault> {
    let filter = filter.to_lowercase();
    let listing = Listing {
        list: "entities",
        filter: &filter,
    };
    let after = match cursor {
        None => None,
        Some(cursor) => match listing.place(cursor, page.program, world.number())?[..] {
            [] => None,
            [slot] => Some(u32::try_from(slot).map_err(|_| {
                Fault::new(
                    Fault::BAD_PARAMS,
                    format!("`{cursor}` is not a cursor of this list"),
                )
            })?),
            _ => {
                return Err(Fault::new(
                    Fault::BAD_PARAMS,
                    format!("`{cursor}` is not a cursor of this list"),
                ));
            }
        },
    };
    let mut pager = Pager::new(page, time_up);
    let mut slots = world.entities_after(after);
    let (mut entities, mut last) = (Vec::new(), after);
    while pager.visit() {
        let Some((slot, entity)) = slots.next() else {
            return Ok(Reply::Entities {
                entities,
                next: None,
            });
        };
        let Some(entity) = entity else {
            last = Some(slot);
            continue;
        };
        let mut found = summary(world, entity);
        if !(found.identity.to_lowercase().contains(&filter)
            || found.name.to_lowercase().contains(&filter))
        {
            last = Some(slot);
            continue;
        }
        for (field, text) in [("identity", &mut found.identity), ("name", &mut found.name)] {
            if cut(text, page.text_bytes()) {
                found.cut.push(field.to_owned());
            }
        }
        if !pager.take(&found) {
            // Left for the next page.
            break;
        }
        entities.push(found);
        last = Some(slot);
    }
    // The page ended before the slots did: the next starts after the last read, or from the
    // first.
    let place: Vec<u64> = last.map(u64::from).into_iter().collect();
    Ok(Reply::Entities {
        entities,
        next: Some(listing.cursor(page.program, world.number(), &place)),
    })
}

/// The entity of `world` whose persistent identity is `identity`, and that identity.
fn find(world: &World, identity: &str) -> Result<(Entity, PersistentId), String> {
    let id: PersistentId = identity
        .parse()
        .map_err(|error| format!("`{identity}` is no persistent identity: {error}"))?;
    let entity = world
        .find(&id)
        .ok_or_else(|| format!("no entity alive has the persistent identity `{identity}`"))?;
    Ok((entity, id))
}

/// The entity of `world` named `identity`, its parent and its components as text.
pub(super) fn entity_text(world: &World, identity: &str) -> Result<Reply, String> {
    let (entity, _) = find(world, identity)?;
    let names = Identities(world);
    let components = world
        .component_names(entity)
        .into_iter()
        .filter_map(|name| {
            let value = world.component_value(entity, name)?;
            let mut composer = Composer::new(world.registry()).naming(&names);
            let text = composer
                .put(&[], name, &value)
                .and_then(|()| composer.finish())
                .unwrap_or_else(|error| format!("# cannot be written: {error}"));
            Some(ComponentText {
                name: name.to_owned(),
                value: text,
            })
        })
        .collect();
    let parent = world
        .parent(entity)
        .and_then(|parent| world.persistent_id(parent))
        .map(|id| id.to_string())
        .unwrap_or_default();
    Ok(Reply::Entity {
        entity: summary(world, entity),
        parent,
        components,
    })
}

/// Sets the part at `path` of the component of `world`'s entity `identity` to `text`, a value in the
/// engine's notation, as a command of `author` does between two steps, through `rules`
/// ([`Rules::apply_for`]).
fn set_part(
    rules: &mut Rules<'_>,
    host: &mut slime_sim::Host,
    author: &Author,
    identity: &str,
    component: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    let world = host.world();
    let (entity, id) = find(world, identity)?;
    let path: Path = path
        .parse()
        .map_err(|error| format!("`{path}` is no property path: {error}"))?;
    let current = world
        .component_value(entity, component)
        .ok_or_else(|| format!("`{identity}` holds no component `{component}`"))?;
    let registry = world.registry();
    let ty_name = registry
        .get(component)
        .map(|registration| registration.info().name.clone())
        .ok_or_else(|| format!("no component type `{component}`"))?;
    let ty = registry
        .type_at(&ty_name, &current, &path)
        .map_err(|error| error.to_string())?;
    let value = read_value(registry, &ty, text, &Identities(world))?;
    let command = Command::SetProperty {
        entity: id,
        component: ty_name,
        path,
        value,
    };
    rules
        .apply_for(host, command, author)
        .map_err(|error| crate::error_chain(&*error))
}

/// The value of the type named `ty` that `text`, in the engine's notation, writes. An option is
/// given as its value, or as `[]` for none.
pub(super) fn read_value(
    registry: &Registry,
    ty: &str,
    text: &str,
    names: &Identities<'_>,
) -> Result<Value, String> {
    let read = |ty: &str, text: &str| -> Result<Value, String> {
        let document = format!("value = {text}\n");
        Document::parse(registry, &document, Mode::Strict)
            .and_then(|mut document| document.read(&["value"], ty, Some(names)))
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "no value".to_owned())
    };
    let option = registry
        .get(ty)
        .and_then(|registration| match &registration.info().kind {
            Kind::Option(inner) => Some(inner.clone()),
            _ => None,
        });
    match option {
        // `[]`, or `[value]`, as documents write options elsewhere than in fields; else the value.
        Some(inner) => read(ty, text)
            .or_else(|_| read(&inner, text).map(|value| Value::Option(Some(Box::new(value))))),
        None => read(ty, text),
    }
}

/// Applies `commands` of `author`, the texts of the world's commands, each read as `world` is when
/// it comes, through the library of scenes of `rules` for those that place a prefab, and applied
/// by them ([`Rules::apply_for`]), in their order
/// (`docs/adr/0165-editing-while-playing.md`): it fails at the first that cannot be read or that the
/// rules refuse, those after it not applied. Also how many were applied.
fn apply_in_order(
    host: &mut slime_sim::Host,
    rules: &mut Rules<'_>,
    author: &Author,
    commands: &[String],
) -> (usize, Reply) {
    for (index, text) in commands.iter().enumerate() {
        let read = {
            let mut none = SceneLibrary::new();
            let scenes = rules.scenes().unwrap_or(&mut none);
            Command::read(text, host.world(), scenes)
        };
        let applied = read.map_err(|error| error.to_string()).and_then(|command| {
            rules
                .apply_for(host, command, author)
                .map_err(|error| crate::error_chain(&*error))
        });
        if let Err(why) = applied {
            let left = commands.len() - index - 1;
            let why = format!("command {index}: {why}; the commands after it, {left}, not applied");
            return (index, failed(why));
        }
    }
    (commands.len(), Reply::Done)
}
