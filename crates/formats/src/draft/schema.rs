// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of `init`'s result: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a change
//! to it as it judges theirs. No object of it is closed.

use serde_json::{Value, json};

use super::result::DRAFT_VERSION;
use crate::PROGRAM;
use crate::record::shown_schema;

/// The committed JSON Schema of `init`'s result, version 0, as its file holds it.
pub const DRAFT_SCHEMA: &str = include_str!("../../schemas/draft.v0.json");

/// The dialect that the schemas are written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a count.
fn count() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// Returns the schema of a unit that a draft declares.
fn unit() -> Value {
    json!({
        "description": "A unit that the draft declares: its name, its `match`, and how many entries its `reads` and its `publishes` hold.",
        "type": "object",
        "properties": {
            "name": text(),
            "match": text(),
            "reads": count(),
            "publishes": count()
        },
        "required": ["name", "match", "reads", "publishes"]
    })
}

/// Returns the JSON Schema of `init`'s result, as the code states it.
#[must_use]
pub fn draft_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("draft.v{DRAFT_VERSION}"),
        "title": "Draft",
        "description": "What `init` returns: what wrote it, the configuration written, where the draft has a unit, how many grants its units hold, its units, and that each of their rules was kept when it was judged. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": DRAFT_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "file": text(),
            "grants": {
                "description": "How many entries the `reads`, and the `publishes`, of every unit hold together.",
                "type": "object",
                "properties": { "reads": count(), "publishes": count() },
                "required": ["reads", "publishes"]
            },
            "units": shown_schema("units", &unit()),
            "held": {
                "description": "That a check of the tree kept every drafted rule before anything was written; a draft that does not hold is refused.",
                "const": true
            }
        },
        "required": ["format_version", "producer", "grants", "units", "held"]
    })
}
