//! Scene files of an earlier layout brought to the layout now: a document as it is read, and a text
//! with its comments (`docs/adr/0362-levels-of-several-files.md`).

use std::collections::{HashMap, HashSet};

use slime_reflect::{Problem, Value};
use slime_serialize::{ReadError, upgrade_text};

use crate::document::{ADDED, CHANGED, REMOVED};
use crate::library::SceneError;
use crate::scene_file::{
    COMPONENTS, COMPONENTS_REMOVED, ENTITIES, ENTITIES_REMOVED, FORMER, LAYOUT, LAYOUT_VERSION,
    PARTS, PREFAB, ROOT, ROOT_NAME, VERSIONS,
};

/// The key of the types' versions at the top of a document, where layout 1 says them.
const TOP_VERSIONS: &str = "$versions";

/// A document's fields, by their keys.
type Fields = Vec<(String, Value)>;

/// The scene file `text`, the scene named `name`, of layout 1, written in the layout now, its
/// comments kept, each before what it was before; `None` if it is of the layout now already. What
/// it says is the same: no type is needed, and what it says wrong stays wrong, but for the paths of
/// its overrides, which must name what the file places. A text converted reads back as the document
/// that reading the old one makes, checked before it is returned. A text that says versions of types
/// and holds no entity then keeps them in its root, which a part of a level may not have.
///
/// ```
/// let old = "[assets]\nlamp = { id = \"00000000-0000-0000-0000-000000000002\" }\n\n\
///            [entities]\ngate = { prefab = \"lamp\" }\n\n\
///            [changed.\"gate/light\".Light.Point]\nintensity = 10.0 # Dimmer.\n";
/// let new = slime_world::upgrade_scene("yard", old).expect("a scene file").expect("of layout 1");
/// assert_eq!(
///     new,
///     "layout = 2\n\n[assets]\nlamp = { id = \"00000000-0000-0000-0000-000000000002\" }\n\n\
///      [entities.gate]\nprefab = \"lamp\"\n\n\
///      [entities.gate.changed.light.Light]\nPoint = { intensity = 10.0 } # Dimmer.\n"
/// );
/// assert!(slime_world::upgrade_scene("yard", &new).expect("a scene file").is_none());
/// ```
///
/// # Errors
///
/// [`SceneError::File`] for a text that is not a document, of a layout later than this program
/// reads, or whose overrides cannot be brought to the layout now: one of something that the file
/// does not make.
pub fn upgrade_scene(name: &str, text: &str) -> Result<Option<String>, SceneError> {
    let file = |error: ReadError| SceneError::File {
        scene: name.to_owned(),
        error,
    };
    upgrade_text(
        text,
        &HEADED,
        |fields| {
            let layout = fields.iter().find(|(key, _)| key == LAYOUT);
            if version(layout.map(|(_, value)| value))? == LAYOUT_VERSION {
                return Ok(None);
            }
            upgraded(fields).map(Some)
        },
        moved,
    )
    .map_err(file)
}

/// The tables of a scene file whose tables each go under a header of their own: a part or an
/// entity that changes then changes the lines of no other.
pub(crate) const HEADED: [&[&str]; 2] = [&[PARTS], &[ENTITIES]];

/// The layout that a scene file says under `layout`: 1 where it says none.
///
/// # Errors
///
/// For what is not a layout that this program reads.
pub(crate) fn version(layout: Option<&Value>) -> Result<u64, Problem> {
    let version = match layout {
        None => return Ok(1),
        Some(&Value::UInt(version)) => i128::from(version),
        Some(&Value::Int(version)) => i128::from(version),
        Some(_) => {
            return Err(Problem::Invalid(
                "the `layout` of a scene file is a number".to_owned(),
            ));
        }
    };
    u64::try_from(version)
        .ok()
        .filter(|version| (1..=LAYOUT_VERSION).contains(version))
        .ok_or_else(|| {
            Problem::Invalid(format!(
                "a scene file of layout {version}, where this program reads layouts 1 to \
                 {LAYOUT_VERSION}"
            ))
        })
}

