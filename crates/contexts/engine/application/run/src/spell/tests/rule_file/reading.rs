// SPDX-License-Identifier: MIT OR Apache-2.0
//! One text of a rule file as the engine reads it, given as JSON's values: read, refused for its shape, or refused for what no schema states.

use std::collections::BTreeMap;

use declarations::{Entry, Reason, Table, Templated, Value, read, read_local};
use graph::{Builder, Graph};
use ports::{MemoryProjects, Tool};
use serde_json::{Map, Value as Json};

use crate::check::{Unjudged, held, local};
use crate::impact;

/// What the engine says of a rule file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Said {
    /// It is read.
    Read,
    /// It is refused for its shape: for what a schema states.
    Shape(String),
    /// It is refused for what section 10 of the page puts outside a schema.
    Outside(String),
}

/// Returns `json`, a file's top, as the document that a reader of TOML makes of it, each key and each value of a list on a line of its own; `null`, which TOML has none of, stands for a date.
pub(super) fn document(json: &Map<String, Json>) -> Table {
    table(json, &mut 1)
}

/// Returns `json` as a table, each key on the line after `line`.
fn table(json: &Map<String, Json>, line: &mut u32) -> Table {
    let starts = *line;
    let entries = json.iter().map(|(key, held)| {
        *line += 1;
        Entry {
            key: key.clone(),
            line: *line,
            value: value(held, line),
        }
    });
    let entries = entries.collect();
    Table {
        line: starts,
        entries,
    }
}

/// Returns `json` as a value of a document, the values of a list each on the line after `line`.
fn value(json: &Json, line: &mut u32) -> Value {
    match json {
        Json::Null => Value::Other("a date or a time"),
        Json::Bool(flag) => Value::Boolean(*flag),
        Json::Number(number) => number
            .as_i64()
            .map_or(Value::Other("a float"), Value::Whole),
        Json::String(text) => Value::Text(text.clone()),
        Json::Array(items) => {
            let items = items.iter().map(|item| {
                *line += 1;
                (*line, value(item, line))
            });
            Value::List(items.collect())
        }
        Json::Object(held) => Value::Table(table(held, line)),
    }
}

/// Returns `json` as the table of a tool, each number and each date as TOML writes it.
fn tool(json: &Map<String, Json>) -> Tool {
    fn value(json: &Json) -> ports::Value {
        match json {
            Json::Null => ports::Value::Written("2026-01-01".to_owned()),
            Json::Bool(flag) => ports::Value::Boolean(*flag),
            Json::Number(number) => ports::Value::Written(number.to_string()),
            Json::String(text) => ports::Value::Text(text.clone()),
            Json::Array(items) => ports::Value::List(items.iter().map(value).collect()),
            Json::Object(held) => ports::Value::Table(tool(held)),
        }
    }
    let held: BTreeMap<String, ports::Value> = json
        .iter()
        .map(|(key, held)| (key.clone(), value(held)))
        .collect();
    held
}

/// Returns whether `reason`, why a declaration is refused, is one that a schema states.
const fn shaped(reason: &Reason) -> bool {
    match reason {
        Reason::UnknownKey { .. }
        | Reason::Shape { .. }
        | Reason::Lacks { .. }
        | Reason::Id { .. }
        | Reason::Reserved { .. }
        | Reason::Empty { .. }
        | Reason::Unknown { .. }
        | Reason::Version { .. }
        | Reason::RootAlone { .. }
        | Reason::Marked { .. }
        | Reason::Template(Templated::Name { .. } | Templated::Limit { .. }) => true,
        Reason::SameId { .. }
        | Reason::Selector { .. }
        | Reason::Universe
        | Reason::TwoUniverses
        | Reason::PossibleUnderReport
        | Reason::Match { .. }
        | Reason::Name { .. }
        | Reason::Layer { .. }
        | Reason::Consumer { .. }
        | Reason::Twice { .. }
        | Reason::Ends { .. }
        | Reason::Template(
            Templated::Undeclared { .. }
            | Templated::Unapplied { .. }
            | Templated::Replaces { .. }
            | Templated::Loosens { .. },
        ) => false,
    }
}

/// Returns what the engine said where it refused a declaration for `reason`.
fn refused(reason: &Reason) -> Said {
    let why = reason.to_string();
    if shaped(reason) {
        Said::Shape(why)
    } else {
        Said::Outside(why)
    }
}

/// Returns what the engine says of `json`, the top of a configuration, read as a check reads an `ordy.toml`: the whole of it, and its policy.
pub(super) fn configuration(json: &Map<String, Json>) -> Said {
    let bytes = b"an ordy.toml".to_vec();
    let read_here = document(json);
    let mut projects =
        MemoryProjects::default().with_document(&bytes, &[], Ok(Some(read_here.clone())));
    match json.get("impact") {
        Some(Json::Object(policy)) => {
            projects = projects
                .with_document(&bytes, &["impact"], Ok(Some(document(policy))))
                .with_table(&bytes, &["impact"], tool(policy));
        }
        Some(_) => {
            let no_table = ports::NoDocument {
                line: 1,
                why: "`impact` is no table".to_owned(),
            };
            projects = projects.with_document(&bytes, &["impact"], Err(no_table));
        }
        None => {}
    }
    let read_whole = match held(&projects, (Some(bytes), None), "") {
        Ok(read_whole) => read_whole,
        Err(Unjudged::InvalidConfiguration { why, .. }) => {
            return match read(&read_here, "ordy.toml") {
                Err(fault) => refused(&fault.reason),
                Ok(_) => Said::Shape(why.to_string()),
            };
        }
        Err(other) => return Said::Shape(format!("{other:?}")),
    };
    let Some((_, Some((policy, paths)), _, _)) = read_whole else {
        return Said::Read;
    };
    let empty = Builder::default().freeze().unwrap();
    match impact::policy("ordy.toml", (&policy, &paths), &Graph::of(&empty)) {
        Ok(_) => Said::Read,
        Err(Unjudged::InvalidConfiguration { why, .. }) => {
            let why = why.to_string();
            let outside = [
                "writes no selector",
                "no path, folder or glob",
                "beside `as",
            ];
            if outside.iter().any(|said| why.contains(said)) {
                Said::Outside(why)
            } else {
                Said::Shape(why)
            }
        }
        Err(other) => Said::Shape(format!("{other:?}")),
    }
}

/// Returns what the engine says of `json`, the top of a local file.
pub(super) fn beneath(json: &Map<String, Json>) -> Said {
    let read_here = document(json);
    match (
        local(&read_here, "shop/ordy.toml"),
        read_local(&read_here, "shop/ordy.toml"),
    ) {
        (Ok(_), _) => Said::Read,
        (Err(_), Err(fault)) => refused(&fault.reason),
        (Err(other), Ok(_)) => Said::Shape(format!("{other:?}")),
    }
}
