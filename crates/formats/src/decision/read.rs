// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a decision's record: it ignores a field that it does not know, and refuses a version or a value that it does not know and a record that does not hold together.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::{Map, Value};

use super::digest;
use crate::depth::levels;
use crate::impact::RECORDED;
use crate::version::reads_as;
use crate::{
    DECISION_VERSION, DEPTH, Decided, Decision, Edge, Hop, HopWord, Link, Tested, TestedBy,
    Unnarrowed, UnnarrowedBy,
};

/// Why a line was not read as a decision's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionError {
    /// The line is not JSON, as the parser's own words say.
    NotJson(String),
    /// The line is JSON and not an object.
    NotAnObject,
    /// The line nests objects and lists deeper than [`DEPTH`] levels; its version was not read.
    TooDeep,
    /// The record's `format_version` is not the one this reader reads; it holds what the record gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or does not hold what the format gives it.
    Field {
        /// The field, by its path in the record.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
    /// The record does not hold statement 9.4 of the page.
    Unheld {
        /// What does not hold: the decision's word, `digests`, or a path.
        name: String,
        /// What the statement asks there, in plain words.
        expected: &'static str,
    },
}

impl fmt::Display for DecisionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson(said) => write!(
                formatter,
                "The line is not JSON: {said}. Give the reader one decision's record on a line."
            ),
            Self::TooDeep => write!(
                formatter,
                "The line nests objects and lists deeper than {DEPTH} levels, and no decision's record does. Give the reader one decision's record on a line."
            ),
            Self::NotAnObject => write!(
                formatter,
                "The line is JSON and not an object. Give the reader one decision's record on a line."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The decision's record states `format_version` {found}, and this reader reads version {DECISION_VERSION}. Read the record with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The decision's record's `{field}` is not {expected}. Give the reader a decision's record of version {DECISION_VERSION}."
            ),
            Self::Unheld { name, expected } => write!(
                formatter,
                "The decision's record does not hold statement 9.4 of `docs/spec/record.md` at `{name}`, where {expected}. Give the reader a record that holds together."
            ),
        }
    }
}

impl std::error::Error for DecisionError {}

/// What the reader expects of a text.
const TEXT: &str = "a text that is not empty";

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn refuse(field: &'static str, expected: &'static str) -> DecisionError {
    DecisionError::Field { field, expected }
}

/// Returns the refusal of statement 9.4 at `name`, where it asks `expected`.
fn unheld(name: &str, expected: &'static str) -> DecisionError {
    DecisionError::Unheld {
        name: name.to_owned(),
        expected,
    }
}

/// Returns the text at `key` of `fields`, which is never empty.
fn text(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<String, DecisionError> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err(refuse(field, TEXT)),
    }
}

/// Returns the objects of the list at `key` of `fields`, or none where the record does not give it.
fn objects<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Option<Vec<&'a Map<String, Value>>>, DecisionError> {
    let items = match fields.get(key) {
        None => return Ok(None),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(refuse(field, "a list of objects")),
    };
    items
        .iter()
        .map(|item| item.as_object().ok_or(refuse(field, "a list of objects")))
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Returns the word of a set that `named` reads from the text at `key` of `fields`.
fn member<T>(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
    (named, expected): (fn(&str) -> Option<T>, &'static str),
) -> Result<T, DecisionError> {
    let given = text(fields, key, field).map_err(|_| refuse(field, expected))?;
    named(&given).ok_or(refuse(field, expected))
}

/// Returns the texts of the list at `key` of `fields`, none where the record does not give it.
fn texts(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Vec<String>, DecisionError> {
    let expected = "a list of texts that are not empty";
    match fields.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                let text = item.as_str().filter(|text| !text.is_empty());
                text.map(str::to_owned).ok_or(refuse(field, expected))
            })
            .collect(),
        Some(_) => Err(refuse(field, expected)),
    }
}

