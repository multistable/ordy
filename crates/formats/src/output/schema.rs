// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schemas and the registry as data: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes each file of [`generated`] from the functions
//! here, and refuses a schema that breaks a reader of the schemas before the
//! change, its base's, as [`crate::published`] judges them; the tests hold
//! each committed text to what its function gives.
//! A schema of version 1 admits a field that a later release adds: no object
//! of a line is closed.

use serde_json::{Value, json};

use super::published::{published, written};
use crate::{
    CHAIN_VERSION, COMPATIBLE_VERSION, Code, DECISION_VERSION, DEPRECATED_RECORDING_VERSION,
    DRAFT_VERSION, Effect, ExitClass, FORMAT_VERSION, FROZEN_VERSION, IMPACT_VERSION,
    MIGRATION_VERSION, PROFILE_VERSION, PROGRAM, RECORD_VERSION, RECORDING_VERSION, Reason,
    SET_VERSION, chain_schema, compatible_schema, decision_schema, deprecated_recording_schema,
    draft_schema, frozen_schema, impact_schema, migration_schema, profile_schema, record_schema,
    recording_schema, set_schema,
};

/// The committed JSON Schema of an output, version 1, as its file holds it.
pub const OUTPUT_SCHEMA: &str = include_str!("../../schemas/output.v1.json");

/// The committed JSON Schema of what `describe` returns, version 1, as its file holds it.
pub const DESCRIPTION_SCHEMA: &str = include_str!("../../schemas/description.v1.json");

/// The committed JSON Schema of the registry's data, version 1, as its file holds it.
pub const REGISTRY_SCHEMA: &str = include_str!("../../schemas/registry.v1.json");

/// The committed registry of exit classes, codes and reasons, version 1, as its file holds it.
pub const REGISTRY: &str = include_str!("../../registry.v1.json");

/// The dialect that every schema of the crate is written in.
pub(crate) const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// One file that the crate generates: where it is, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// The file's path from the crate's folder, with the format's version in its name.
    pub path: String,
    /// The file's whole text, as the code states it.
    pub text: String,
    /// The JSON Schema that the file states, against which a change to it is
    /// judged ([`crate::breaks`]); none for the registry's data, whose
    /// schema is a file of its own.
    pub schema: Option<Value>,
}

/// Returns every file that the crate generates, each with the text that the code states for it, and the version of its format in its name.
#[must_use]
pub fn generated() -> Vec<Generated> {
    [
        ("schemas/output", FORMAT_VERSION, output_schema(), true),
        (
            "schemas/description",
            FORMAT_VERSION,
            description_schema(),
            true,
        ),
        ("schemas/registry", FORMAT_VERSION, registry_schema(), true),
        ("registry", FORMAT_VERSION, registry(), false),
        ("schemas/record", RECORD_VERSION, record_schema(), true),
        ("schemas/profile", PROFILE_VERSION, profile_schema(), true),
        ("schemas/chain", CHAIN_VERSION, chain_schema(), true),
        ("schemas/set", SET_VERSION, set_schema(), true),
        (
            "schemas/compatible",
            COMPATIBLE_VERSION,
            compatible_schema(),
            true,
        ),
        (
            "schemas/decision",
            DECISION_VERSION,
            decision_schema(),
            true,
        ),
        ("schemas/impact", IMPACT_VERSION, impact_schema(), true),
        (
            "schemas/recording",
            RECORDING_VERSION,
            recording_schema(),
            true,
        ),
        (
            "schemas/recording",
            DEPRECATED_RECORDING_VERSION,
            deprecated_recording_schema(),
            true,
        ),
        (
            "schemas/migration",
            MIGRATION_VERSION,
            migration_schema(),
            true,
        ),
        ("schemas/frozen", FROZEN_VERSION, frozen_schema(), true),
        ("schemas/draft", DRAFT_VERSION, draft_schema(), true),
    ]
    .into_iter()
    .map(|(stem, version, value, judged)| Generated {
        path: format!("{stem}.v{version}.json"),
        text: format!("{value:#}\n"),
        schema: judged.then_some(value),
    })
    .collect()
}

/// Names what the generator owes one generated file that is not what the code states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owed {
    /// The file, whose change breaks no reader: `cargo xtask gen` writes it, and `--check` names it stale.
    Changed(Generated),
    /// A change to a committed schema that a reader of it could not read.
    Break {
        /// The file, from the crate's folder.
        path: String,
        /// How it breaks a reader, as [`crate::breaks`] says it.
        how: String,
    },
}

/// Holds what the schemas that the code states are judged against: the
/// schemas before the change, the base's, each with the name of its file,
/// and the formats whose removal the change declares.
#[derive(Clone, Copy, Debug)]
pub struct Before<'a> {
    /// Each schema of the folder before the change, with the name of its file.
    pub schemas: &'a [(String, Value)],
    /// The formats whose removal the change declares, whose loss is no break.
    pub retired: &'a [String],
}

