// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of `impact`'s result: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. No object of a result is closed.

use serde_json::{Value, json};

use super::result::{EVERYTHING, IMPACT_VERSION, NARROWED};
use crate::record::{base_schema, hop_schema, shown_schema};
use crate::{Edge, PROGRAM, TestedBy, UnnarrowedBy};

/// The committed JSON Schema of `impact`'s result, version 1, as its file holds it.
pub const IMPACT_SCHEMA: &str = include_str!("../../schemas/impact.v1.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a whole number that is not negative.
fn whole() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// The words of the grounds that a result gives, in the order of the page.
const GROUNDS: [UnnarrowedBy; 6] = [
    UnnarrowedBy::Input,
    UnnarrowedBy::Unparsed,
    UnnarrowedBy::Unread,
    UnnarrowedBy::Recorded,
    UnnarrowedBy::Ceiling,
    UnnarrowedBy::Unrecorded,
];

/// Returns the schema of a ground.
fn ground() -> Value {
    json!({
        "description": "A ground on which the decision is everything: its word, a sentence for a person, what would remove it, and the files that it is about, where it is about files.",
        "type": "object",
        "properties": {
            "by": { "enum": GROUNDS.map(UnnarrowedBy::name) },
            "says": text(),
            "fix": text(),
            "paths": shown_schema("paths", &text())
        },
        "required": ["by", "says", "fix"]
    })
}

/// Returns the schema of a test that the change owes.
fn test() -> Value {
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    json!({
        "description": "A test that the change owes: its path, whether the change touches it, it reaches a path by a chain, of a graph's edges or with a use that a recording shows, the recording read does not name it, or an entry of the repository's policy owes it, and the same in a sentence. A test that is reached or recorded holds whether each hop of its chain is certain, the path that the chain ends at and how many hops it has, and, where it was asked about, the chain.",
        "type": "object",
        "properties": {
            "path": text(),
            "by": { "enum": [TestedBy::Changed.name(), TestedBy::Reached.name(), TestedBy::Recorded.name(), TestedBy::Unrecorded.name(), TestedBy::Stage.name()] },
            "certainty": { "enum": edges },
            "end": text(),
            "length": whole(),
            "chain": { "type": "array", "items": { "$ref": "#/$defs/Hop" } },
            "says": text()
        },
        "required": ["path", "by", "says"],
        "if": {
            "properties": { "by": { "enum": [TestedBy::Reached.name(), TestedBy::Recorded.name()] } },
            "required": ["by"]
        },
        "then": { "required": ["certainty", "end", "length"] }
    })
}

/// Returns the schema of a hop of a chain: a hop of `chain.v1`, save that
/// its `when` stands only where its edge has a hop word, as every edge of a
/// graph does (4.2 of `docs/spec/impact.md`).
fn hop() -> Value {
    let mut hop = hop_schema();
    if let Some(fields) = hop.as_object_mut() {
        fields.insert(
            "description".to_owned(),
            json!("One hop of a chain: the file it leaves and its line, the file, package or path it reaches, its certainty, its hop word where its edge has one, as every edge of a graph does and a use that a recording shows does not, and its mechanism, `recorded` for such a use."),
        );
        fields.insert(
            "required".to_owned(),
            json!(["file", "imports", "edge", "mechanism"]),
        );
    }
    hop
}

/// Returns the schema of the tests that the change surely reaches.
fn first() -> Value {
    let mut first = shown_schema("tests", &text());
    if let Some(first) = first.as_object_mut() {
        first.insert(
            "description".to_owned(),
            json!("The tests that the change surely reaches, by their paths, in the order in which to run them: the nearest first, then by path. Absent where there is none."),
        );
    }
    first
}

/// Returns the schema of the tests owed only for files that may load any
/// file, with those files.
fn widened() -> Value {
    let call = json!({
        "type": "object",
        "properties": { "line": { "type": "integer", "minimum": 1 }, "called": text() },
        "required": ["line", "called"]
    });
    let file = json!({
        "description": "A file that may load any file: its path; its calls that load a module whose name is not worked out, absent where the file is not read whole; how many of the tests reach it; and how many of them are left once it and each file before it are settled.",
        "type": "object",
        "properties": {
            "path": text(),
            "calls": shown_schema("calls", &call),
            "tests": { "type": "integer", "minimum": 1 },
            "left": whole()
        },
        "required": ["path", "tests", "left"]
    });
    let mut part = shown_schema("files", &file);
    let fields = [
        ("tests", json!({ "type": "integer", "minimum": 1 })),
        ("says", text()),
        ("fix", text()),
    ];
    for (name, schema) in fields {
        if let Some(properties) = part.get_mut("properties").and_then(Value::as_object_mut) {
            properties.insert(name.to_owned(), schema);
        }
        if let Some(required) = part.get_mut("required").and_then(Value::as_array_mut) {
            required.push(json!(name));
        }
    }
    if let Some(part) = part.as_object_mut() {
        part.insert(
            "description".to_owned(),
            json!("The tests owed only since they reach a file that may load any file: how many, the same in a sentence, how to settle the files, and the files, the one that the most of those tests reach first."),
        );
    }
    part
}

/// Returns the JSON Schema of `impact`'s result, as the code states it.
#[must_use]
pub fn impact_schema() -> Value {
    let cause = json!({
        "description": "What pulls some tests owed: how many, and, where it is a file, as every cause of this version is, the file that their chains end at.",
        "type": "object",
        "properties": { "end": text(), "tests": { "type": "integer", "minimum": 1 } },
        "required": ["tests"]
    });
    json!({
        "$schema": DIALECT,
        "$id": format!("impact.v{IMPACT_VERSION}"),
        "title": "Impact",
        "description": "What `impact` returns: what wrote it, the head and the base of the change, the recording read, whether the decision is narrowed or everything and why every test is to run where it is everything, how many tests the head holds and how many the change owes, those tests with why, the files that pull them, and the changed files that no test reaches. Version 1.",
        "type": "object",
        "properties": {
            "format_version": { "const": IMPACT_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "commit": text(),
            "working": {
                "description": "Present where the head is the working tree's files over `commit`; absent where the head is the commit itself.",
                "const": true
            },
            "base": base_schema(),
            "recording": {
                "description": "The recording given, where it reads, fresh or not: the name that its maker gives it, the commit at which the suite ran, as it names it, and, where it explains the change, how many loads that it shows, of a file of the graph by a test or a folder, no static edge from that actor explains, which widens nothing.",
                "type": "object",
                "properties": { "name": text(), "commit": text(), "unmodelled": whole() },
                "required": ["name", "commit"]
            },
            "untouched": {
                "description": "Present where the change is empty, touching no file that git lists; the decision is then `narrowed`, and the tests owed are those that the repository's policy owes on every change.",
                "const": true
            },
            "decision": { "enum": [NARROWED, EVERYTHING] },
            "grounds": {
                "description": "Each ground on which the decision is `everything`, one at least where it is, and none where it is `narrowed`.",
                "type": "array",
                "items": { "$ref": "#/$defs/Ground" }
            },
            "suite": {
                "description": "How many tests the suite holds, the head's test modules or those of them that the repository's policy chooses among, how many of them the change owes, for any reason, and how many of those it surely reaches: it touches them, or a chain of certain hops joins them to it.",
                "type": "object",
                "properties": { "total": whole(), "owed": whole(), "certain": whole() },
                "required": ["total", "owed"]
            },
            "first": first(),
            "tests": shown_schema("tests", &json!({ "$ref": "#/$defs/Test" })),
            "widened": { "$ref": "#/$defs/Widened" },
            "causes": shown_schema("causes", &cause),
            "untested": shown_schema("files", &text())
        },
        "required": [
            "format_version", "producer", "commit", "base", "decision", "grounds", "suite", "tests",
            "causes", "untested"
        ],
        "if": { "properties": { "decision": { "const": EVERYTHING } }, "required": ["decision"] },
        "then": { "properties": { "grounds": { "minItems": 1 } } },
        "else": { "properties": { "grounds": { "maxItems": 0 } } },
        "$defs": {
            "Ground": ground(),
            "Test": test(),
            "Widened": widened(),
            "Hop": hop()
        }
    })
}
