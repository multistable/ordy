// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a profile: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a profile is closed.

use serde_json::{Value, json};

use super::imports::Package;
use super::links::NotThrough;
use super::listed::LISTED;
use super::parts::Why;
use super::result::{PROFILE_VERSION, Revision, WHEN};
use crate::PROGRAM;

/// The committed JSON Schema of a profile, version 1, as its file holds it.
pub const PROFILE_SCHEMA: &str = include_str!("../../schemas/profile.v2.json");

/// The dialect that the profile's schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of which state of the files was read, as a profile and an answer to a question write it.
pub(crate) fn revision_schema() -> Value {
    json!({
        "description": "Which state of the files was read, under the one key that names it: a revision that a history holds, by its id, or the files as they stand in a folder.",
        "oneOf": [keyed(Revision::FIXED, &["id"]), keyed(Revision::WORKING, &[])],
        "not": { "required": [Revision::FIXED, Revision::WORKING] }
    })
}

/// Returns the schema of a whole number from `least`.
fn from(least: u64) -> Value {
    json!({ "type": "integer", "minimum": least })
}

/// Returns the schema of the files that a part names: how many paths it names, how many files there are in all, `least` or more, whether there are more than it names, and the paths.
fn listed(described: &str, least: u64) -> Value {
    json!({
        "description": described,
        "type": "object",
        "properties": {
            "count": { "type": "integer", "minimum": 0, "maximum": LISTED },
            "total": from(least),
            "truncated": { "type": "boolean" },
            "files": {
                "type": "array",
                "items": { "type": "string", "minLength": 1 },
                "maxItems": LISTED
            }
        },
        "required": ["count", "total", "truncated", "files"]
    })
}

/// Returns the schema of a bounded list of items: how many it names, how many there are in all, whether there are more than it names, and the items under `key`, each of the schema `item`.
fn bounded(described: &str, key: &str, item: &Value) -> Value {
    json!({
        "description": described,
        "type": "object",
        "properties": {
            "count": { "type": "integer", "minimum": 0, "maximum": LISTED },
            "total": from(0),
            "truncated": { "type": "boolean" },
            key: { "type": "array", "items": item, "maxItems": LISTED }
        },
        "required": ["count", "total", "truncated", key]
    })
}

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of an object whose one key is `key`, which holds an object with the texts `required`.
fn keyed(key: &str, required: &[&str]) -> Value {
    let properties: serde_json::Map<String, Value> = required
        .iter()
        .map(|name| {
            (
                (*name).to_owned(),
                json!({ "type": "string", "minLength": 1 }),
            )
        })
        .collect();
    json!({
        "type": "object",
        "properties": {
            key: { "type": "object", "properties": properties, "required": required }
        },
        "required": [key]
    })
}

/// Returns the schema of a root that the graph was read under: its folder, how it was found, and the file that states it.
fn used_root() -> Value {
    json!({
        "type": "object",
        "properties": {
            "folder": text(),
            "source": { "enum": ["given", "stated", "inferred"] },
            "file": text()
        },
        "required": ["folder", "source"]
    })
}

/// Returns the schema of a root dropped: its folder, the file that states it, and the path judged for it.
fn dropped_root() -> Value {
    json!({
        "type": "object",
        "properties": {
            "folder": text(),
            "file": text(),
            "judged": text()
        },
        "required": ["folder", "file"]
    })
}

/// Returns the schema of what stands beside a `why`: the `detail` of a `form` or an `invalid` and no `listed_at`, or the `listed_at` of a `link` and no `detail`.
fn beside_why() -> Value {
    json!({
        "if": { "properties": { "why": { "const": Why::LINK } } },
        "then": { "required": [Why::LISTED_AT], "not": { "required": ["detail"] } },
        "else": { "required": ["detail"], "not": { "required": [Why::LISTED_AT] } }
    })
}

