// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a record is closed.

use serde_json::{Value, json};

use crate::{Altered, BaseFrom, Edge, HopWord, Mode, RECORD_VERSION, State, Verdict};

/// Returns the schema of one edge of a chain, as a record and an answer to `why` write it: its `line` stands where the edge keeps one, and each other field always.
pub(crate) fn hop_schema() -> Value {
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    let words: Vec<&str> = HopWord::ALL.iter().map(|word| word.name()).collect();
    json!({
        "description": "One edge of a chain: the file it leaves and its line, the file or package it reaches, its certainty, its hop word and its mechanism.",
        "type": "object",
        "properties": {
            "file": text(),
            "line": line(),
            "imports": text(),
            "edge": one_of(&edges),
            "when": one_of(&words),
            "mechanism": text()
        },
        "required": ["file", "imports", "edge", "when", "mechanism"]
    })
}

/// The committed JSON Schema of a record, version 1, as its file holds it.
pub const RECORD_SCHEMA: &str = include_str!("../../schemas/record.v1.json");

/// The dialect that the record's schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a whole number from 1.
fn line() -> Value {
    json!({ "type": "integer", "minimum": 1 })
}

/// Returns the schema of a whole number that is not negative.
fn whole() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// Returns the schema of a bounded part, of a record or of a profile's lines in it, whose items stand under `key`, each of `item`'s schema.
pub(crate) fn shown(key: &str, item: &Value) -> Value {
    json!({
        "type": "object",
        "properties": {
            "count": whole(),
            "total": whole(),
            "truncated": { "type": "boolean" },
            key: { "type": "array", "items": item }
        },
        "required": ["count", "total", "truncated", key]
    })
}

/// Returns the schema of a split: how many certain, how many possible.
fn split() -> Value {
    json!({
        "type": "object",
        "properties": { "certain": whole(), "possible": whole() },
        "required": ["certain", "possible"]
    })
}

/// Returns the schema of the unresolved calls that an answer leaves unchecked, as a check's record and the answers of `why`, `reach` and `dependents` write it.
pub(crate) fn unresolved_schema() -> Value {
    json!({
        "description": "How many unresolved calls stand where a load that one might make could change the answer, and in how many files; `ordy profile` lists them.",
        "type": "object",
        "properties": { "calls": whole(), "files": whole() },
        "required": ["calls", "files"]
    })
}

/// Returns the schema of the head's profile in a few lines.
fn lines() -> Value {
    let files = shown("files", &text());
    let root = json!({
        "type": "object",
        "properties": {
            "folder": text(),
            "source": one_of(&["given", "stated", "inferred"]),
            "file": text()
        },
        "required": ["folder", "source"]
    });
    let cycles = json!({
        "type": "object",
        "properties": { "count": whole(), "largest": files },
        "required": ["count"]
    });
    json!({
        "description": "The head's profile in a few lines, each part in the shape that a profile gives it.",
        "type": "object",
        "properties": {
            "files": {
                "type": "object",
                "properties": { "source": whole(), "test": whole(), "through_links": whole() },
                "required": ["source", "test", "through_links"]
            },
            "roots": {
                "type": "object",
                "properties": { "used": shown("roots", &root) },
                "required": ["used"]
            },
            "imports": {
                "type": "object",
                "properties": {
                    "missing": {
                        "type": "object",
                        "properties": { "statements": whole(), "names": whole() },
                        "required": ["statements", "names"]
                    }
                },
                "required": ["missing"]
            },
            "cycles": {
                "type": "object",
                "properties": {
                    "when": { "const": "at-import" },
                    "count": whole(),
                    "largest": files,
                    "possible": cycles
                },
                "required": ["when", "count", "possible"]
            },
            "unread": {
                "type": "object",
                "properties": {
                    "not_admitted": files,
                    "capped": files,
                    "left_out": {
                        "type": "object",
                        "properties": { "environments": files },
                        "required": ["environments"]
                    }
                },
                "required": ["not_admitted", "capped", "left_out"]
            }
        },
        "required": ["files", "roots", "imports", "cycles", "unread"]
    })
}

/// Returns the schema of a value of one of `names`.
fn one_of(names: &[&str]) -> Value {
    json!({ "enum": names })
}