/// The root of a scene file of layout 1, `fields`, in the layout now: the sections of overrides,
/// which layout 1 held at the root under the paths of their entities from it, put in the records of
/// their placements, under the paths from these; and the types' versions, if `fields` holds them,
/// in each table that holds components, where they are not needed too, as nothing here knows which
/// types a value holds, or in one record if none does.
///
/// # Errors
///
/// For an override of what the file does not make.
pub(crate) fn upgraded(fields: Fields) -> Result<Fields, Problem> {
    let mut sections = Vec::new();
    let mut versions = None;
    let mut root: Fields = vec![(LAYOUT.to_owned(), layout_value())];
    for (key, value) in fields {
        match key.as_str() {
            LAYOUT => {}
            // An empty table says nothing.
            TOP_VERSIONS => {
                versions = Some(value).filter(|value| *value != Value::Struct(Vec::new()));
            }
            CHANGED | ADDED | REMOVED => sections.push((key, value)),
            PARTS => return Err(later(PARTS)),
            _ => root.push((key, value)),
        }
    }
    for (key, value) in &root {
        match (key.as_str(), value) {
            (ROOT, record) => of_layout_1(record)?,
            (ENTITIES, Value::Struct(entities)) => {
                for (_, record) in entities {
                    of_layout_1(record)?;
                }
            }
            _ => {}
        }
    }
    if let Some((_, Value::Struct(entities))) = root.iter_mut().find(|(key, _)| key == ENTITIES) {
        let mut entities = Records::new(entities);
        for (section, value) in sections {
            let Value::Struct(paths) = value else {
                return Err(Problem::Invalid(format!("`{section}` is a table")));
            };
            if section == REMOVED {
                for (removed, value) in paths {
                    move_removed(&mut entities, &removed, value)?;
                }
                continue;
            }
            for (path, components) in paths {
                entities.give(&section, None, &path, components)?;
            }
        }
    } else if let Some((section, path)) = sections.iter().find_map(|(section, value)| {
        let Value::Struct(paths) = value else {
            return Some((section, String::new()));
        };
        Some((section, paths.first()?.0.clone()))
    }) {
        return Err(Problem::Invalid(format!(
            "`{section}` names `{path}`, where this scene places nothing"
        )));
    }
    if let Some(versions) = versions {
        let mut said = false;
        for (key, value) in &mut root {
            match (key.as_str(), value) {
                (ROOT, Value::Struct(record)) => said |= say_versions(record, &versions),
                (ENTITIES, Value::Struct(entities)) => {
                    for (_, record) in entities {
                        if let Value::Struct(record) = record {
                            said |= say_versions(record, &versions);
                        }
                    }
                }
                _ => {}
            }
        }
        if !said {
            keep_versions(&mut root, versions);
        }
    }
    Ok(root)
}

/// Holds `versions`, which no component of the file `root` needs, in the record of its first entity:
/// a file refused for one of them is not to read once converted. The root's record holds them where
/// the file has no entity: a part of a level, which may not have one, is refused then.
fn keep_versions(root: &mut Fields, versions: Value) {
    let entities = root.iter_mut().find(|(key, _)| key == ENTITIES);
    if let Some((_, Value::Struct(entities))) = entities {
        let record = entities.iter_mut().find_map(|(_, record)| match record {
            Value::Struct(record) => Some(record),
            // Refused as it is.
            _ => None,
        });
        if let Some(record) = record {
            let at = record.iter().position(|(key, _)| key == REMOVED);
            record.insert(at.unwrap_or(record.len()), (VERSIONS.to_owned(), versions));
            return;
        }
    }
    let refused =
        |(key, value): &(String, Value)| key == ROOT && !matches!(value, Value::Struct(_));
    if !root.iter().any(refused) {
        section_of(root, ROOT).push((VERSIONS.to_owned(), versions));
    }
}

/// Refuses `record`, the root's or an entity's, if it holds what layout 1 does not have: read as
/// layout 1 says, it would be lost without a word.
fn of_layout_1(record: &Value) -> Result<(), Problem> {
    let Value::Struct(record) = record else {
        return Ok(());
    };
    let later_keys = [VERSIONS, FORMER, CHANGED, ADDED, REMOVED];
    match record
        .iter()
        .find(|(key, _)| later_keys.contains(&key.as_str()))
    {
        Some((key, _)) => Err(later(key)),
        None => Ok(()),
    }
}

/// The error of `key`, which a file holds where layout 1 has none.
fn later(key: &str) -> Problem {
    Problem::Invalid(format!(
        "`{key}` is of layout {LAYOUT_VERSION}, and this scene file does not say \
         `{LAYOUT} = {LAYOUT_VERSION}`"
    ))
}

/// The number of the layout now, as a document holds it.
fn layout_value() -> Value {
    Value::Int(i64::try_from(LAYOUT_VERSION).expect("a small number"))
}

/// Holds `versions` in `record`, before its components, if it holds any; whether it does.
fn say_versions(record: &mut Fields, versions: &Value) -> bool {
    let at = record
        .iter()
        .position(|(key, _)| [COMPONENTS, CHANGED, ADDED].contains(&key.as_str()));
    if let Some(at) = at {
        record.insert(at, (VERSIONS.to_owned(), versions.clone()));
    }
    at.is_some()
}

/// The records of a scene file's entities, found by their IDs.
struct Records<'a> {
    entities: &'a mut Fields,
    at: HashMap<String, usize>,
    /// What the records were given, by a record's index, a section and a path: a placement may have
    /// as many overrides as the file holds.
    given: HashSet<(usize, String, String)>,
}

impl<'a> Records<'a> {
    fn new(entities: &'a mut Fields) -> Self {
        let at = entities
            .iter()
            .enumerate()
            .map(|(index, (id, _))| (id.clone(), index))
            .collect();
        Self {
            entities,
            at,
            given: HashSet::new(),
        }
    }