/// Returns the hop of a chain that `fields` hold: one that a recording
/// shows where its mechanism is `recorded`, refused where it holds a `line`
/// or a hop word; any other hop is an edge, and is refused where it holds
/// no `when`.
fn link(fields: &Map<String, Value>) -> Result<Link, DecisionError> {
    let file = text(fields, "file", "tests.chain.file")?;
    let imports = text(fields, "imports", "tests.chain.imports")?;
    let mechanism = text(fields, "mechanism", "tests.chain.mechanism")?;
    let edge: (fn(&str) -> Option<Edge>, _) = (Edge::named, "`certain` or `possible`");
    let edge = member(fields, "edge", "tests.chain.edge", edge)?;
    if mechanism == RECORDED {
        if fields.contains_key("line") || fields.contains_key("when") {
            let expected = "a use that a recording shows, with neither `line` nor `when`";
            return Err(refuse("tests.chain", expected));
        }
        return Ok(Link::Recorded { file, imports });
    }
    let line = match fields.get("line") {
        None => None,
        Some(line) => Some(
            line.as_u64()
                .filter(|line| *line > 0)
                .ok_or(refuse("tests.chain.line", "a whole number from 1"))?,
        ),
    };
    let when: (fn(&str) -> Option<HopWord>, _) =
        (HopWord::named, "`at import`, `later` or `for types only`");
    let when = member(fields, "when", "tests.chain.when", when)?;
    Ok(Link::Edge(Hop {
        file,
        line,
        imports,
        edge,
        when,
        mechanism,
    }))
}

/// Returns the test's record that `fields` hold.
fn tested(fields: &Map<String, Value>) -> Result<Tested, DecisionError> {
    let chain = objects(fields, "chain", "tests.chain")?
        .map(|hops| hops.into_iter().map(link).collect::<Result<Vec<_>, _>>())
        .transpose()?;
    Ok(Tested {
        path: text(fields, "path", "tests.path")?,
        by: member(
            fields,
            "by",
            "tests.by",
            (
                TestedBy::named,
                "`changed`, `reached`, `recorded`, `unrecorded` or `stage`",
            ),
        )?,
        says: text(fields, "says", "tests.says")?,
        chain,
    })
}

/// Returns the ground that `fields` hold.
fn unnarrowed(fields: &Map<String, Value>) -> Result<Unnarrowed, DecisionError> {
    Ok(Unnarrowed {
        by: member(
            fields,
            "by",
            "grounds.by",
            (
                UnnarrowedBy::named,
                "`input`, `unparsed`, `unread`, `recorded`, `stage`, `ceiling`, `unrecorded` or `asked`",
            ),
        )?,
        says: text(fields, "says", "grounds.says")?,
        paths: texts(fields, "paths", "grounds.paths")?,
    })
}

/// Returns the paths of the list `suite` of `fields`, each a text that is not empty, where the record gives it.
fn suite(fields: &Map<String, Value>) -> Result<Option<Vec<String>>, DecisionError> {
    match fields.get("suite") {
        None => Ok(None),
        Some(_) => texts(fields, "suite", "suite").map(Some),
    }
}