/// Returns what the generator owes each of `files`, each given with its committed text, none where no file is, in their order: each file that is not what the code states is [`Owed::Changed`]; and when the schemas that the code states break a reader of `before`, as [`crate::published`] judges them, each break and nothing else, so that a run that refuses a break writes no file. A committed text is compared as text alone: a branch that reworks a schema it changed itself is judged against the base, not against its own earlier change. A schema of `before` that is that of a file that a person writes is left to the change's own judgment, since another crate's generator gives it. With no `before`, no schema is judged.
#[must_use]
pub fn owed(files: Vec<(Generated, Option<String>)>, before: Option<Before<'_>>) -> Vec<Owed> {
    let broken: Vec<Owed> = before.map_or_else(Vec::new, |before| {
        let now: Vec<(String, Value)> = files
            .iter()
            .filter_map(|(file, _)| Some((name(&file.path).to_owned(), file.schema.clone()?)))
            .collect();
        let printed: Vec<(String, Value)> = before
            .schemas
            .iter()
            .filter(|(_, schema)| !written(schema))
            .cloned()
            .collect();
        published(&printed, &now, before.retired)
            .into_iter()
            .map(|(name, how)| Owed::Break {
                path: format!("{SCHEMAS}/{name}"),
                how,
            })
            .collect()
    });
    if !broken.is_empty() {
        return broken;
    }
    files
        .into_iter()
        .filter(|(file, committed)| committed.as_deref() != Some(file.text.as_str()))
        .map(|(file, _)| Owed::Changed(file))
        .collect()
}

/// The folder, from the crate's, that holds every schema that the code judges.
const SCHEMAS: &str = "schemas";

/// Returns the name of the file at `path`, without its folders.
fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the JSON Schema of an output, version 1.
#[must_use]
pub fn output_schema() -> Value {
    let codes: Vec<&str> = Code::ALL.iter().map(|code| code.name()).collect();
    // `[\s\S]` admits every character, a line feed among them, which `.` does not.
    let command = json!({ "type": "string", "pattern": format!("^{PROGRAM}( [\\s\\S]+)?$") });
    json!({
        "$schema": DIALECT,
        "$id": format!("output.v{FORMAT_VERSION}"),
        "title": "Output",
        "description": "What every command of `ordy` prints: one JSON value, written as one line. Version 1.",
        "oneOf": [{ "$ref": "#/$defs/Result" }, { "$ref": "#/$defs/Refusal" }],
        "$defs": {
            "Result": {
                "description": "The command ran.",
                "type": "object",
                "properties": {
                    "format_version": { "const": FORMAT_VERSION },
                    "ok": { "const": true },
                    "command": command,
                    "args": { "type": "object" },
                    "result": {},
                    "next_actions": { "type": "array", "items": { "$ref": "#/$defs/NextAction" } }
                },
                "required": ["format_version", "ok", "command", "args", "result", "next_actions"]
            },
            "Refusal": {
                "description": "The command is not answered with what was asked.",
                "type": "object",
                "properties": {
                    "format_version": { "const": FORMAT_VERSION },
                    "ok": { "const": false },
                    "command": command,
                    "args": { "type": "object" },
                    "error": { "$ref": "#/$defs/Error" },
                    "fix": text(),
                    "next_actions": { "type": "array", "items": { "$ref": "#/$defs/NextAction" } }
                },
                "required": ["format_version", "ok", "command", "error", "fix", "next_actions"]
            },
            "Error": {
                "description": "The refusal: its class, its own name, what happened and the values that vary.",
                "type": "object",
                "properties": {
                    "code": { "enum": codes },
                    "reason": { "type": "string", "pattern": "^[a-z][a-z0-9_]*$" },
                    "message": text(),
                    "details": { "type": "object" }
                },
                "required": ["code", "reason", "message", "details"]
            },
            "NextAction": {
                "description": "A command that may follow, written so that it runs as it is.",
                "type": "object",
                "properties": { "command": command, "description": text() },
                "required": ["command", "description"]
            }
        }
    })
}

/// Returns the schema of a leaf's description.
fn leaf_schema() -> Value {
    let effects: Vec<&str> = Effect::ALL.iter().map(|effect| effect.name()).collect();
    let codes: Vec<&str> = Code::ALL.iter().map(|code| code.name()).collect();
    let classes: Vec<u8> = Code::ALL
        .iter()
        .map(|code| code.exit_class().number())
        .collect();
    json!({
        "description": "What a leaf of the command tree declares.",
        "type": "object",
        "properties": {
            "path": { "$ref": "#/$defs/Path" },
            "description": text(),
            "template": text(),
            "parameters": { "type": "object" },
            "result": { "type": "object" },
            "examples": { "type": "array", "items": text() },
            "effect": { "enum": effects },
            "errors": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "reason": { "type": "string", "pattern": "^[a-z][a-z0-9_]*$" },
                        "code": { "enum": codes },
                        "exit_class": { "enum": classes },
                        "fix": text()
                    },
                    "required": ["reason", "code", "exit_class", "fix"]
                }
            }
        },
        "required": ["path", "description", "template", "parameters", "result", "examples", "effect", "errors"]
    })
}

