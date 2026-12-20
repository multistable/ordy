// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a decision's record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. No object of a decision's record is
//! closed, and what 9.4 of the page asks across fields is the reader's
//! alone.

use serde_json::{Value, json};

use crate::impact::RECORDED;
use crate::record::{base_schema, hop_schema};
use crate::{DECISION_VERSION, TestedBy, UnnarrowedBy};

/// The committed JSON Schema of a decision's record, version 1, as its file holds it.
pub const DECISION_SCHEMA: &str = include_str!("../../schemas/decision.v1.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a hop of a test's chain: a hop of a record, save
/// that a use that a recording shows, whose mechanism is `recorded`, holds
/// neither `line` nor `when`, and every other hop holds `when`.
fn hop() -> Value {
    let mut hop = hop_schema();
    if let Some(fields) = hop.as_object_mut() {
        fields.insert(
            "required".to_owned(),
            json!(["file", "imports", "edge", "mechanism"]),
        );
        fields.insert(
            "if".to_owned(),
            json!({ "properties": { "mechanism": { "const": RECORDED } } }),
        );
        fields.insert(
            "then".to_owned(),
            json!({ "not": { "anyOf": [{ "required": ["line"] }, { "required": ["when"] }] } }),
        );
        fields.insert("else".to_owned(), json!({ "required": ["when"] }));
    }
    hop
}

/// Returns the JSON Schema of a decision's record, version 1.
#[must_use]
pub fn decision_schema() -> Value {
    let tested: Vec<&str> = TestedBy::ALL.iter().map(|by| by.name()).collect();
    let unnarrowed: Vec<&str> = UnnarrowedBy::ALL.iter().map(|by| by.name()).collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("decision.v{DECISION_VERSION}"),
        "title": "Decision",
        "description": "What a run answers of one change: the change, the recording it was given, and the test files that the change owes, or every test with why. Version 1.",
        "type": "object",
        "properties": {
            "format_version": { "const": DECISION_VERSION },
            "producer": text(),
            "base": base_schema(),
            "commit": text(),
            "working": {
                "description": "Present where the head is the working tree's files over `commit`, which then names no head that the history holds; absent where the head is the commit itself.",
                "const": true
            },
            "changed": { "type": "array", "items": text() },
            "digests": {
                "description": "Where the head is the working tree: each path of `changed` at which the head's answer read bytes, through a link that the tree is read through, mapped to the SHA-256 of those bytes, as 64 hexadecimal digits in small letters.",
                "type": "object",
                "patternProperties": { "": { "type": "string", "pattern": "^[0-9a-f]{64}$" } }
            },
            "recording": {
                "description": "The recording given, where it reads, fresh or not: the name that its maker gives it, and the commit at which the suite ran, as it names it.",
                "type": "object",
                "properties": { "name": text(), "commit": text() },
                "required": ["name", "commit"]
            },
            "decision": { "enum": ["narrowed", "everything"] },
            "suite": {
                "description": "The test files that the decision chose among, each by its path; a test file that it does not hold is one that the decision says nothing of.",
                "type": "array",
                "items": text()
            },
            "tests": { "type": "array", "items": { "$ref": "#/$defs/Test" } },
            "grounds": { "type": "array", "items": { "$ref": "#/$defs/Ground" } },
            "at_least": {
                "description": "On a decision `everything`, the test files that the change owes at least, each as `tests` holds one.",
                "type": "array",
                "items": { "$ref": "#/$defs/Test" }
            }
        },
        "required": ["format_version", "producer", "base", "commit", "changed", "decision"],
        "$defs": {
            "Test": {
                "description": "A test file that the change owes, with why, and its chain where the record gives it.",
                "type": "object",
                "properties": {
                    "path": text(),
                    "by": { "enum": tested },
                    "says": text(),
                    "chain": { "type": "array", "items": { "$ref": "#/$defs/Hop" } }
                },
                "required": ["path", "by", "says"]
            },
            "Ground": {
                "description": "Why the decision could not be narrowed, and the paths that it is about where it is about paths.",
                "type": "object",
                "properties": {
                    "by": { "enum": unnarrowed },
                    "says": text(),
                    "paths": { "type": "array", "items": text() }
                },
                "required": ["by", "says"]
            },
            "Hop": hop()
        }
    })
}
