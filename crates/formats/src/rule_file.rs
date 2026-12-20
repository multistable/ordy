// SPDX-License-Identifier: MIT OR Apache-2.0
//! The published schema of a rule file, the `ordy.toml` that a person writes: each of its tables with its keys, closed, and what each key holds (section 10 of `docs/spec/documents.md`).
//!
//! A rule file is read by the program and written by a person, so its schema
//! states what the program takes, where the schema of a line states what the
//! program gives: each table is closed, since an unknown key is refused, and
//! a later version that takes more breaks no file. The crate that reads the
//! keys gives them as a [`RuleFile`], and no key is named here.

use serde_json::{Map, Value, json};

use crate::Generated;
use crate::output::DIALECT;

/// The committed JSON Schema of a configuration at the top, version 1, as its file holds it.
pub const CONFIGURATION_SCHEMA: &str = include_str!("../schemas/configuration.v1.json");

/// The committed JSON Schema of a local file, version 1, as its file holds it.
pub const LOCAL_FILE_SCHEMA: &str = include_str!("../schemas/local-file.v1.json");

/// Holds a rule file as its schema states it.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleFile {
    /// Its name, which its schema's file and `$id` carry, as `configuration`.
    pub name: &'static str,
    /// The version of its format.
    pub version: i64,
    /// What it is, as a title.
    pub title: &'static str,
    /// What it is, in a sentence.
    pub says: String,
    /// The keys of its top, in their order.
    pub keys: Vec<RuleKey>,
}

/// Holds one key of a table of a rule file.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleKey {
    /// The key.
    pub name: &'static str,
    /// Whether the table must hold it.
    pub required: bool,
    /// Its meaning.
    pub says: &'static str,
    /// What it holds.
    pub holds: RuleValue,
}

/// Names what a key of a rule file holds.
#[derive(Clone, Debug, PartialEq)]
pub enum RuleValue {
    /// A boolean.
    Flag,
    /// One of these whole numbers.
    Whole(Vec<i64>),
    /// A whole number, this or more.
    From(i64),
    /// A number from 0 to this.
    Share(f64),
    /// A text, which is not empty.
    Text,
    /// A text of the form that the regular expression gives, and none of these.
    Formed(String, Vec<&'static str>),
    /// One of these texts.
    OneOf(Vec<&'static str>),
    /// A list of this, which may be empty.
    List(Box<RuleValue>),
    /// A list of this, one item at least.
    SomeOf(Box<RuleValue>),
    /// A table of these keys.
    Table(Vec<RuleKey>),
    /// A table of tables of these keys, each under a name of the form that
    /// the regular expression gives.
    Named(String, Vec<RuleKey>),
    /// Any of these.
    AnyOf(Vec<RuleValue>),
}

impl RuleFile {
    /// Returns the name of the file's format, its schema's `$id`, as `configuration.v1`.
    #[must_use]
    pub fn format(&self) -> String {
        format!("{}.v{}", self.name, self.version)
    }

    /// Returns the JSON Schema of the file.
    #[must_use]
    pub fn schema(&self) -> Value {
        let mut schema = Map::new();
        schema.insert("$schema".to_owned(), json!(DIALECT));
        schema.insert("$id".to_owned(), json!(self.format()));
        schema.insert("title".to_owned(), json!(self.title));
        schema.insert("description".to_owned(), json!(self.says));
        schema.extend(table(&self.keys));
        Value::Object(schema)
    }

    /// Returns the file that the repository commits for it, from the crate's folder: its schema, as `cargo xtask gen` writes it.
    #[must_use]
    pub fn generated(&self) -> Generated {
        let schema = self.schema();
        Generated {
            path: format!("schemas/{}.json", self.format()),
            text: format!("{schema:#}\n"),
            schema: Some(schema),
        }
    }
}

/// Returns the schema of a table of `keys`, and of no other.
fn table(keys: &[RuleKey]) -> Map<String, Value> {
    let properties: Map<String, Value> = keys
        .iter()
        .map(|key| {
            let mut schema = Map::new();
            schema.insert("description".to_owned(), json!(key.says));
            schema.extend(holds(&key.holds));
            (key.name.to_owned(), Value::Object(schema))
        })
        .collect();
    let required: Vec<&str> = keys
        .iter()
        .filter(|key| key.required)
        .map(|key| key.name)
        .collect();
    let mut schema = keywords(json!({ "type": "object", "properties": properties }));
    if !required.is_empty() {
        schema.insert("required".to_owned(), json!(required));
    }
    schema.insert("additionalProperties".to_owned(), json!(false));
    schema
}

/// Returns the schema of `value`.
fn holds(value: &RuleValue) -> Map<String, Value> {
    keywords(match value {
        RuleValue::Flag => json!({ "type": "boolean" }),
        RuleValue::Whole(numbers) => json!({ "type": "integer", "enum": numbers }),
        RuleValue::From(least) => json!({ "type": "integer", "minimum": least }),
        RuleValue::Share(most) => json!({ "type": "number", "minimum": 0, "maximum": most }),
        RuleValue::Text => json!({ "type": "string", "minLength": 1 }),
        RuleValue::Formed(form, none) if none.is_empty() => {
            json!({ "type": "string", "pattern": form })
        }
        RuleValue::Formed(form, none) => {
            json!({ "type": "string", "pattern": form, "not": { "enum": none } })
        }
        RuleValue::OneOf(texts) => json!({ "enum": texts }),
        RuleValue::List(item) => json!({ "type": "array", "items": holds(item) }),
        RuleValue::SomeOf(item) => {
            json!({ "type": "array", "items": holds(item), "minItems": 1 })
        }
        RuleValue::Table(keys) => Value::Object(table(keys)),
        RuleValue::Named(form, keys) => json!({
            "type": "object",
            "propertyNames": { "pattern": form },
            "additionalProperties": table(keys)
        }),
        RuleValue::AnyOf(values) => {
            let values: Vec<Map<String, Value>> = values.iter().map(holds).collect();
            json!({ "anyOf": values })
        }
    })
}

/// Returns the keywords of `schema`, an object.
fn keywords(schema: Value) -> Map<String, Value> {
    match schema {
        Value::Object(keywords) => keywords,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}
