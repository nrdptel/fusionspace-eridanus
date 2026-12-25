//! The check that a document's JSON holds an object wherever the schema wants one.
//!
//! The text is walked beside the places where the document, written back, holds objects, and nothing
//! of it is kept. A design's stored flights can be millions of numbers, and a packed file of a few
//! kilobytes can hold as many, so a [`Value`] of the whole would ask for hundreds of megabytes.

use std::fmt;

use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::{FormatError, OwnStep, path_text, under};

/// Refuses a document whose JSON, `read`, holds an array where `document`, written back, holds an
/// object.
///
/// serde reads a struct, or a variant of an enum tagged inside its object, from an array of its
/// fields in order (`"provenance": ["FusionSpace HPR", "0.2.1"]`), and a struct whose fields all have
/// defaults from `[]`. The schema wants an object there, so the reader refuses it too: every
/// object HPR Sim writes is one in the text it reads.
///
/// # Errors
///
/// [`FormatError::Invalid`] naming the first such place, as a path such as
/// `rocket.stages[0].components[2].motor_mount`.
pub(crate) fn no_array_for_one<'de, D>(
    read: D,
    document: &impl Serialize,
) -> Result<(), FormatError>
where
    D: Deserializer<'de>,
{
    let invalid = |error: &dyn fmt::Display| FormatError::Invalid(error.to_string());
    let text = serde_json::to_string(document).map_err(|error| invalid(&error))?;
    let written = objects(&text).map_err(|error| invalid(&error))?;
    let found = Beside(&written)
        .deserialize(read)
        .map_err(|error| invalid(&error))?;
    let Some(mut path) = found else {
        return Ok(());
    };
    path.reverse();
    let path: Vec<_> = path.iter().map(OwnStep::borrowed).collect();
    Err(FormatError::Invalid(format!(
        "{} is an array, where the schema has an object",
        path_text(&path)
    )))
}

/// The objects of the JSON `text`, and what holds them: every other value is `null`, or isn't there.
fn objects(text: &str) -> Result<Value, serde_json::Error> {
    let mut reader = serde_json::Deserializer::from_str(text);
    let found = Objects.deserialize(&mut reader)?;
    reader.end()?;
    Ok(found)
}

/// The visitor's methods for the values that hold no others, all giving `$none`.
macro_rules! no_object {
    ($none:expr) => {
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("any valid JSON value")
        }

        fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
            Ok($none)
        }

        fn visit_bool<E: Error>(self, _: bool) -> Result<Self::Value, E> {
            Ok($none)
        }

        fn visit_i64<E: Error>(self, _: i64) -> Result<Self::Value, E> {
            Ok($none)
        }

        fn visit_u64<E: Error>(self, _: u64) -> Result<Self::Value, E> {
            Ok($none)
        }

        fn visit_f64<E: Error>(self, _: f64) -> Result<Self::Value, E> {
            Ok($none)
        }

        fn visit_str<E: Error>(self, _: &str) -> Result<Self::Value, E> {
            Ok($none)
        }
    };
}

/// Reads one value for [`objects`].
struct Objects;

impl<'de> DeserializeSeed<'de> for Objects {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, reader: D) -> Result<Value, D::Error> {
        reader.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Objects {
    type Value = Value;

    no_object!(Value::Null);

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut kept = Vec::new();
        // The items since the last that holds an object: given a place only once another does.
        let mut without = 0;
        while let Some(item) = items.next_element_seed(Objects)? {
            if item.is_null() {
                without += 1;
            } else {
                kept.resize(kept.len() + std::mem::take(&mut without), Value::Null);
                kept.push(item);
            }
        }
        Ok(if kept.is_empty() {
            Value::Null
        } else {
            Value::Array(kept)
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut kept = Map::new();
        while let Some(key) = entries.next_key::<String>()? {
            let value = entries.next_value_seed(Objects)?;
            if !value.is_null() {
                kept.insert(key, value);
            }
        }
        Ok(Value::Object(kept))
    }
}

/// Reads one value beside what the document written back holds in its place, giving the path, last
/// step first, to the first array found where that is an object. Only keys and items both hold are
/// followed.
struct Beside<'a>(&'a Value);

impl<'de> DeserializeSeed<'de> for Beside<'_> {
    type Value = Option<Vec<OwnStep>>;

    fn deserialize<D: Deserializer<'de>>(self, reader: D) -> Result<Self::Value, D::Error> {
        reader.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Beside<'_> {
    type Value = Option<Vec<OwnStep>>;

    no_object!(None);

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self::Value, A::Error> {
        let mut found = self.0.is_object().then(Vec::new);
        let written = self.0.as_array().map(Vec::as_slice).unwrap_or_default();
        for (index, written) in written.iter().enumerate() {
            if found.is_some() {
                break;
            }
            let Some(inside) = items.next_element_seed(Beside(written))? else {
                break;
            };
            found = under(inside, || OwnStep::Index(index));
        }
        while items.next_element::<IgnoredAny>()?.is_some() {}
        Ok(found)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
        let mut found = None;
        while let Some(key) = entries.next_key::<String>()? {
            match self.0.get(&key) {
                Some(written) if found.is_none() => {
                    let inside = entries.next_value_seed(Beside(written))?;
                    found = under(inside, || OwnStep::Key(key.clone()));
                }
                _ => {
                    entries.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What is kept of a document to check another's shape by: its objects, and nothing of a long
    /// list of numbers or of lists, however long.
    #[test]
    fn only_objects_are_kept() {
        let rows = json!({"rows": vec![vec![0.5; 9]; 1_000], "name": "a", "at": null});
        assert_eq!(objects(&rows.to_string()).unwrap(), json!({}));
        assert_eq!(
            objects(r#"[1, [2, {"a": {"b": [0]}}, 3], {"c": 4}, 5, []]"#).unwrap(),
            json!([null, [null, {"a": {}}], {}])
        );
        assert_eq!(objects("[[], [[]], 7]").unwrap(), json!(null));
        assert!(objects("[1] 2").is_err());
    }

    /// The first array in an object's place is named by its path, in the order of the text; an array
    /// for an array, an object for an object, and a key or an item only one of the two holds pass.
    #[test]
    fn the_first_array_for_an_object_is_named() {
        let document = json!({"a": [1, {"b": {}}], "c": {}, "d": [[2]]});
        let checked = |read: serde_json::Value| {
            no_array_for_one(&read, &document).map_err(|error| error.to_string())
        };
        assert_eq!(checked(document.clone()), Ok(()));
        assert_eq!(
            checked(json!({"a": [[], {}, []], "d": [], "e": []})),
            Ok(())
        );
        for (read, path) in [
            (json!([]), "the document"),
            (json!({"a": [1, []], "c": []}), "a[1]"),
            (json!({"a": [1, {"b": [3]}], "c": []}), "a[1].b"),
            (json!({"a": [1, {"b": {}}], "c": [{}]}), "c"),
        ] {
            assert_eq!(
                checked(read),
                Err(format!(
                    "not a valid HPR design 0.2: {path} is an array, where the schema has an object"
                ))
            );
        }
    }
}
