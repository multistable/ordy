// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a line of a recording: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. A line is the first line or a path's;
//! no object of either is closed, and each path meets the pattern of 6.3
//! of the page. Meeting the schema is necessary and not sufficient: what
//! section 6 asks of a line's depth, across lines, of an actor's one key,
//! and of a version's and a place's plain spelling is the reader's alone.

use serde_json::{Value, json};

use super::recorded::{DEPRECATED_RECORDING_VERSION, RECORDING_VERSION, Use};

/// The committed JSON Schema of a line of a recording, version 1, as its file holds it.
pub const RECORDING_SCHEMA: &str = include_str!("../../schemas/recording.v1.json");

/// The committed JSON Schema of a line of a recording of version 0, deprecated, as its file holds it.
pub const DEPRECATED_RECORDING_SCHEMA: &str = include_str!("../../schemas/recording.v0.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// A part of a path: not empty, `.` or `..`, and holding no `/`.
const PART: &str = r"(?:[^/.][^/]*|\.[^/.][^/]*|\.\.[^/]+)";

/// Returns the schema of a path that 6.3 of the page writes, and that is
/// none of `never`: `**`, `.` for the top, or parts joined by `/`.
fn path(never: &[&str]) -> Value {
    let pattern = format!(r"^(?:\*\*|\.|{PART}(?:/{PART})*)$");
    if never.is_empty() {
        return json!({ "type": "string", "minLength": 1, "pattern": pattern });
    }
    json!({ "type": "string", "minLength": 1, "pattern": pattern, "not": { "enum": never } })
}

/// Returns the schema of an actor that names a path by `key`, never one of `never`.
fn named(key: &str, says: &str, never: &[&str]) -> Value {
    json!({
        "description": says,
        "type": "object",
        "properties": { key: path(never) },
        "required": [key]
    })
}

/// Returns the JSON Schema of a line of a recording, version 1.
#[must_use]
pub fn recording_schema() -> Value {
    schema_of(RECORDING_VERSION)
}

/// Returns the JSON Schema of a line of a recording of version 0, deprecated: version 1's, with its version.
#[must_use]
pub fn deprecated_recording_schema() -> Value {
    schema_of(DEPRECATED_RECORDING_VERSION)
}

/// Returns the JSON Schema of a line of a recording of `version`, whose fields are the same in each version.
fn schema_of(version: u32) -> Value {
    let places = json!({ "type": "array", "items": { "type": "integer", "minimum": 0 } });
    let uses: serde_json::Map<String, Value> = Use::ALL
        .iter()
        .map(|used| (used.name().to_owned(), places.clone()))
        .chain([("path".to_owned(), path(&[]))])
        .collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("recording.v{version}"),
        "title": "Recording",
        "description": format!("A line of a recording of a run: the first says what was recorded and who acted, each later one what a path was used for and by whom. Version {version}."),
        "anyOf": [{ "$ref": "#/$defs/Head" }, { "$ref": "#/$defs/Path" }],
        "$defs": {
            "Head": {
                "description": "The first line: the run that was recorded, and its actors.",
                "type": "object",
                "properties": {
                    "format_version": { "const": version },
                    "producer": text(),
                    "name": text(),
                    "commit": text(),
                    "whole": { "type": "boolean" },
                    "actors": { "type": "array", "items": { "$ref": "#/$defs/Actor" } }
                },
                "required": ["format_version", "producer", "name", "commit", "whole", "actors"]
            },
            "Actor": {
                "description": "Who made a use: a test, a folder being collected, a file of the codebase, or the run as a whole.",
                "anyOf": [
                    named("test", "A test, by its path.", &["**", "."]),
                    named(
                        "folder",
                        "A folder whose tests were being collected, by its path, or `.` for the top.",
                        &["**"]
                    ),
                    named("file", "A file of the codebase, by its path.", &["**", "."]),
                    {
                        "description": "The run as a whole.",
                        "type": "object",
                        "properties": { "run": { "const": true } },
                        "required": ["run"]
                    }
                ]
            },
            "Path": {
                "description": "A path from the top, `.` for the top folder or `**` for the whole tree, and for each use the places among the actors of those that made it.",
                "type": "object",
                "properties": uses,
                "required": ["path"]
            }
        }
    })
}