/// Returns the schema of a rule's record.
fn rule_schema(modes: &[&str], verdicts: &[&str]) -> Value {
    json!({
        "description": "A rule that the run was asked to judge, with its mode and its verdict.",
        "type": "object",
        "properties": {
            "id": text(),
            "mode": one_of(modes),
            "possible": { "const": Mode::Hold.name() },
            "declared": { "$ref": "#/$defs/Place" },
            "verdict": one_of(verdicts),
            "new": split(),
            "owed": split(),
            "paid": split(),
            "undecided": {
                "description": "The missing imports of the rule's subject that it leaves undecided, each counted once in `total` and under each reason that holds of it, with the files that install names.",
                "type": "object",
                "properties": {
                    "total": whole(),
                    "installed": whole(),
                    "caught": whole(),
                    "in_a_module": whole(),
                    "extension_module": whole(),
                    "no_module_name": whole(),
                    "installers": shown("files", &text())
                },
                "required": ["total", "installed", "caught", "in_a_module", "extension_module", "no_module_name", "installers"]
            },
            "refused": text(),
            "accepted": split(),
            "masked": {
                "description": "How many imports that the rule's exceptions mask on the head are breaches of it or steps of one, each once.",
                "type": "integer",
                "minimum": 0
            }
        },
        "required": ["id", "mode", "verdict"]
    })
}

/// Returns the schema of a base.
pub(crate) fn base_schema() -> Value {
    let froms: Vec<&str> = BaseFrom::ALL.iter().map(|from| from.name()).collect();
    json!({
        "description": "The base that the run compared its head with: the revision asked, where it came from, each merge base and whether the history is cut.",
        "type": "object",
        "properties": {
            "asked": text(),
            "from": one_of(&froms),
            "commits": { "type": "array", "items": text(), "minItems": 1 },
            "shallow": { "type": "boolean" }
        },
        "required": ["asked", "from", "commits", "shallow"]
    })
}

/// Returns the schema of a finding of the declarations.
fn declaration_schema() -> Value {
    json!({
        "description": "A finding of the declarations: what of a declared rule is wrong on the head, which no breach says, and whether it refuses the change.",
        "type": "object",
        "properties": {
            "code": text(),
            "says": text(),
            "name": text(),
            "file": text(),
            "line": line(),
            "message": text(),
            "fix": text(),
            "refuses": { "type": "boolean" },
            "related": {
                "description": "The places that the finding relates beside its own: of an `overridden`, the rule that overrides the grant, where it is declared and one line.",
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": { "code": text(), "file": text(), "line": line(), "message": text() },
                    "required": ["code", "file", "line", "message"]
                },
                "minItems": 1
            }
        },
        "required": ["code", "says", "file", "line", "message", "fix", "refuses"]
    })
}

/// Returns the schema of a finding.
fn finding_schema(modes: &[&str], states: &[&str]) -> Value {
    json!({
        "description": "A breach that the run found, as one diagnostic.",
        "type": "object",
        "properties": {
            "code": text(),
            "mode": one_of(modes),
            "declared": { "$ref": "#/$defs/Place" },
            "verdict": one_of(&[Verdict::Broken.name(), Verdict::PossiblyBroken.name()]),
            "state": one_of(states),
            "message": text(),
            "span": { "$ref": "#/$defs/Span" },
            "chain": { "type": "array", "items": { "$ref": "#/$defs/Hop" } },
            "cause": { "type": "array", "items": whole() },
            "why": text(),
            "fix": text(),
            "fingerprint": { "type": "array", "items": text() },
            "ignored_path": { "$ref": "#/$defs/IgnoredPath" },
            "accept": {
                "description": "The accept that takes on an accepted breach: where it stands, why, and who owes it.",
                "type": "object",
                "properties": { "file": text(), "line": line(), "why": text(), "owner": text() },
                "required": ["file", "line", "why", "owner"]
            }
        },
        "required": ["code", "mode", "verdict", "state", "message", "span", "chain", "fingerprint"]
    })
}

/// Returns the schema of a record's `declarations`: its findings, and the
/// local files that the run read.
fn declarations_schema() -> Value {
    json!({
        "description": "What the run found of what the configuration and its local files declare: the findings of the declarations, and the local files read, each an `ordy.toml` in a folder beneath the top with the units whose folder holds it, where it is one's, the ids of the rules that it declares there, where it declares one, and how many grants it states.",
        "type": "object",
        "properties": {
            "findings": {
                "type": "array",
                "items": { "$ref": "#/$defs/Declaration" },
                "minItems": 1
            },
            "files": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "file": text(),
                        "units": { "type": "array", "items": text(), "minItems": 1 },
                        "rules": { "type": "array", "items": text(), "minItems": 1 },
                        "grants": { "type": "integer", "minimum": 0 }
                    },
                    "required": ["file", "grants"]
                },
                "minItems": 1
            }
        },
        "minProperties": 1,
        "anyOf": [{ "required": ["findings"] }, { "required": ["files"] }]
    })
}

