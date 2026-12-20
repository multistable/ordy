// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls whose names their files do not work out, each with how many tests reach its file, and the graph's digest: as a reader holds them, their JSON value, and how they are read (sections 11 and 12 of `docs/spec/profile.md`).

use serde_json::{Map, Value, json};

use super::listed::Bounded;
use super::parts::{bounded, text};
use super::read::{ProfileError, refuse};

/// The list of the calls not worked out, by its path in a profile.
const UNRESOLVED: &str = "unresolved";

/// A call that loads a module whose name its file does not work out (2.86 of `docs/spec/graph.md`), with how many tests reach its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnresolvedCall {
    /// The path of the file that writes the call.
    pub path: String,
    /// The line that the call starts on: 1 or more.
    pub line: u32,
    /// What is called, as written.
    pub called: String,
    /// How many tests reach the file: those that every change that leaves the file alone owes for the call (12.2 of `docs/spec/profile.md`).
    pub tests: u64,
}

/// Returns `calls` as a JSON value: a list whose items, under `calls`, each hold a `path`, a `line`, what is `called` and how many `tests` reach it.
pub(super) fn value(calls: &Bounded<UnresolvedCall>) -> Value {
    calls.value("calls", |call| {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(call.path));
        fields.insert("line".to_owned(), json!(call.line));
        fields.insert("called".to_owned(), json!(call.called));
        fields.insert("tests".to_owned(), json!(call.tests));
        Value::Object(fields)
    })
}

/// Returns the calls not worked out that `part` states, held together: a list that names its first calls, each with a path and what is called that are not empty, a line of 1 or more and a whole number of tests, in the order of their paths, then of their lines, then of what is called, each once.
pub(super) fn unresolved(
    part: &Map<String, Value>,
) -> Result<Bounded<UnresolvedCall>, ProfileError> {
    let calls = bounded(part, "calls", UNRESOLVED, |call| {
        Some(UnresolvedCall {
            path: text(call, "path")?,
            line: call
                .get("line")?
                .as_u64()
                .and_then(|line| u32::try_from(line).ok())
                .filter(|line| *line >= 1)?,
            called: text(call, "called")?,
            tests: call.get("tests")?.as_u64()?,
        })
    })?;
    let key = |call: &UnresolvedCall| (call.path.clone(), call.line, call.called.clone());
    let ordered = calls
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if key(before) < key(after)));
    if ordered {
        Ok(calls)
    } else {
        Err(refuse(
            UNRESOLVED,
            "calls in the order of their paths, then of their lines, then of what is called, each once",
        ))
    }
}

/// Returns the graph's digest that `fields` state under `digest`: 64 hexadecimal digits in small letters, as `sha256sum` prints a digest.
pub(super) fn digest(fields: &Map<String, Value>) -> Result<String, ProfileError> {
    fields
        .get("digest")
        .and_then(Value::as_str)
        .filter(|digest| {
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
        })
        .map(str::to_owned)
        .ok_or(refuse(
            "digest",
            "64 hexadecimal digits in small letters, as `sha256sum` prints a digest",
        ))
}
