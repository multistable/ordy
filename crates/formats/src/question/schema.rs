// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schemas of the answers of the questions: what the code states, and the texts that the repository commits.
//!
//! `cargo xtask gen` writes them beside the other schemas, and judges a
//! change to either as it judges theirs. No object of an answer is closed.

use serde_json::{Value, json};

use super::chain::CHAIN_VERSION;
use super::members::SET_VERSION;
use crate::profile::revision_schema;
use crate::record::{hop_schema, unresolved_schema};
use crate::{Edge, HopWord, PROGRAM};

/// The committed JSON Schema of `why`'s result, version 1, as its file holds it.
pub const CHAIN_SCHEMA: &str = include_str!("../../schemas/chain.v1.json");

/// The committed JSON Schema of `reach`'s, `dependents`' and `query`'s result, version 2, as its file holds it.
pub const SET_SCHEMA: &str = include_str!("../../schemas/set.v2.json");

/// The dialect that the schemas are written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a certainty: `certain` or `possible`.
fn certainty() -> Value {
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    json!({ "enum": edges })
}

/// Returns the schema of the producer, the program's name and its version one space apart.
fn producer() -> Value {
    json!({ "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") })
}

/// Returns the JSON Schema of `why`'s result, as the code states it.
#[must_use]
pub fn chain_schema() -> Value {
    let words: Vec<&str> = HopWord::ALL.iter().map(|word| word.name()).collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("chain.v{CHAIN_VERSION}"),
        "title": "Chain",
        "description": "What `why` returns: what wrote it, which state of the files it read, the canonical forms of the two sets asked and of the set avoided, the point, and the witness from the first set to the second where there is one. Version 1.",
        "type": "object",
        "properties": {
            "format_version": { "const": CHAIN_VERSION },
            "producer": producer(),
            "revision": { "$ref": "#/$defs/Revision" },
            "from": text(),
            "to": text(),
            "when": text(),
            "avoiding": text(),
            "witness": { "$ref": "#/$defs/Witness" },
            "unresolved": unresolved_schema()
        },
        "required": ["format_version", "producer", "revision", "from", "to", "when"],
        "$defs": {
            "Revision": revision_schema(),
            "Witness": {
                "description": "The witness: whether each of its hops shows a certain edge, its weakest hop word, its first and last nodes, and its hops in the route's order.",
                "type": "object",
                "properties": {
                    "certainty": certainty(),
                    "weakest": { "enum": words },
                    "start": text(),
                    "end": text(),
                    "hops": { "type": "array", "items": { "$ref": "#/$defs/Hop" } }
                },
                "required": ["certainty", "start", "end", "hops"]
            },
            "Hop": hop_schema()
        }
    })
}

/// Returns the schema of a list of members, each under `key` with its certainty. It holds the list to no number, since how many a list names is its producer's choice.
fn members(described: &str, key: &str) -> Value {
    json!({
        "description": described,
        "type": "object",
        "properties": {
            "count": { "type": "integer", "minimum": 0 },
            "total": { "type": "integer", "minimum": 0 },
            "certain": { "type": "integer", "minimum": 0 },
            "truncated": { "type": "boolean" },
            "members": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": { key: text(), "certainty": certainty() },
                    "required": [key, "certainty"]
                }
            }
        },
        "required": ["count", "total", "certain", "truncated", "members"]
    })
}

/// Returns the JSON Schema of `reach`'s and `dependents`' result, as the code states it.
#[must_use]
pub fn set_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("set.v{SET_VERSION}"),
        "title": "Set",
        "description": "What `reach`, `dependents` and `query` return: what wrote it, which state of the files it read, the canonical form of the set answered, the point of each call in it that gives none, and the set's files and external packages, each certain where the selector's lenient reading names it too, and possible where its strict reading alone does. Version 2.",
        "type": "object",
        "properties": {
            "format_version": { "const": SET_VERSION },
            "producer": producer(),
            "revision": { "$ref": "#/$defs/Revision" },
            "selector": text(),
            "when": text(),
            "files": members("The set's files, each by its path from the top: how many are named, how many there are, how many are certain, and the first of them in the order of their paths.", "path"),
            "packages": members("The set's external packages, each by its dotted name: how many are named, how many there are, how many are certain, and the first of them in the order of their names.", "name"),
            "unresolved": unresolved_schema()
        },
        "required": ["format_version", "producer", "revision", "selector", "when", "files", "packages"],
        "$defs": {
            "Revision": revision_schema()
        }
    })
}