/// Returns each path that the object `digests` of `fields` maps, with the
/// 32 bytes of the SHA-256 that it maps the path to, where the record gives
/// it.
fn digests(fields: &Map<String, Value>) -> Result<Option<Digests>, DecisionError> {
    let expected =
        "an object that maps paths, each to a SHA-256 as 64 hexadecimal digits in small letters";
    let given = match fields.get("digests") {
        None => return Ok(None),
        Some(Value::Object(given)) => given,
        Some(_) => return Err(refuse("digests", expected)),
    };
    given
        .iter()
        .map(|(path, written)| {
            let read = written.as_str().and_then(digest::read);
            read.map(|digest| (path.clone(), digest))
                .ok_or(refuse("digests", expected))
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Each path of `changed` at which a working tree's answer read bytes, with the 32 bytes of their SHA-256.
type Digests = BTreeMap<String, [u8; 32]>;

/// What 9.4 asks of the paths of a list of test files, each refused where
/// it does not hold: that each names a file, that none is a `conftest.py`,
/// and that none stands twice.
type AskedOfTests = [&'static str; 3];

/// What 9.4 asks of the paths of the tests, of a decision or owed at least.
const TESTS: AskedOfTests = [
    "each test's path names a file",
    "no test's path is a `conftest.py`",
    "no two tests have one path",
];

/// What 9.4 asks of the paths of `suite`.
const SUITE: AskedOfTests = [
    "each path of `suite` names a file",
    "no path of `suite` is a `conftest.py`",
    "no path stands twice in `suite`",
];

/// Returns the first of what `asked` says that `paths`, the paths of a list
/// of test files, do not hold, at the path where it fails.
fn held_as_tests<'a>(
    paths: impl IntoIterator<Item = &'a str>,
    [names, conftest, once]: AskedOfTests,
) -> Result<(), DecisionError> {
    let mut seen = BTreeSet::new();
    for path in paths {
        if !names_a_file(path) {
            return Err(unheld(path, names));
        }
        if path.rsplit('/').next() == Some("conftest.py") {
            return Err(unheld(path, conftest));
        }
        if !seen.insert(path) {
            return Err(unheld(path, once));
        }
    }
    Ok(())
}

/// Returns whether `path` names a file: no part of it, between its `/`, is empty, `.` or `..`.
fn names_a_file(path: &str) -> bool {
    path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// Returns the decision that `word`, `tests` and `grounds` make, with the
/// tests owed `at_least` where it is everything, a narrowed one ignoring
/// them; or the refusal of statement 9.4 where they do not hold together.
fn decided(
    word: &str,
    tests: Option<Vec<Tested>>,
    grounds: Option<Vec<Unnarrowed>>,
    at_least: Option<Vec<Tested>>,
) -> Result<Decided, DecisionError> {
    match (word, tests, grounds) {
        ("narrowed", Some(tests), None) => Ok(Decided::Narrowed(tests)),
        ("everything", None, Some(grounds)) if !grounds.is_empty() => {
            Ok(Decided::Everything { grounds, at_least })
        }
        ("narrowed", _, _) => Err(unheld(
            word,
            "a decision `narrowed` has `tests` and no `grounds`",
        )),
        (_, _, _) => Err(unheld(
            word,
            "a decision `everything` has `grounds`, one at least, and no `tests`",
        )),
    }
}

/// Returns the first statement of 9.4 that a record does not hold, with
/// the path where it fails, in this order: the paths of `changed`; then
/// `digests`, which a record holds only where its head is `working`, and
/// whose paths are each of `changed`; then the paths of `suite`; then those
/// of the tests of `decided`, or of those owed at least where it is
/// everything.
fn held(
    (changed, working, digests): (&[String], bool, Option<&Digests>),
    suite: Option<&[String]>,
    decided: &Decided,
) -> Result<(), DecisionError> {
    let mut seen = BTreeSet::new();
    for path in changed {
        if !names_a_file(path) {
            return Err(unheld(path, "each path of `changed` names a file"));
        }
        if !seen.insert(path.as_str()) {
            return Err(unheld(path, "no path stands twice in `changed`"));
        }
    }
    if let Some(digests) = digests {
        if !working {
            let expected = "a record that holds `digests` is `working`";
            return Err(unheld("digests", expected));
        }
        if let Some(path) = digests.keys().find(|path| !seen.contains(path.as_str())) {
            return Err(unheld(
                path,
                "each path of `digests` is a path of `changed`",
            ));
        }
    }
    if let Some(suite) = suite {
        held_as_tests(suite.iter().map(String::as_str), SUITE)?;
    }
    let tests = match decided {
        Decided::Narrowed(tests)
        | Decided::Everything {
            at_least: Some(tests),
            ..
        } => tests,
        Decided::Everything { at_least: None, .. } => return Ok(()),
    };
    held_as_tests(tests.iter().map(|test| test.path.as_str()), TESTS)
}

/// Returns the paths of the list `changed` of `fields`, each a text that is not empty.
fn changed(fields: &Map<String, Value>) -> Result<Vec<String>, DecisionError> {
    let Some(Value::Array(paths)) = fields.get("changed") else {
        return Err(refuse("changed", "a list of texts that are not empty"));
    };
    paths
        .iter()
        .map(|path| {
            path.as_str()
                .filter(|path| !path.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("changed", "a list of texts that are not empty"))
        })
        .collect()
}

impl Decision {
    /// Reads `line`, one decision's record, with or without its line feed.
    ///
    /// The reader ignores every field that it does not know. It refuses, in
    /// this order: a line that nests deeper than [`DEPTH`]; a record whose
    /// `format_version` is not [`DECISION_VERSION`] in its plain spelling,
    /// before it reads any other field, so `0` is version 0 and `0.0`, `-0`
    /// and the text `"0"` are not; a field that is missing or holds a value
    /// outside those that the page lists for it, field by field in the
    /// page's order; and a record that does not hold together as 9.4 of
    /// `docs/spec/record.md` says, its decision's word first, then
    /// `changed`, then `digests`, then `suite`, then its tests. The changed
    /// paths, the suite and the tests are returned in the order of their
    /// paths, and the grounds in the order of their words and then of what
    /// they say, whatever order the record gave them in.
    ///
    /// # Errors
    ///
    /// A [`DecisionError`] that says what the line is and what to give instead.
    pub fn read(line: &str) -> Result<Self, DecisionError> {
        if levels(line) > DEPTH {
            return Err(DecisionError::TooDeep);
        }
        let value: Value =
            serde_json::from_str(line).map_err(|said| DecisionError::NotJson(said.to_string()))?;
        let Value::Object(fields) = value else {
            return Err(DecisionError::NotAnObject);
        };
        let version = fields.get("format_version");
        if !reads_as(version, DECISION_VERSION) {
            let found = version.map_or_else(|| "nothing".to_owned(), Value::to_string);
            return Err(DecisionError::UnknownVersion(found));
        }
        let producer = text(&fields, "producer", "producer")?;
        let base = text(&fields, "base", "base")?;
        let commit = text(&fields, "commit", "commit")?;
        let mut changed = changed(&fields)?;
        let working = match fields.get("working") {
            None => false,
            Some(Value::Bool(working)) => *working,
            Some(_) => return Err(refuse("working", "`true` or `false`")),
        };
        let digests = digests(&fields)?;
        let recording = match fields.get("recording") {
            None => None,
            Some(_) => Some(text(&fields, "recording", "recording")?),
        };
        let word = text(&fields, "decision", "decision")
            .ok()
            .filter(|word| matches!(word.as_str(), "narrowed" | "everything"))
            .ok_or(refuse("decision", "`narrowed` or `everything`"))?;
        let mut suite = suite(&fields)?;
        let tests = objects(&fields, "tests", "tests")?
            .map(|tests| tests.into_iter().map(tested).collect::<Result<Vec<_>, _>>())
            .transpose()?;
        let grounds = objects(&fields, "grounds", "grounds")?
            .map(|grounds| {
                grounds
                    .into_iter()
                    .map(unnarrowed)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let at_least = objects(&fields, "at_least", "at_least")?
            .map(|tests| tests.into_iter().map(tested).collect::<Result<Vec<_>, _>>())
            .transpose()?;
        let mut decided = decided(&word, tests, grounds, at_least)?;
        held(
            (&changed, working, digests.as_ref()),
            suite.as_deref(),
            &decided,
        )?;
        changed.sort();
        if let Some(suite) = &mut suite {
            suite.sort();
        }
        let by_path = |one: &Tested, other: &Tested| one.path.cmp(&other.path);
        match &mut decided {
            Decided::Narrowed(tests) => tests.sort_by(by_path),
            Decided::Everything { grounds, at_least } => {
                grounds.sort();
                if let Some(tests) = at_least {
                    tests.sort_by(by_path);
                }
            }
        }
        Ok(Self {
            producer,
            base,
            commit,
            working,
            changed,
            digests,
            recording,
            suite,
            decided,
        })
    }
}
