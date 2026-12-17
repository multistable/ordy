// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of `rules migrate`'s result: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a change
//! to it as it judges theirs. No object of it is closed.

use serde_json::{Value, json};

use super::result::{MIGRATION_VERSION, NotWrittenCause};
use crate::PROGRAM;
use crate::record::shown_schema;

/// The committed JSON Schema of `rules migrate`'s result, version 0, as its file holds it.
pub const MIGRATION_SCHEMA: &str = include_str!("../../schemas/migration.v0.json");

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

/// Returns the schema of a file that a migration wrote.
fn written() -> Value {
    json!({
        "description": "A file that the migration wrote: its path from the top, whether it was `created` or `appended` to the configuration at the top, and how many units, rules, exceptions and accepts it declares.",
        "type": "object",
        "properties": {
            "file": text(),
            "how": { "enum": ["created", "appended"] },
            "units": count(),
            "rules": count(),
            "exceptions": count(),
            "accepts": count()
        },
        "required": ["file", "how", "units", "rules", "exceptions", "accepts"]
    })
}

/// Returns the schema of what a contract became.
fn contract() -> Value {
    json!({
        "description": "What a contract became: its id, its type, whether it is `migrated`, with the ids of the rules that keep its verdict and each file that declares one of them, or `not_migrated`, with why.",
        "type": "object",
        "properties": {
            "id": text(),
            "type": { "type": "string" },
            "state": { "enum": ["migrated", "not_migrated"] },
            "why": text(),
            "rules": { "type": "array", "items": text() },
            "files": { "type": "array", "items": text() }
        },
        "required": ["id", "type", "state", "rules", "files"]
    })
}

/// Returns the schema of what a migration did not write as it stood.
fn left() -> Value {
    json!({
        "description": "What the migration did not write as it stood: its cause, the contract's id, what it is, as the contract file writes it, the module that it is of, where the file writes a pattern and one module is meant, and the line of the contract file that says it, where one does.",
        "type": "object",
        "properties": {
            "cause": { "enum": NotWrittenCause::ALL.map(NotWrittenCause::name) },
            "contract": { "type": "string" },
            "what": { "type": "string" },
            "module": text(),
            "line": { "type": "integer", "minimum": 1 }
        },
        "required": ["cause", "contract", "what"]
    })
}

/// Returns the JSON Schema of `rules migrate`'s result, as the code states it.
#[must_use]
pub fn migration_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("migration.v{MIGRATION_VERSION}"),
        "title": "Migration",
        "description": "What `rules migrate` returns: what wrote it, the contract file read, the universe and the point that the rules judge by, each file written, what each contract became, those not migrated first, how the ignored imports were written, how much was left for each cause, and what was not written as it stood. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": MIGRATION_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "file": text(),
            "universe": { "type": "string" },
            "when": text(),
            "written": shown_schema("files", &written()),
            "contracts": shown_schema("contracts", &contract()),
            "ignores": {
                "description": "How the ignored imports were written: how many there are, how many exceptions and how many accepts were written of them, how many wrote nothing, and how many of the exceptions and accepts stand at the top.",
                "type": "object",
                "properties": {
                    "total": count(),
                    "exceptions": count(),
                    "accepts": count(),
                    "dropped": count(),
                    "in_root": count()
                },
                "required": ["total", "exceptions", "accepts", "dropped", "in_root"]
            },
            "causes": {
                "description": "How many entries `left` counts for each cause, of the causes that one was left for.",
                "type": "object",
                "propertyNames": { "enum": NotWrittenCause::ALL.map(NotWrittenCause::name) },
                "additionalProperties": { "type": "integer", "minimum": 1 }
            },
            "left": shown_schema("left", &left())
        },
        "required": ["format_version", "producer", "file", "universe", "when", "written", "contracts", "ignores", "causes", "left"]
    })
}