/// Returns the schema of a link left out: the path at which it is, and why.
fn left_link() -> Value {
    let whys: Vec<&str> = NotThrough::ALL.iter().map(|why| why.word()).collect();
    json!({
        "type": "object",
        "properties": { "path": text(), "why": { "enum": whys } },
        "required": ["path", "why"]
    })
}

/// Returns the schema of the graph's digest: 64 hexadecimal digits in small letters.
fn digest() -> Value {
    json!({
        "description": "The graph's digest: one for two profiles by one producer exactly where they have one graph, with the same calls not worked out and the same files not read whole.",
        "type": "string",
        "pattern": "^[0-9a-f]{64}$"
    })
}

/// Returns the schema of the calls whose names their files do not work out: a list of calls, each with the path of its file, its line, what is called, and how many tests reach its file.
fn unresolved() -> Value {
    let call = json!({
        "type": "object",
        "properties": { "path": text(), "line": from(1), "called": text(), "tests": from(0) },
        "required": ["path", "line", "called", "tests"]
    });
    bounded(
        "The calls whose names their files do not work out: how many are named, how many there are, and the first of them in the order of their paths, then of their lines, then of what is called, each with how many tests reach its file.",
        "calls",
        &call,
    )
}

/// Returns the schema of what a profile says of a typical change: how many changes were read and how many tests there are, then three quartiles with their sum and those of `at_import`, or why in their place.
fn impact() -> Value {
    let sum = || json!({ "description": "The counts of all the changes, added: their average, once divided by `changes`.", "type": "integer", "minimum": 0 });
    json!({
        "description": "At least how many tests a typical change can affect: of the last changes read, each quartile of how many tests each can affect by the imports that are certain, with those of how many of them load one of its files as soon as they load, or why that is not known, in a word of an open set.",
        "type": "object",
        "properties": {
            "changes": from(0),
            "tests": from(0),
            "lower_quartile": from(0),
            "median": from(0),
            "upper_quartile": from(0),
            "sum": sum(),
            "at_import": {
                "description": "Each quartile of how many tests load one of a change's files as soon as they load, with their sum.",
                "type": "object",
                "properties": { "lower_quartile": from(0), "median": from(0), "upper_quartile": from(0), "sum": sum() },
                "required": ["lower_quartile", "median", "upper_quartile"]
            },
            "why": text()
        },
        "required": ["changes", "tests"],
        "oneOf": [
            { "required": ["lower_quartile", "median", "upper_quartile", "at_import"], "not": { "required": ["why"] } },
            { "required": ["why"], "properties": { "at_import": false, "sum": false }, "not": { "anyOf": [{ "required": ["lower_quartile"] }, { "required": ["median"] }, { "required": ["upper_quartile"] }] } }
        ]
    })
}

/// Returns the schema of what a profile says of a typical change without what `--cut` takes: the two sets as they were given, how many imports the cut takes, and the typical change of the same changes and tests without it.
fn assumed() -> Value {
    json!({
        "description": "What a typical change would be without what `--cut` takes: the two sets as they were given, how many imports from a file of the first to a file of the second it takes, and the typical change of the same changes and tests without them.",
        "type": "object",
        "properties": { "from": text(), "to": text(), "imports": from(0), "impact": impact() },
        "required": ["from", "to", "imports", "impact"]
    })
}

/// Returns the schema of a project of the list by project: its file, its own roots, those that it dropped, and why it was passed over, with the words that every `why` calls for.
fn project() -> Value {
    json!({
        "type": "object",
        "properties": {
            "file": text(),
            "used": bounded(
                "The project's own roots, those that its file states and that are not dropped, or those inferred for it, its folder and then its `src` where a file of it stands there: how many are named, how many there are, and the first of them in its order.",
                "roots",
                &used_root()
            ),
            "dropped": bounded(
                "The roots that the project's file states and that are dropped: how many are named, how many there are, and the first of them in the order stated.",
                "roots",
                &dropped_root()
            ),
            "why": { "enum": [Why::FORM, Why::INVALID, Why::LINK] },
            "detail": text(),
            Why::LISTED_AT: text()
        },
        "required": ["used", "dropped"],
        "dependentRequired": { "detail": ["why"], Why::LISTED_AT: ["why"] },
        "if": { "required": ["why"] },
        "then": beside_why()
    })
}