    /// The record that `path`, from the scene's root, begins with, and the rest of the path, from
    /// that entity: `.` for itself.
    ///
    /// # Errors
    ///
    /// When the file makes no such entity.
    fn record(&mut self, path: &str) -> Result<(&mut Fields, String), Problem> {
        let (first, inner) = path.split_once('/').unwrap_or((path, ROOT_NAME));
        let Some(&at) = self.at.get(first) else {
            return Err(Problem::Invalid(format!(
                "no placement `{first}` in this scene"
            )));
        };
        let Value::Struct(record) = &mut self.entities[at].1 else {
            return Err(Problem::Invalid(format!("`{first}` is not a table")));
        };
        if !record.iter().any(|(key, _)| key == PREFAB) {
            return Err(Problem::Invalid(format!(
                "`{first}` is an entity that this scene makes, not a placement: its record holds \
                 its components"
            )));
        }
        Ok((record, inner.to_owned()))
    }

    /// Holds `value` in the section `section` of the record that `path` begins with, or in the
    /// table `within` of that section, under the rest of the path.
    ///
    /// # Errors
    ///
    /// When the file makes no such placement, or gave it something there already: two paths of
    /// layout 1 for one entity.
    fn give(
        &mut self,
        section: &str,
        within: Option<&str>,
        path: &str,
        value: Value,
    ) -> Result<(), Problem> {
        let (record, inner) = self.record(path)?;
        let mut table = section_of(record, section);
        if let Some(within) = within {
            table = section_of(table, within);
        }
        table.push((inner.clone(), value));
        let (first, _) = path.split_once('/').unwrap_or((path, ROOT_NAME));
        if !self
            .given
            .insert((self.at[first], section.to_owned(), inner.clone()))
        {
            return Err(Problem::Invalid(format!("`{inner}` is given twice")));
        }
        Ok(())
    }
}

/// The table `key` of `record`, made if missing.
fn section_of<'a>(record: &'a mut Fields, key: &str) -> &'a mut Fields {
    let at = match record.iter().position(|(held, _)| held == key) {
        Some(at) => at,
        None => {
            record.push((key.to_owned(), Value::Struct(Vec::new())));
            record.len() - 1
        }
    };
    if !matches!(record[at].1, Value::Struct(_)) {
        record[at].1 = Value::Struct(Vec::new());
    }
    match &mut record[at].1 {
        Value::Struct(fields) => fields,
        _ => unreachable!("made a table above"),
    }
}

/// Moves what layout 1 held under `removed` in its section of removals to the records of
/// `entities`: a list of entities' paths, or components by their entities' paths.
fn move_removed(entities: &mut Records<'_>, removed: &str, value: Value) -> Result<(), Problem> {
    match (removed, value) {
        (ENTITIES_REMOVED, Value::List(paths)) => {
            for path in paths {
                let Value::Text(path) = path else {
                    return Err(Problem::Invalid(
                        "the entities removed are paths, as texts".to_owned(),
                    ));
                };
                let (record, inner) = entities.record(&path)?;
                let section = section_of(record, REMOVED);
                let at = section
                    .iter()
                    .position(|(key, _)| key == ENTITIES_REMOVED)
                    .unwrap_or_else(|| {
                        section.push((ENTITIES_REMOVED.to_owned(), Value::List(Vec::new())));
                        section.len() - 1
                    });
                if let Value::List(held) = &mut section[at].1 {
                    held.push(Value::Text(inner));
                }
            }
            Ok(())
        }
        (COMPONENTS_REMOVED, Value::Struct(paths)) => {
            for (path, components) in paths {
                entities.give(REMOVED, Some(COMPONENTS_REMOVED), &path, components)?;
            }
            Ok(())
        }
        _ => Err(Problem::Invalid(format!(
            "`{REMOVED}` holds `{ENTITIES_REMOVED}`, a list of paths, and `{COMPONENTS_REMOVED}`, a \
             table"
        ))),
    }
}

/// Where a scene file holds now what one of layout 1 held at `keys`, for its comments: those of an
/// override go with it, those of the list of the entities removed with the file's entities, and
/// those of the types' versions, often the file's first lines, with its layout.
fn moved(keys: &[String]) -> Vec<String> {
    let into = |section: &[&str], path: &String, rest: &[String]| {
        let (first, inner) = path.split_once('/').unwrap_or((path, ROOT_NAME));
        [ENTITIES, first]
            .iter()
            .chain(section)
            .chain(&[inner])
            .map(|&key| key.to_owned())
            .chain(rest.iter().cloned())
            .collect()
    };
    match keys {
        [section, path, rest @ ..] if section == CHANGED || section == ADDED => {
            into(&[section], path, rest)
        }
        [removed, components, path, rest @ ..]
            if removed == REMOVED && components == COMPONENTS_REMOVED =>
        {
            into(&[REMOVED, COMPONENTS_REMOVED], path, rest)
        }
        [section, ..] if [CHANGED, ADDED, REMOVED].contains(&section.as_str()) => {
            vec![ENTITIES.to_owned()]
        }
        [versions, ..] if versions == TOP_VERSIONS => vec![LAYOUT.to_owned()],
        _ => keys.to_vec(),
    }
}
