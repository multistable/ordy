// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a schema that the code states against the committed one, and names each change that a reader of the committed one could not read.
//!
//! [`breaks`] walks both schemas together from the root, and at each place,
//! named as a JSON Pointer from `#`, it finds the kinds that 3.3 of
//! `docs/spec/output.md` lists, as a schema spells them:
//!
//! - a name of `properties` or of `$defs` removed, which removes or renames
//!   a field, or a definition that a reader's types are made from;
//! - a name that `required` lists, no longer listed: a field that was
//!   always present made optional;
//! - a `type` that admits a type the committed one does not, or no `type`
//!   where one stood;
//! - an `enum` that drops a value, or no `enum` where one stood; and an
//!   `enum` that adds a value at a place of [`CLOSED`], a set that 3.4 of
//!   the page declares closed, while any other `enum` may grow, the names
//!   that `propertyNames` lists for a table's keys among them;
//! - a `const` changed or removed;
//! - a `minLength` lowered or removed, so that a text may be shorter;
//! - an alternative of `oneOf` or `anyOf` added, which widens what a reader
//!   may meet, and one of `allOf` removed, which loosens what a value must
//!   meet. The alternatives are paired across the two schemas in three
//!   passes: first those equal by their content; then those that one alone
//!   on each side shares what tells it from the others, the target of its
//!   `$ref`, else the `const`s of its properties, else the names it
//!   requires; then the rest so that the fewest breaks result, each pairing
//!   tried where few are left and the cheapest pair taken one at a time
//!   past them, the first in the lists' order winning a tie (`pairing.rs`). Each
//!   pair is judged as any schema is, and each alternative left over by its
//!   direction, so that an order changed is no break, nor is an alternative
//!   removed from a `oneOf` or `anyOf`, nor one added to an `allOf`;
//! - every other keyword, a `pattern` or a `$ref` among them, changed or
//!   removed, since what it admits cannot be compared in general.
//!
//! A name, a keyword or a value that is added is no break, and neither are
//! the words of `title`, `description`, `$comment` and `examples`, which
//! section 9 of the page leaves uncovered. The formats that a folder of
//! schemas publishes are judged by [`crate::published`].
//!
//! [`opened`] reads a schema by the same rule of what may grow: each `enum`
//! at a place that [`CLOSED`] does not list is left out of it, so that an
//! output that a later writer prints under the same version is judged
//! there by its `type` alone, as [`crate::released`] judges one against a
//! release's schemas. [`outside`] gives the words of a value added to a
//! closed set, in a schema and in an output alike.

use serde_json::{Map, Value};

use crate::output::pairing::pairing;

/// Each set of values that 3.4 of `docs/spec/output.md` declares closed, by
/// its words there, with each place of the committed schemas whose `enum`
/// lists it: a value added at one of these places is a break, and an
/// `enum` anywhere else may grow.
pub(crate) const CLOSED: &[(&str, &[&str])] = &[
    (
        "codes",
        &[
            "#/$defs/Error/properties/code",
            "#/$defs/Leaf/properties/errors/items/properties/code",
            "#/properties/codes/items/properties/name",
            "#/properties/reasons/items/properties/code",
        ],
    ),
    (
        "exit classes",
        &[
            "#/$defs/Leaf/properties/errors/items/properties/exit_class",
            "#/properties/codes/items/properties/exit_class",
            "#/properties/exit_classes/items/properties/number",
        ],
    ),
];

/// Returns whether 3.4 of `docs/spec/output.md` declares closed the set
/// that an `enum` at the place `at` lists: a place of [`CLOSED`]. An `enum`
/// anywhere else may grow.
fn closed(at: &str) -> bool {
    CLOSED.iter().any(|(_, places)| places.contains(&at))
}

/// Returns the clause that names `value`, admitted at the place `at`
/// outside a set that 3.4 of `docs/spec/output.md` declares closed: the
/// words of a schema that adds the value, and of an output that a release's
/// schema refuses for it.
#[must_use]
pub fn outside(at: &str, value: &Value) -> String {
    format!("`{at}` admits `{value}`, outside the closed set that the committed schema lists")
}