/// Returns the schema of the roots that a profile was read under, of the projects passed over, and of each project with its own roots.
fn roots() -> Value {
    json!({
        "description": "The roots that the graph was read under, each with how it was found, in the order given where roots are given, and otherwise each project's own roots together, the top's first and then each project's in the order of the projects' paths; each root that a project's file states and that is dropped, the codebase holding no file at the path judged for it; each project passed over, with why; and each project with its own roots and those that it dropped.",
        "type": "object",
        "properties": {
            "used": bounded(
                "The roots: how many are named, how many there are, and the first of them in their order.",
                "roots",
                &used_root()
            ),
            "dropped": bounded(
                "The stated roots dropped: how many are named, how many there are, and the first of them in the order of their files' paths and then in the order stated.",
                "roots",
                &dropped_root()
            ),
            "passed_over": bounded(
                "The projects passed over, and each `pyproject.toml` at a path through a link, which founds no project: how many are named, how many there are, and the first of them in the order of their files' paths.",
                "projects",
                &json!({
                    "type": "object",
                    "properties": {
                        "file": text(),
                        "why": { "enum": [Why::FORM, Why::INVALID, Why::LINK] },
                        "detail": text(),
                        Why::LISTED_AT: text()
                    },
                    "required": ["file", "why"],
                    "allOf": [beside_why()]
                })
            ),
            "by_project": bounded(
                "The list by project: how many projects are named, how many there are, and the first of them, the top first and then in the order of their folders' paths, each with its own roots, the roots that it dropped and why it was passed over.",
                "projects",
                &project()
            )
        },
        "required": ["used", "dropped", "passed_over", "by_project"]
    })
}

/// Returns the schema of what a profile's import statements name outside the graph.
fn imports() -> Value {
    json!({
        "description": "What the codebase's import statements name that is no file of it: the external packages that they name, with how many of them are of the standard library and how many statements name one, and the missing imports that they write, each counted by statement.",
        "type": "object",
        "properties": {
            "external": {
                "type": "object",
                "properties": {
                    "statements": from(0),
                    "packages": bounded(
                        "The external packages: how many are named, how many there are, and the first of them, the one that the most statements name first, each with whether its import root is of the standard library.",
                        "names",
                        &json!({
                            "type": "object",
                            "properties": {
                                "name": text(),
                                "statements": from(1),
                                Package::STANDARD_LIBRARY: { "type": "boolean" }
                            },
                            "required": ["name", "statements", Package::STANDARD_LIBRARY]
                        })
                    ),
                    Package::STANDARD_LIBRARY: {
                        "description": "How many of the external packages are of the standard library, and how many statements name one, a statement that names several counted once.",
                        "type": "object",
                        "properties": { "packages": from(0), "statements": from(0) },
                        "required": ["packages", "statements"]
                    }
                },
                "required": ["statements", "packages", Package::STANDARD_LIBRARY]
            },
            "missing": {
                "type": "object",
                "properties": { "statements": from(0), "names": from(0) },
                "required": ["statements", "names"]
            },
            "several": {
                "description": "The module names that several files of the graph bear: how many there are.",
                "type": "object",
                "properties": { "names": from(0) },
                "required": ["names"]
            }
        },
        "required": ["external", "missing", "several"]
    })
}

/// Returns the schema of the cycles that only possible edges close.
fn possible() -> Value {
    json!({
        "description": "The cycles that only possible edges close: how many there are, and the largest when there is one.",
        "type": "object",
        "properties": {
            "count": from(0),
            "largest": { "$ref": "#/$defs/Largest" }
        },
        "required": ["count"],
        "if": { "properties": { "count": { "const": 0 } } },
        "then": { "not": { "required": ["largest"] } },
        "else": { "required": ["largest"] }
    })
}