/// Returns the JSON Schema of what `describe` returns, version 1.
#[must_use]
pub fn description_schema() -> Value {
    let named = |key: &str, described: &str| {
        json!({
            "type": "object",
            "properties": { key: { "$ref": format!("#/$defs/{described}") } },
            "required": [key]
        })
    };
    let entry = |key: &str| {
        json!({
            "type": "object",
            "properties": { key: text(), "description": text() },
            "required": [key, "description"]
        })
    };
    json!({
        "$schema": DIALECT,
        "$id": format!("description.v{FORMAT_VERSION}"),
        "title": "Description",
        "description": "What `describe` returns: one object whose one key names what it describes. Version 1.",
        "oneOf": [named("tree", "Tree"), named("leaf", "Leaf")],
        "$defs": {
            "Tree": {
                "description": "The command tree: every leaf, and the options that every command takes.",
                "type": "object",
                "properties": {
                    "leaves": { "type": "array", "items": { "$ref": "#/$defs/TreeEntry" } },
                    "options": { "type": "array", "items": entry("name") }
                },
                "required": ["leaves", "options"]
            },
            "TreeEntry": {
                "description": "A leaf of the tree, by its path and its description.",
                "type": "object",
                "properties": { "path": { "$ref": "#/$defs/Path" }, "description": text() },
                "required": ["path", "description"]
            },
            "Leaf": leaf_schema(),
            "Path": {
                "description": "A path of the tree: lower-case words of letters, digits and hyphens, one space apart.",
                "type": "string",
                "pattern": "^[a-z][a-z0-9-]*( [a-z][a-z0-9-]*)*$"
            }
        }
    })
}

/// Returns the JSON Schema of the registry's data, version 1.
#[must_use]
pub fn registry_schema() -> Value {
    let codes: Vec<&str> = Code::ALL.iter().map(|code| code.name()).collect();
    let classes: Vec<u8> = ExitClass::ALL.iter().map(|class| class.number()).collect();
    let list = |properties: Value, required: &[&str]| {
        json!({
            "type": "array",
            "items": { "type": "object", "properties": properties, "required": required }
        })
    };
    json!({
        "$schema": DIALECT,
        "$id": format!("registry.v{FORMAT_VERSION}"),
        "title": "Registry",
        "description": "The exit classes, the codes with the exit class that each sets, and the reasons, as data. Version 1.",
        "type": "object",
        "properties": {
            "exit_classes": list(
                json!({ "number": { "enum": classes }, "name": text(), "meaning": text() }),
                &["number", "name", "meaning"]
            ),
            "codes": list(
                json!({ "name": { "enum": codes }, "exit_class": { "enum": classes }, "meaning": text() }),
                &["name", "exit_class", "meaning"]
            ),
            "reasons": list(
                json!({
                    "name": { "type": "string", "pattern": "^[a-z][a-z0-9_]*$" },
                    "code": { "enum": codes },
                    "message": text(),
                    "fix": text(),
                    "details": { "type": "object" }
                }),
                &["name", "code", "message", "fix", "details"]
            )
        },
        "required": ["exit_classes", "codes", "reasons"]
    })
}

/// Returns the registry as data: the exit classes, the codes and the reasons.
#[must_use]
pub fn registry() -> Value {
    let classes: Vec<Value> = ExitClass::ALL
        .iter()
        .map(|class| json!({ "number": class.number(), "name": class.name(), "meaning": class.meaning() }))
        .collect();
    let codes: Vec<Value> = Code::ALL
        .iter()
        .map(|code| {
            json!({
                "name": code.name(),
                "exit_class": code.exit_class().number(),
                "meaning": code.meaning(),
            })
        })
        .collect();
    let reasons: Vec<Value> = Reason::ALL
        .iter()
        .map(|reason| {
            let details: serde_json::Map<String, Value> = reason
                .details()
                .iter()
                .map(|(key, meaning)| ((*key).to_owned(), json!(meaning)))
                .collect();
            json!({
                "name": reason.name(),
                "code": reason.code().name(),
                "message": reason.message(),
                "fix": reason.fix(),
                "details": details,
            })
        })
        .collect();
    json!({ "exit_classes": classes, "codes": codes, "reasons": reasons })
}
