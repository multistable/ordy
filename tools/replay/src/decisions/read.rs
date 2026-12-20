// SPDX-License-Identifier: MIT OR Apache-2.0
//! The readers of the two sides: the oracle's decisions after a first line that counts them, and a file of decisions' records, each record read by `formats::Decision::read`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use formats::{Decided, Decision, RecordingGiven};
use serde_json::{Map, Value};

use super::paths::Paths;
use crate::Unread;
use crate::answers::lines;

/// The format that the first line of the oracle's decisions names.
pub const FORMAT: &str = "oracle.decisions";

/// The version of that format that this reader reads.
pub const VERSION: u64 = 0;

/// A change, named by the revision that it is measured from and its commit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Change {
    /// The revision that the change is measured from: the first commit of
    /// the `base.commits` of a decision's record, or of a line of a decision
    /// not made.
    pub base: String,
    /// The revision that the change ends at.
    pub commit: String,
}

impl fmt::Display for Change {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.base, self.commit)
    }
}

/// What a decision selects, as a comparison reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selected {
    /// Every test.
    Everything,
    /// The tests that the decision lists, each by the number of its path.
    Narrowed(BTreeSet<usize>),
}

/// One side's decision of a change, as a comparison reads it: what it read of the change, the recording it was given, and what it selects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The number of each changed path, in the order of the paths, as `formats::Decision::read` gives them: two sides that read the same paths hold the same list.
    pub changed: Vec<usize>,
    /// The recording that the side was given, by its name and its commit, when it was given one.
    pub recording: Option<RecordingGiven>,
    /// Whether the side decided the working tree over the commit, rather
    /// than the commit itself.
    pub working: bool,
    /// What the decision selects.
    pub selected: Selected,
}

/// One side's decisions, by the change that each decides.
pub type Side = BTreeMap<Change, Answer>;

/// The oracle's answers: its decisions, and each decision that it could not make, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Oracle {
    /// Each decision that the oracle made.
    pub decisions: Side,
    /// Each change that the oracle could not decide, with what it said, in the order of the changes.
    pub unmade: Vec<(Change, String)>,
}

/// Returns `decision` as a comparison reads it, each path numbered in `paths`, and the change that it decides.
fn answer(decision: Decision, paths: &mut Paths) -> (Change, Answer) {
    let changed: Vec<usize> = decision
        .changed
        .iter()
        .map(|path| paths.number(path))
        .collect();
    let selected = match &decision.decided {
        Decided::Everything { .. } => Selected::Everything,
        Decided::Narrowed(tests) => {
            Selected::Narrowed(tests.iter().map(|test| paths.number(&test.path)).collect())
        }
    };
    let change = Change {
        base: decision.base.commits.into_iter().next().unwrap_or_default(),
        commit: decision.commit,
    };
    let answer = Answer {
        changed,
        recording: decision.recording,
        working: decision.working,
        selected,
    };
    (change, answer)
}

/// Returns the refusal at `line` of a change that a line above already decides.
fn twice(line: usize, change: &Change) -> Unread {
    Unread::at(
        line,
        format!(
            "The decision of the base `{}` and the commit `{}` has a second line, and a side answers one change once.",
            change.base, change.commit
        ),
    )
}

/// Returns the text at `key` of `fields`, which is never empty, or a refusal at `line`.
fn text(fields: &Map<String, Value>, key: &str, line: usize) -> Result<String, Unread> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err(Unread::at(
            line,
            format!("`{key}` is not a text that is not empty."),
        )),
    }
}

/// Returns the first commit of the base at `base` of `fields`, a base as a decision's record holds it, which is never empty, or a refusal at `line`.
fn first_commit(fields: &Map<String, Value>, line: usize) -> Result<String, Unread> {
    let commits = fields.get("base").and_then(|base| base.get("commits"));
    match commits
        .and_then(Value::as_array)
        .and_then(|commits| commits.first())
    {
        Some(Value::String(commit)) if !commit.is_empty() => Ok(commit.clone()),
        Some(_) | None => Err(Unread::at(
            line,
            "`base` is not a base whose `commits` names a merge base first, as a decision's record holds one.",
        )),
    }
}