/// Returns the schema of what of the tree a profile did not read whole.
fn unread() -> Value {
    json!({
        "description": "What of the tree was not read whole: the files that are not admitted, the capped files, of which a part passed a cap and was not read, what the tree holds and the codebase leaves out, and whether the reading of the tree's links is cut at the bound.",
        "type": "object",
        "properties": {
            "not_admitted": { "$ref": "#/$defs/Listed" },
            "capped": { "$ref": "#/$defs/Listed" },
            "left_out": { "$ref": "#/$defs/LeftOut" },
            "cut_at_bound": { "type": "boolean" }
        },
        "required": ["not_admitted", "capped", "left_out", "cut_at_bound"]
    })
}

/// Returns the JSON Schema of a profile, version 1.
#[must_use]
pub fn profile_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("profile.v{PROFILE_VERSION}"),
        "title": "Profile",
        "description": format!("What `profile` returns: what wrote it, which state of the files it read, the graph's digest, how many files of each kind a codebase's graph holds, the roots it was read under with the projects passed over and each project with its own roots, what its import statements name outside it, its cycles at import with the largest of them and those that only possible edges close, what of the tree was not read whole, and the calls whose names their files do not work out. Version {PROFILE_VERSION}."),
        "type": "object",
        "properties": {
            "format_version": { "const": PROFILE_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "revision": { "$ref": "#/$defs/Revision" },
            "digest": digest(),
            "files": { "$ref": "#/$defs/Files" },
            "roots": { "$ref": "#/$defs/Roots" },
            "imports": { "$ref": "#/$defs/Imports" },
            "cycles": { "$ref": "#/$defs/Cycles" },
            "unread": { "$ref": "#/$defs/Unread" },
            "unresolved": unresolved(),
            "impact": impact(),
            "assumed": assumed()
        },
        "required": ["format_version", "producer", "revision", "digest", "files", "roots", "imports", "cycles", "unread", "unresolved"],
        "$defs": {
            "Revision": revision_schema(),
            "Files": {
                "description": "How many files of each kind the graph holds, and how many of them stand at paths through links.",
                "type": "object",
                "properties": { "source": from(0), "test": from(0), "through_links": from(0) },
                "required": ["source", "test", "through_links"]
            },
            "Roots": roots(),
            "Imports": imports(),
            "Cycles": {
                "description": "The graph's cycles at import: the point that they follow the edges up to, how many there are, the largest when there is one, and those that only possible edges close.",
                "type": "object",
                "properties": {
                    "when": { "const": WHEN },
                    "count": from(0),
                    "largest": { "$ref": "#/$defs/Largest" },
                    "possible": { "$ref": "#/$defs/Possible" }
                },
                "required": ["when", "count", "possible"],
                "if": { "properties": { "count": { "const": 0 } } },
                "then": { "not": { "required": ["largest"] } },
                "else": { "required": ["largest"] }
            },
            "Possible": possible(),
            "Largest": listed(
                "The largest cycle: how many of its files are named, how many it holds, and its first files in the order of their paths.",
                2
            ),
            "Unread": unread(),
            "LeftOut": {
                "description": "What the tree holds and the codebase leaves out: the links that are left out, each at a path at which it stands, with why, its nested trees, its environments, and its files whose name ends in `.py` and whose path is no text.",
                "type": "object",
                "properties": {
                    "links": bounded(
                        "The links that are left out: how many are named, how many there are, and the first of them in the order of their written paths, each with why.",
                        "links",
                        &left_link()
                    ),
                    "nested": { "$ref": "#/$defs/Entries" },
                    "environments": { "$ref": "#/$defs/Entries" },
                    "not_text": { "$ref": "#/$defs/Entries" }
                },
                "required": ["links", "nested", "environments", "not_text"]
            },
            "Entries": listed(
                "Entries of the tree that the codebase leaves out: how many are named, how many there are, and the first of them in the order of their written paths.",
                0
            ),
            "Listed": listed(
                "Files that were not read whole: how many are named, how many there are, and the first of them in the order of their paths.",
                0
            )
        }
    })
}
