// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of `rules freeze`'s result: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a change
//! to it as it judges theirs. No object of it is closed.

use serde_json::{Value, json};

use super::result::FROZEN_VERSION;
use crate::PROGRAM;
use crate::record::shown_schema;

/// The committed JSON Schema of `rules freeze`'s result, version 0, as its file holds it.
pub const FROZEN_SCHEMA: &str = include_str!("../../schemas/frozen.v0.json");

/// The dialect that the schemas are written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of what a freezing listed, as `how` says it was written.
fn listed(how: &str) -> Value {
    json!({
        "description": format!("What of the declarations the file {how}: the id of its rule, as a check names it, or what its file names a `[[units]]` or a local file by; the file that declares it, by its path from the top; the line there; and why."),
        "type": "object",
        "properties": {
            "id": text(),
            "file": text(),
            "line": { "type": "integer", "minimum": 1 },
            "why": text()
        },
        "required": ["id", "file", "line", "why"]
    })
}

/// Returns the JSON Schema of `rules freeze`'s result, as the code states it.
#[must_use]
pub fn frozen_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("frozen.v{FROZEN_VERSION}"),
        "title": "Frozen",
        "description": "What `rules freeze` returns: what wrote it, the flat file written, how many contracts it holds, and what of the declarations it left out, widened or narrowed. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": FROZEN_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "file": text(),
            "contracts": { "type": "integer", "minimum": 0 },
            "left_out": shown_schema("left_out", &listed("does not write, having no flat form for it")),
            "widened": shown_schema("widened", &listed("writes so that it refuses more than the declarations do")),
            "narrowed": shown_schema("narrowed", &listed("writes so that it refuses less than the declarations do"))
        },
        "required": ["format_version", "producer", "file", "contracts", "left_out", "widened", "narrowed"]
    })
}