/// Returns the JSON Schema of a record, of the version that
/// Returns the schema of a record's `rule_changes`: a bounded part of rule
/// changes, each of a word of `words`, with `unread` where a tree of the
/// base did not read.
fn rule_changes_schema(words: &[&str]) -> Value {
    let mut part = shown(
        "changes",
        &json!({
            "description": "A rule change: a place of a rule file of the base that the change altered, what it did there, the rule, the units, the template, the local file or the default rule that the place belongs to, the key that it is about, where the place stands and one line.",
            "type": "object",
            "properties": {
                "says": one_of(words),
                "code": text(),
                "name": text(),
                "file": text(),
                "line": line(),
                "message": text()
            },
            "required": ["says", "code", "file", "line", "message"]
        }),
    );
    if let Some(fields) = part.as_object_mut() {
        fields.insert(
            "description".to_owned(),
            json!("What the change did to what the base's rule files declare: each rule change, a place removed, changed, declined or added to, with no direction claimed; it refuses nothing. `unread` where a tree of the base holds a rule file that does not read, which counts none."),
        );
    }
    if let Some(properties) = part.get_mut("properties").and_then(Value::as_object_mut) {
        properties.insert("unread".to_owned(), json!({ "const": true }));
    }
    part
}

/// [`RECORD_VERSION`] states.
#[must_use]
pub fn record_schema() -> Value {
    let modes: Vec<&str> = Mode::ALL.iter().map(|mode| mode.name()).collect();
    let verdicts: Vec<&str> = Verdict::ALL.iter().map(|verdict| verdict.name()).collect();
    let states: Vec<&str> = State::ALL.iter().map(|state| state.name()).collect();
    let words: Vec<&str> = Altered::ALL.iter().map(|word| word.name()).collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("record.v{RECORD_VERSION}"),
        "title": "Record",
        "description": format!("What a run judged and what it found: its rules, each with its verdict, its findings, and whether it refuses the change; for a check, its base, the configuration read, the findings of the declarations, the owed and paid breaches and the head's profile in a few lines. Each list of rules or breaches is counted whole and named in part. Version {RECORD_VERSION}."),
        "type": "object",
        "properties": {
            "format_version": { "const": RECORD_VERSION },
            "producer": text(),
            "commit": text(),
            "working": { "const": true },
            "refuses": {
                "description": "Whether the run refuses the change that it judged.",
                "type": "boolean"
            },
            "base": { "$ref": "#/$defs/Base" },
            "configuration": {
                "description": "The configuration that the run read: its file, its table where it is one table of the file, and the default rules that it declines, where it declines one.",
                "type": "object",
                "properties": {
                    "file": text(),
                    "table": text(),
                    "declined": { "type": "array", "items": text(), "minItems": 1 }
                },
                "required": ["file"]
            },
            "declarations": declarations_schema(),
            "rule_changes": rule_changes_schema(&words),
            "rules": shown("rules", &json!({ "$ref": "#/$defs/Rule" })),
            "findings": shown("findings", &json!({ "$ref": "#/$defs/Finding" })),
            "owed": shown("findings", &json!({ "$ref": "#/$defs/Finding" })),
            "unaccepted": split(),
            "paid": shown("paid", &json!({
                "type": "object",
                "properties": { "code": text(), "fingerprint": { "type": "array", "items": text() } },
                "required": ["code", "fingerprint"]
            })),
            "profile": lines(),
            "unresolved": unresolved_schema()
        },
        "required": ["format_version", "producer", "commit", "refuses", "rules", "findings"],
        "$defs": {
            "Rule": rule_schema(&modes, &verdicts),
            "Base": base_schema(),
            "Place": {
                "description": "Where a rule is declared: the configuration's file and a line of it.",
                "type": "object",
                "properties": { "file": text(), "line": line() },
                "required": ["file", "line"]
            },
            "Declaration": declaration_schema(),
            "Finding": finding_schema(&modes, &states),
            "IgnoredPath": {
                "description": "Where the file of a missing import's missing part would stand, at a path that the repository's own ignore rules ignore, and the rule that ignores it.",
                "type": "object",
                "properties": { "path": text(), "file": text(), "line": line() },
                "required": ["path", "file", "line"]
            },
            "Span": {
                "description": "Where the author acts: a file, and a line of it where the hop there keeps one.",
                "type": "object",
                "properties": { "file": text(), "line": line() },
                "required": ["file"]
            },
            "Hop": hop_schema()
        }
    })
}
