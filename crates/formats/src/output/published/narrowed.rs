// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges the schema of a file that a person writes against the committed one, and names each change by which a file that met the committed one may no longer meet it.
//!
//! What breaks a file that ordy reads is the reverse of what breaks a
//! reader of what ordy prints, which [`crate::breaks`] judges: a key taken
//! no more, not a key added, and a value refused, not one admitted. So
//! [`narrowed`] walks the same schemas the other way, and finds, at each
//! place, named as a JSON Pointer from `#`:
//!
//! - a name of `properties` removed, where the new table does not leave
//!   itself open to it;
//! - a name added to `required`;
//! - a value of an `enum`, or a `type`, taken no more;
//! - a `minLength`, a `minItems` or a `minimum` raised, or a `maximum`
//!   lowered;
//! - where the type is another, that alone, and nothing of what stood under
//!   it;
//! - an alternative of `anyOf`, or a schema that gains other shapes beside
//!   its own, that no alternative admits any more: it is told against the
//!   one of its own type that refuses the least of it, so that a table that
//!   may be a list too, or a flag, is held by the alternative that is a
//!   table;
//! - every other keyword but the words, a `pattern` among them, added or
//!   changed, since what it admits cannot be compared in general.
//!
//! A keyword removed admits more, and is no break. A schema is one of these
//! where [`written`] says so: its top refuses a name that it does not list,
//! which no schema of an output does, since a reader of one ignores a field
//! that it does not know.

use serde_json::{Map, Value};

/// Returns whether `schema` is that of a file that a person writes: its top admits no name but those that it lists.
pub(crate) fn written(schema: &Value) -> bool {
    schema.get("additionalProperties") == Some(&Value::Bool(false))
}

/// Returns each change from `committed` to `now` by which a file that met `committed` may no longer meet `now`, as a clause that names its place; none where `now` admits each file that `committed` does.
pub(crate) fn narrowed(committed: &Value, now: &Value) -> Vec<String> {
    narrowed_at("#", committed, now)
}

/// Returns each narrowing from the schema `was` to `now` at the place `at`.
fn narrowed_at(at: &str, was: &Value, now: &Value) -> Vec<String> {
    let (Value::Object(old), Value::Object(new)) = (was, now) else {
        let changed = format!("`{at}` is not the schema that the committed file states");
        return if was == now {
            Vec::new()
        } else {
            vec![changed]
        };
    };
    if let (Some(Value::Array(alternatives)), None) = (old.get("anyOf"), new.get("anyOf")) {
        let each = alternatives.iter();
        return each.flat_map(|was| narrowed_at(at, was, now)).collect();
    }
    if apart(was, now) {
        return refused(at, old.get("type"), new.get("type"));
    }
    let mut found = taken(at, old, new);
    for (keyword, stated) in new {
        match (keyword.as_str(), old.get(keyword)) {
            ("title" | "description" | "$comment" | "examples" | "properties", _) => {}
            ("anyOf", _) => found.extend(alternatives(at, was, stated)),
            ("items", Some(kept)) => {
                found.extend(narrowed_at(&format!("{at}/items"), kept, stated));
            }
            ("additionalProperties", Some(kept)) if kept.is_object() && stated.is_object() => {
                found.extend(narrowed_at(&format!("{at}/{keyword}"), kept, stated));
            }
            ("required", kept) => {
                let kept = kept.map_or(&[][..], values);
                let more = values(stated).iter().filter(|name| !kept.contains(name));
                found.extend(more.map(|name| format!("`{at}` requires {}", told(name))));
            }
            ("enum" | "type", Some(kept)) => {
                found.extend(refused(at, Some(kept), Some(stated)));
            }
            ("minLength" | "minItems" | "minimum", Some(kept))
                if stated.as_f64() <= kept.as_f64() => {}
            ("maximum", Some(kept)) if stated.as_f64() >= kept.as_f64() => {}
            (_, Some(kept)) if kept == stated => {}
            (_, Some(_)) => found.push(format!("the `{keyword}` of `{at}` is changed")),
            (_, None) => found.push(format!("the `{keyword}` of `{at}` is added")),
        }
    }
    found
}

/// Returns whether `was` and `now` each state a type, and no value is of both.
fn apart(was: &Value, now: &Value) -> bool {
    match (was.get("type"), now.get("type")) {
        (Some(was), Some(now)) => !values(was).iter().any(|name| admits(values(now), name)),
        (None, _) | (_, None) => false,
    }
}

/// Returns each value of `was`, an `enum` or a `type`, that `now` takes no more, at the place `at`; none where either is not stated.
fn refused(at: &str, was: Option<&Value>, now: Option<&Value>) -> Vec<String> {
    let (Some(was), Some(now)) = (was, now) else {
        return Vec::new();
    };
    let gone = values(was)
        .iter()
        .filter(|value| !admits(values(now), value));
    gone.map(|value| format!("`{at}` no longer takes {}", told(value)))
        .collect()
}

/// Returns each name of `properties` of `was` that `now` neither lists nor leaves its table open to, at the place `at`, and what is narrowed of each that it lists.
fn taken(at: &str, was: &Map<String, Value>, now: &Map<String, Value>) -> Vec<String> {
    let open = matches!(
        now.get("additionalProperties"),
        None | Some(Value::Bool(true))
    );
    let listed = |schema: &Map<String, Value>| match schema.get("properties") {
        Some(Value::Object(names)) => names.clone(),
        _ => Map::new(),
    };
    let names = listed(now);
    listed(was)
        .iter()
        .flat_map(|(name, schema)| match names.get(name) {
            Some(now) => narrowed_at(&format!("{at}/properties/{name}"), schema, now),
            None if open => Vec::new(),
            None => vec![format!("`{at}` no longer takes the key `{name}`")],
        })
        .collect()
}

/// Returns what of each alternative of `was`, or of `was` itself where it has none, no alternative of `now` admits: what the one that refuses the least of it refuses, the first of those that refuse as little, among those of its type, or among them all where none is.
fn alternatives(at: &str, was: &Value, now: &Value) -> Vec<String> {
    let itself = std::slice::from_ref(was);
    let old = was.get("anyOf").map_or(itself, values);
    old.iter()
        .flat_map(|was| {
            let alike: Vec<&Value> = values(now).iter().filter(|now| !apart(was, now)).collect();
            let held = if alike.is_empty() {
                values(now).iter().collect()
            } else {
                alike
            };
            let each = held.into_iter().map(|now| narrowed_at(at, was, now));
            each.min_by_key(Vec::len).unwrap_or_default()
        })
        .collect()
}

/// Returns the values of `stated`, a list or one value.
fn values(stated: &Value) -> &[Value] {
    match stated {
        Value::Array(values) => values,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => {
            std::slice::from_ref(stated)
        }
    }
}

/// Returns whether `now`, the values of an `enum` or the names of a `type`, admits `value`: a whole number is a number.
fn admits(now: &[Value], value: &Value) -> bool {
    now.contains(value) || (value == "integer" && now.iter().any(|name| name == "number"))
}

/// Returns `value` in backticks, a text without its quotes.
fn told(value: &Value) -> String {
    let text = value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned);
    format!("`{text}`")
}
