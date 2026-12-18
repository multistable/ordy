// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `init`, and its value as a line carries it.

use serde_json::{Map, Value, json};

use crate::Shown;
use crate::record::shown_value;

/// The version of the format of `init`'s result.
pub const DRAFT_VERSION: u32 = 0;

/// What `init` returns: the configuration that it wrote, and the units that it declares, each rule of which was kept when it was judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// What wrote it: the program's name and its version.
    pub producer: String,
    /// The configuration written, by its path from the top; nothing where the draft has no unit, and nothing is written.
    pub file: Option<String>,
    /// How many entries the `reads` of every unit hold together.
    pub reads: usize,
    /// How many entries the `publishes` of every unit hold together.
    pub publishes: usize,
    /// The units, in the order of their names.
    pub units: Shown<DraftedUnit>,
}

/// A unit that a draft declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftedUnit {
    /// Its name.
    pub name: String,
    /// Its `match`, as the configuration writes it.
    pub matched: String,
    /// How many entries its `reads` holds.
    pub reads: usize,
    /// How many entries its `publishes` holds.
    pub publishes: usize,
}

impl Draft {
    /// Returns the result as a line carries it.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(DRAFT_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        if let Some(file) = &self.file {
            fields.insert("file".to_owned(), json!(file));
        }
        let grants = json!({ "reads": self.reads, "publishes": self.publishes });
        fields.insert("grants".to_owned(), grants);
        let units = shown_value(&self.units, "units", DraftedUnit::value);
        fields.insert("units".to_owned(), units);
        fields.insert("held".to_owned(), json!(true));
        Value::Object(fields)
    }
}

impl DraftedUnit {
    /// Returns the unit as a line carries it.
    fn value(&self) -> Value {
        json!({
            "name": self.name,
            "match": self.matched,
            "reads": self.reads,
            "publishes": self.publishes,
        })
    }
}