/// Returns the change and what the oracle said of a decision that it could not make, where the line at `number`, `line`, is an object that holds `failed`, whatever else it holds; none where it holds no `failed`.
///
/// `failed` is read before the line is read as a decision's record, as the
/// verdicts' reader reads `error` first, so that a line that also holds a
/// whole decision is never compared as one made.
fn unmade(line: &str, number: usize) -> Result<Option<(Change, String)>, Unread> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(line) else {
        return Ok(None);
    };
    if !fields.contains_key("failed") {
        return Ok(None);
    }
    let change = Change {
        base: first_commit(&fields, number)?,
        commit: text(&fields, "commit", number)?,
    };
    Ok(Some((change, text(&fields, "failed", number)?)))
}

/// Returns how many lines the first line, `line` at `number`, says follow it.
fn header(line: &str, number: usize) -> Result<u64, Unread> {
    let fields = match serde_json::from_str::<Value>(line) {
        Ok(Value::Object(fields)) => fields,
        Ok(_) | Err(_) => Map::new(),
    };
    let format = fields.get("format").and_then(Value::as_str);
    let version = fields.get("version").and_then(Value::as_u64);
    if format != Some(FORMAT) || version != Some(VERSION) {
        return Err(Unread::at(
            number,
            format!(
                "The first line is not the header of `{FORMAT}` at version {VERSION}, so the file is not a file of an oracle's decisions that this reader reads."
            ),
        ));
    }
    fields
        .get("decisions")
        .and_then(Value::as_u64)
        .ok_or(Unread::at(
            number,
            "The header does not say how many lines follow it: `decisions` is a whole number.",
        ))
}

/// Reads `text`, the oracle's decisions: a first line that names the format and counts the lines that follow it, then a decision's record on each line, or a line that names a change by its `base` and `commit`, as a decision's record does, and says in `failed` why the oracle could not decide it, which is a decision not made whatever else it holds.
///
/// Each path is numbered in `paths`, which the records' reader shares.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not of the format: no header, a
/// header of another format or version, or one that does not count the
/// lines; a line that holds `failed` and does not name its change and say
/// why; a line that holds no `failed` and is not a decision's record, as
/// `formats::Decision::read` refuses it; a change that a line above already
/// answers; then at the header, for a file that does not hold as many lines
/// as the header says.
pub fn oracle(text: &str, paths: &mut Paths) -> Result<Oracle, Unread> {
    let mut found = lines(text);
    let Some((first, line)) = found.next() else {
        return Err(Unread::at(1, "The file holds no line, and so no header."));
    };
    let counted = header(line, first)?;
    let mut read = Oracle {
        decisions: Side::new(),
        unmade: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    let mut held = 0_u64;
    for (number, line) in found {
        held += 1;
        let change = if let Some((change, said)) = unmade(line, number)? {
            read.unmade.push((change.clone(), said));
            change
        } else {
            let decision =
                Decision::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
            let (change, answer) = answer(decision, paths);
            read.decisions.insert(change.clone(), answer);
            change
        };
        if !seen.insert(change.clone()) {
            return Err(twice(number, &change));
        }
    }
    if held != counted {
        return Err(Unread::at(
            first,
            format!(
                "The header says that {counted} lines follow it, and {held} do, so the file is not whole."
            ),
        ));
    }
    read.unmade.sort();
    Ok(read)
}

/// Reads `text`, a file of decisions' records, one on each line that holds something, each read by `formats::Decision::read` and each path numbered in `paths`.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a decision's record, or
/// that decides a change that a line above already decides.
pub fn records(text: &str, paths: &mut Paths) -> Result<Side, Unread> {
    let mut side = Side::new();
    for (number, line) in lines(text) {
        let decision =
            Decision::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        let (change, answer) = answer(decision, paths);
        if side.contains_key(&change) {
            return Err(twice(number, &change));
        }
        side.insert(change, answer);
    }
    Ok(side)
}