/// Returns `schema` as a reader of it reads what a later writer prints
/// under the same version: each `enum` at a place that 3.4 of
/// `docs/spec/output.md` does not declare closed, as the closed sets that
/// [`breaks`] holds list them, is left out, so that a value there is judged
/// by its type alone,
/// since such a set may grow; where the place states no `type`, it is given
/// the types that the values of its `enum` have, since a value of another
/// type is a field given another type. The places are named and walked as
/// [`breaks`] names and walks them: the names of `properties` and `$defs`,
/// `items`, `propertyNames`, and each alternative of `oneOf`, `anyOf` and
/// `allOf`.
#[must_use]
pub fn opened(schema: &Value) -> Value {
    let mut opened = schema.clone();
    open("#", &mut opened);
    opened
}

/// Leaves out of `schema`, at the place `at`, and of each schema beneath
/// it, an `enum` that may grow.
fn open(at: &str, schema: &mut Value) {
    let Value::Object(keywords) = schema else {
        return;
    };
    if !closed(at)
        && let Some(Value::Array(values)) = keywords.remove("enum")
        && !keywords.contains_key("type")
    {
        let mut kinds: Vec<&str> = values.iter().map(kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let kinds = match kinds.as_slice() {
            [one] => Value::from(*one),
            many => Value::from(many.to_vec()),
        };
        keywords.insert("type".to_owned(), kinds);
    }
    for (keyword, value) in keywords.iter_mut() {
        match keyword.as_str() {
            "properties" | "$defs" => {
                if let Value::Object(named) = value {
                    for (name, schema) in named.iter_mut() {
                        open(&format!("{at}/{keyword}/{}", step(name)), schema);
                    }
                }
            }
            "items" | "propertyNames" => open(&format!("{at}/{keyword}"), value),
            "oneOf" | "anyOf" | "allOf" => {
                if let Value::Array(alternatives) = value {
                    for (index, alternative) in alternatives.iter_mut().enumerate() {
                        open(&format!("{at}/{keyword}/{index}"), alternative);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Returns the type of JSON Schema that `value` has: `integer` for a whole
/// number, `number` for another.
fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(number) if number.is_i64() || number.is_u64() => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Returns each change from `committed` to `now` that a reader of `committed` could not read, as a clause that names its place; none when `now` only adds.
#[must_use]
pub fn breaks(committed: &Value, now: &Value) -> Vec<String> {
    let mut found = Vec::new();
    judge("#", committed, now, &mut found);
    found
}

/// Puts in `found` each break from the schema `was` to `now` at the place `at`.
fn judge(at: &str, was: &Value, now: &Value, found: &mut Vec<String>) {
    let (Value::Object(was), Value::Object(now)) = (was, now) else {
        if was != now {
            found.push(format!(
                "`{at}` is not the schema that the committed file states"
            ));
        }
        return;
    };
    for (keyword, stated) in was {
        let kept = now.get(keyword);
        match keyword.as_str() {
            "title" | "description" | "$comment" | "examples" => {}
            "properties" | "$defs" => named(at, keyword, stated, kept, found),
            "required" => required(at, stated, kept, found),
            "type" => typed(at, stated, kept, found),
            "enum" => listed(at, stated, kept, found),
            "const" if kept != Some(stated) => {
                found.push(format!("`{at}` is no longer the constant `{stated}`"));
            }
            "minLength" => least(at, stated, kept, found),
            "items" | "propertyNames" => match kept {
                Some(kept) => judge(&format!("{at}/{keyword}"), stated, kept, found),
                None => found.push(format!("the `{keyword}` of `{at}` is removed")),
            },
            "oneOf" | "anyOf" | "allOf" => alternatives(at, keyword, stated, kept, found),
            _ => other(at, keyword, stated, kept, found),
        }
    }
}

/// Puts in `found` a keyword that `now` no longer states, or states otherwise.
fn other(at: &str, keyword: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    match kept {
        None => found.push(format!("the `{keyword}` of `{at}` is removed")),
        Some(kept) if kept != stated => {
            found.push(format!("the `{keyword}` of `{at}` is changed"));
        }
        Some(_) => {}
    }
}

/// Returns `name` as one step of a JSON Pointer, with `~` and `/` escaped.
fn step(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

/// Puts in `found` each name of `properties` or `$defs` that is removed, and the breaks of each name that is kept.
fn named(at: &str, keyword: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Object(stated) = stated else {
        return other(at, keyword, stated, kept, found);
    };
    let empty = Map::new();
    let kept = kept.and_then(Value::as_object).unwrap_or(&empty);
    let what = if keyword == "$defs" {
        "definition"
    } else {
        "property"
    };
    for (name, schema) in stated {
        match kept.get(name) {
            Some(now) => judge(
                &format!("{at}/{keyword}/{}", step(name)),
                schema,
                now,
                found,
            ),
            None => found.push(format!("the {what} `{name}` of `{at}` is removed")),
        }
    }
}

/// Puts in `found` each name that `required` listed and lists no longer.
fn required(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Array(stated) = stated else {
        return other(at, "required", stated, kept, found);
    };
    let kept: &[Value] = kept.and_then(Value::as_array).map_or(&[], Vec::as_slice);
    for name in stated {
        if !kept.contains(name) {
            let name = name
                .as_str()
                .map_or_else(|| name.to_string(), str::to_owned);
            found.push(format!("`{at}` no longer requires `{name}`"));
        }
    }
}

/// Returns the types that a `type` names, or none when it is neither a name nor a list of names.
fn types(value: &Value) -> Option<Vec<&str>> {
    match value {
        Value::String(name) => Some(vec![name.as_str()]),
        Value::Array(names) => names.iter().map(Value::as_str).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
    }
}

/// Puts in `found` each type that `now` admits and the committed `type` does not.
fn typed(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Some(was) = types(stated) else {
        return other(at, "type", stated, kept, found);
    };
    let Some(kept) = kept else {
        return found.push(format!("`{at}` no longer states its type"));
    };
    let Some(now) = types(kept) else {
        return other(at, "type", stated, Some(kept), found);
    };
    for name in now {
        let admitted = was.contains(&name) || (name == "integer" && was.contains(&"number"));
        if !admitted {
            found.push(format!(
                "the type of `{at}` admits `{name}`, which the committed schema does not"
            ));
        }
    }
}

/// Puts in `found` each value that an `enum` drops, and each that it adds at a place of [`CLOSED`].
fn listed(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Array(was) = stated else {
        return other(at, "enum", stated, kept, found);
    };
    let Some(kept) = kept else {
        return found.push(format!("`{at}` no longer lists the values that it admits"));
    };
    let Value::Array(now) = kept else {
        return other(at, "enum", stated, Some(kept), found);
    };
    for value in was.iter().filter(|value| !now.contains(value)) {
        found.push(format!("`{at}` no longer admits `{value}`"));
    }
    for value in now
        .iter()
        .filter(|value| closed(at) && !was.contains(value))
    {
        found.push(outside(at, value));
    }
}

/// Puts in `found` a `minLength` that `now` lowers or no longer states.
fn least(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Some(was) = stated.as_u64() else {
        return other(at, "minLength", stated, kept, found);
    };
    match kept.map(Value::as_u64) {
        None => found.push(format!("`{at}` no longer states its least length, {was}")),
        Some(Some(now)) if now < was => found.push(format!(
            "the least length of `{at}` is {now}, below the committed {was}"
        )),
        Some(Some(_)) => {}
        Some(None) => other(at, "minLength", stated, kept, found),
    }
}

/// Puts in `found` the breaks of each pair of alternatives, and each that a
/// reader could not read left over: one added to a `oneOf` or an `anyOf`,
/// one removed from an `allOf`.
fn alternatives(
    at: &str,
    keyword: &str,
    stated: &Value,
    kept: Option<&Value>,
    found: &mut Vec<String>,
) {
    let (Value::Array(was), Some(Value::Array(now))) = (stated, kept) else {
        return other(at, keyword, stated, kept, found);
    };
    let picks = pairing(keyword, was, now);
    for (index, (alternative, pick)) in was.iter().zip(&picks).enumerate() {
        match pick.and_then(|new| now.get(new)) {
            Some(paired) => judge(
                &format!("{at}/{keyword}/{index}"),
                alternative,
                paired,
                found,
            ),
            None if keyword == "allOf" => found.push(format!(
                "`{at}` no longer holds the alternative `{alternative}` under `allOf`"
            )),
            None => {}
        }
    }
    if keyword != "allOf" {
        for (new, alternative) in now.iter().enumerate() {
            if !picks.contains(&Some(new)) {
                found.push(format!(
                    "`{at}` holds the alternative `{alternative}` under `{keyword}`, which the committed schema does not"
                ));
            }
        }
    }
}
