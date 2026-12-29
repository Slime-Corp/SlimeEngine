//! A document's text brought from one layout to another, its comments kept.

use std::collections::HashMap;

use slime_reflect::{Path, Problem, Value};

use crate::comments::keep_comments_moved;
use crate::compose::parsed;
use crate::text;
use crate::{ReadError, ReadProblem};

/// `text`, a document of an earlier layout of the program that reads it, brought to its layout now;
/// `None` once `upgrade` says so, for one that is of it already, which is not written again: its root's
/// fields, `$format` and `$versions` among them, as `upgrade` gives them back, which takes and gives values as [`Document::upgrade`](crate::Document::upgrade) says, written as a [`Composer`](crate::Composer) writes them, the
/// tables that a table of `headed` holds each under a header of its own
/// ([`Composer::with_headers`](crate::Composer::with_headers)). The comments of `text` are kept
/// ([`keep_comments`](crate::keep_comments)), each where `moved` says that the place it went with is
/// now, both named by their keys from the root. No type is needed: the values are left as they are,
/// but for the digits of a float, written the shortest way that reads back the same.
///
/// ```
/// use slime_reflect::Value;
/// use slime_serialize::upgrade_text;
///
/// let porch = "# By the door.\nporch = 30.0\n";
/// let text = upgrade_text(
///     porch,
///     &[],
///     |fields| Ok(Some(vec![("lamps".to_owned(), Value::Struct(fields))])),
///     |keys| [&["lamps".to_owned()], keys].concat(),
/// );
/// let text = text.expect("TOML").expect("upgraded");
/// assert_eq!(text, "# By the door.\nlamps = { porch = 30.0 }\n");
/// ```
///
/// # Errors
///
/// As [`Document::parse`](crate::Document::parse) of a text too large, of too many values, too deep or not TOML; the problem
/// that `upgrade` returns, at the document's root; and a problem there when what is written would
/// not be read, or would not read back as what `upgrade` gave.
pub fn upgrade_text(
    text: &str,
    headed: &[&[&str]],
    upgrade: impl FnOnce(Vec<(String, Value)>) -> Result<Option<Vec<(String, Value)>>, Problem>,
    moved: impl Fn(&[String]) -> Vec<String>,
) -> Result<Option<String>, ReadError> {
    let refused = |problem| ReadError::new(None, Path::default(), ReadProblem::Value(problem));
    let headed: Vec<Vec<String>> = headed
        .iter()
        .map(|place| place.iter().map(|&key| key.to_owned()).collect())
        .collect();
    let Some(root) = upgrade(parsed(text)?.root).map_err(refused)? else {
        return Ok(None);
    };
    let written = keep_comments_moved(text, &text::print(&root, &headed), moved);
    if !same_document(&Value::Struct(parsed(&written)?.root), &Value::Struct(root)) {
        return Err(refused(Problem::Invalid(
            "written in its layout now, the document would not read back the same".to_owned(),
        )));
    }
    Ok(Some(written))
}

/// Whether `a` and `b` are one document's values: tables of the same keys and values, their tables in
/// the same order; the numbers and texts beside them, which a writer puts first, in any order.
fn same_document(a: &Value, b: &Value) -> bool {
    let (Value::Struct(a), Value::Struct(b)) = (a, b) else {
        return match (a, b) {
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_document(a, b))
            }
            _ => a.same(b),
        };
    };
    fn tables(fields: &[(String, Value)]) -> impl Iterator<Item = &String> {
        fields
            .iter()
            .filter(|(_, value)| matches!(value, Value::Struct(_)))
            .map(|(key, _)| key)
    }
    let others: HashMap<&String, &Value> = b.iter().map(|(key, value)| (key, value)).collect();
    a.len() == b.len()
        && tables(a).eq(tables(b))
        && a.iter().all(|(key, value)| {
            others
                .get(key)
                .is_some_and(|other| same_document(value, other))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_document_has_its_tables_in_one_order() {
        let number = |key: &str| (key.to_owned(), Value::Int(1));
        let table = |key: &str| (key.to_owned(), Value::Struct(vec![number("x")]));
        let same = |a: Vec<_>, b: Vec<_>| same_document(&Value::Struct(a), &Value::Struct(b));
        let wall = vec![table("wall"), number("height"), table("gate")];
        assert!(same(
            wall.clone(),
            vec![number("height"), table("wall"), table("gate")]
        ));
        assert!(!same(
            wall.clone(),
            vec![number("height"), table("gate"), table("wall")]
        ));
        assert!(!same(wall.clone(), vec![table("wall"), table("gate")]));
        let other = ("height".to_owned(), Value::Int(2));
        assert!(!same(wall, vec![other, table("wall"), table("gate")]));
    }

    #[test]
    fn a_document_that_would_not_read_back_the_same_is_not_given() {
        // A text holds floats of 64 bits alone.
        let narrower = |_| Ok(Some(vec![("lamp".to_owned(), Value::F32(0.1))]));
        let error = upgrade_text("lamp = 0.1\n", &[], narrower, <[String]>::to_vec);
        let error = error.expect_err("lost").to_string();
        assert!(error.contains("would not read back the same"), "{error}");
    }
}
