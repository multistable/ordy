// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a record: it ignores a field that it does not know, and refuses a version or a value that it does not know and a record that does not hold together.

use std::fmt;

use serde_json::{Map, Value};

use super::held::held;
use super::parts::{
    accepted, base, configuration, counts, declaration, declared, lines, local_files, masked, paid,
    rule_changes, shown, unaccepted, undecided,
};
use crate::depth::levels;
use crate::version::reads_as;
use crate::{
    Accept, DEPTH, DeclarationFinding, Edge, Finding, Hop, HopWord, IgnoredPath, LocalFile, Mode,
    RECORD_VERSION, Record, RuleRecord, Span, State, Unresolved, Verdict,
};

/// Why a line was not read as a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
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
    /// The record does not hold a statement of section 6 of the page.
    Unheld {
        /// The statement, such as `6.2`.
        statement: &'static str,
        /// The rule's id or the finding's code that does not hold it.
        name: String,
    },
}

impl fmt::Display for RecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson(said) => write!(
                formatter,
                "The line is not JSON: {said}. Give the reader one record on a line."
            ),
            Self::TooDeep => write!(
                formatter,
                "The line nests objects and lists deeper than {DEPTH} levels, and no record does. Give the reader one record on a line."
            ),
            Self::NotAnObject => write!(
                formatter,
                "The line is JSON and not an object. Give the reader one record on a line."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The record states `format_version` {found}, and this reader reads version {RECORD_VERSION}. Read the record with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The record's `{field}` is not {expected}. Give the reader a record of version {RECORD_VERSION}."
            ),
            Self::Unheld { statement, name } => write!(
                formatter,
                "The record does not hold statement {statement} of `docs/spec/record.md`, at `{name}`. Give the reader a record that holds together."
            ),
        }
    }
}

impl std::error::Error for RecordError {}

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
pub(super) const fn refuse(field: &'static str, expected: &'static str) -> RecordError {
    RecordError::Field { field, expected }
}

/// Returns the text at `key` of `fields`, which is never empty.
pub(super) fn text(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<String, RecordError> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err(refuse(field, "a text that is not empty")),
    }
}

/// Returns the text at `key` of `fields` when it is there, which is never empty.
pub(super) fn optional(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Option<String>, RecordError> {
    match fields.get(key) {
        None => Ok(None),
        Some(_) => text(fields, key, field).map(Some),
    }
}

/// Returns the whole number at `key` of `fields`, which is 1 or more.
fn line(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<u64, RecordError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .filter(|number| *number >= 1)
        .ok_or(refuse(field, "a whole number from 1"))
}

/// Returns the whole number at `line` of `fields`, which is 1 or more; none where there is none.
fn stated_line(
    fields: &Map<String, Value>,
    field: &'static str,
) -> Result<Option<u64>, RecordError> {
    let stated = fields.contains_key("line");
    stated.then(|| line(fields, "line", field)).transpose()
}

/// Returns the objects of the list at `key` of `fields`.
fn objects<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Vec<&'a Map<String, Value>>, RecordError> {
    let Some(Value::Array(items)) = fields.get(key) else {
        return Err(refuse(field, "a list"));
    };
    items.iter().map(|item| object(item, field)).collect()
}

/// Returns the object that `item` is, one of the list at `field`.
fn object<'a>(item: &'a Value, field: &'static str) -> Result<&'a Map<String, Value>, RecordError> {
    item.as_object().ok_or(refuse(field, "a list of objects"))
}

/// Returns the part at `key` of `fields`, or JSON's null where there is none, which no part is.
fn part<'a>(fields: &'a Map<String, Value>, key: &str) -> &'a Value {
    fields.get(key).unwrap_or(&Value::Null)
}

/// Returns the value of a set that `named` reads from the text at `key` of `fields`.
fn member<T>(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
    (named, expected): (fn(&str) -> Option<T>, &'static str),
) -> Result<T, RecordError> {
    let given = text(fields, key, field).map_err(|_| refuse(field, expected))?;
    named(&given).ok_or(refuse(field, expected))
}

/// Returns the rule's record that `fields` hold.
fn rule(fields: &Map<String, Value>) -> Result<RuleRecord, RecordError> {
    Ok(RuleRecord {
        id: text(fields, "id", "rules.id")?,
        mode: member(
            fields,
            "mode",
            "rules.mode",
            (Mode::named, "`report` or `hold`"),
        )?,
        holds_possible: match fields.get("possible") {
            None => false,
            Some(Value::String(word)) if word == Mode::Hold.name() => true,
            Some(_) => return Err(refuse("rules.possible", "`hold`, or absent")),
        },
        declared: declared(fields, "rules.declared")?,
        verdict: member(
            fields,
            "verdict",
            "rules.verdict",
            (
                Verdict::named,
                "`kept`, `possibly_broken`, `broken` or `not_judged`",
            ),
        )?,
        counts: counts(fields)?,
        undecided: fields.get("undecided").map(undecided).transpose()?,
        refused: optional(fields, "refused", "rules.refused")?,
        accepted: accepted(fields)?,
        masked: masked(fields)?,
    })
}

/// Returns the hop that `fields` hold.
fn hop(fields: &Map<String, Value>) -> Result<Hop, RecordError> {
    Ok(Hop {
        file: text(fields, "file", "findings.chain.file")?,
        line: stated_line(fields, "findings.chain.line")?,
        imports: text(fields, "imports", "findings.chain.imports")?,
        edge: member(
            fields,
            "edge",
            "findings.chain.edge",
            (Edge::named, "`certain` or `possible`"),
        )?,
        when: member(
            fields,
            "when",
            "findings.chain.when",
            (HopWord::named, "`at import`, `later` or `for types only`"),
        )?,
        mechanism: text(fields, "mechanism", "findings.chain.mechanism")?,
    })
}

/// Returns the finding's record that `fields` hold.
fn finding(fields: &Map<String, Value>) -> Result<Finding, RecordError> {
    let Some(Value::Object(span)) = fields.get("span") else {
        return Err(refuse("findings.span", "an object"));
    };
    let Some(Value::Array(names)) = fields.get("fingerprint") else {
        return Err(refuse("findings.fingerprint", "a list of texts"));
    };
    let fingerprint = names
        .iter()
        .map(|name| {
            name.as_str()
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("findings.fingerprint", "a list of texts"))
        })
        .collect::<Result<Vec<String>, RecordError>>()?;
    Ok(Finding {
        code: text(fields, "code", "findings.code")?,
        mode: member(
            fields,
            "mode",
            "findings.mode",
            (Mode::named, "`report` or `hold`"),
        )?,
        declared: declared(fields, "findings.declared")?,
        verdict: member(
            fields,
            "verdict",
            "findings.verdict",
            (
                |name| {
                    Verdict::named(name).filter(|verdict| {
                        matches!(verdict, Verdict::Broken | Verdict::PossiblyBroken)
                    })
                },
                "`broken` or `possibly_broken`",
            ),
        )?,
        state: member(
            fields,
            "state",
            "findings.state",
            (State::named, "`new`, `owed`, `accepted` or `design`"),
        )?,
        message: text(fields, "message", "findings.message")?,
        span: Span {
            file: text(span, "file", "findings.span.file")?,
            line: stated_line(span, "findings.span.line")?,
        },
        chain: objects(fields, "chain", "findings.chain")?
            .into_iter()
            .map(hop)
            .collect::<Result<_, _>>()?,
        why: optional(fields, "why", "findings.why")?,
        fix: optional(fields, "fix", "findings.fix")?,
        fingerprint,
        cause: fields.get("cause").map(cause).transpose()?,
        ignored_path: fields.get("ignored_path").map(ignored).transpose()?,
        accept: fields.get("accept").map(accept).transpose()?,
    })
}

/// Returns the accept of a finding, `value`: an object of a file, a line, why and an owner.
fn accept(value: &Value) -> Result<Accept, RecordError> {
    let Value::Object(fields) = value else {
        return Err(refuse("findings.accept", "an object"));
    };
    Ok(Accept {
        file: text(fields, "file", "findings.accept.file")?,
        line: line(fields, "line", "findings.accept.line")?,
        why: text(fields, "why", "findings.accept.why")?,
        owner: text(fields, "owner", "findings.accept.owner")?,
    })
}

/// Returns the ignored path of a finding, `value`: an object of a path, a file and a line.
fn ignored(value: &Value) -> Result<IgnoredPath, RecordError> {
    let Value::Object(fields) = value else {
        return Err(refuse("findings.ignored_path", "an object"));
    };
    Ok(IgnoredPath {
        path: text(fields, "path", "findings.ignored_path.path")?,
        file: text(fields, "file", "findings.ignored_path.file")?,
        line: line(fields, "line", "findings.ignored_path.line")?,
    })
}

/// Returns the unresolved calls that a check leaves unchecked, `value`: an
/// object of two whole numbers from 0, `calls` and `files`, none of them
/// in fewer files than one where there is one, and in no more files than
/// calls.
fn unresolved(value: &Value) -> Result<Unresolved, RecordError> {
    let expected = "an object of `calls` and `files`, whole numbers from 0, in no more files than calls and in one at least where there is one";
    let count = |key: &str| value.get(key).and_then(Value::as_u64);
    let (Some(calls), Some(files)) = (count("calls"), count("files")) else {
        return Err(refuse("unresolved", expected));
    };
    if files > calls || (calls > 0) != (files > 0) {
        return Err(refuse("unresolved", expected));
    }
    Ok(Unresolved { calls, files })
}

/// Returns the places of a cause, `value`: whole numbers from 0.
fn cause(value: &Value) -> Result<Vec<u64>, RecordError> {
    let refused = || refuse("findings.cause", "a list of whole numbers from 0");
    value
        .as_array()
        .ok_or_else(refused)?
        .iter()
        .map(|place| place.as_u64().ok_or_else(refused))
        .collect()
}

/// Returns what `part`, a record's `declarations`, holds: its `findings`
/// and its `files`, each a list of one item or more where it holds it, and
/// one of the two at least.
fn declarations(part: &Value) -> Result<(Vec<DeclarationFinding>, Vec<LocalFile>), RecordError> {
    let expected = "an object of `findings` and `files`, each a list of one object or more, one of them at least, or absent";
    let fields = part
        .as_object()
        .filter(|fields| fields.contains_key("findings") || fields.contains_key("files"))
        .ok_or(refuse("declarations", expected))?;
    let findings = match fields.get("findings") {
        None => Vec::new(),
        Some(Value::Array(items)) if !items.is_empty() => items
            .iter()
            .map(declaration)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(refuse("declarations.findings", expected)),
    };
    let files = fields.get("files").map(local_files).transpose()?;
    Ok((findings, files.unwrap_or_default()))
}

impl Record {
    /// Reads `line`, one record, with or without its line feed.
    ///
    /// The reader ignores every field that it does not know, refuses a
    /// line that nests deeper than [`DEPTH`] first of all, a
    /// record whose `format_version` is not [`RECORD_VERSION`] in its plain
    /// spelling before it reads any other field, refuses a value outside those that the page
    /// lists for a field, and refuses a record that does not hold together
    /// as section 6 of `docs/spec/record.md` says, of what it names and of what it counts. The version is read in its
    /// plain spelling alone, so `1` is version 1, and `1.0`, `1e0` and the
    /// text `"1"` are not. The rules
    /// named are returned in the order of their ids, and the findings in the order
    /// of their codes and then their fingerprints, whatever order the record
    /// gave them in.
    ///
    /// # Errors
    ///
    /// A [`RecordError`] that says what the line is and what to give instead.
    pub fn read(line: &str) -> Result<Self, RecordError> {
        if levels(line) > DEPTH {
            return Err(RecordError::TooDeep);
        }
        let value: Value =
            serde_json::from_str(line).map_err(|said| RecordError::NotJson(said.to_string()))?;
        let Value::Object(fields) = value else {
            return Err(RecordError::NotAnObject);
        };
        let version = fields.get("format_version");
        if !reads_as(version, RECORD_VERSION) {
            let found = version.map_or_else(|| "nothing".to_owned(), Value::to_string);
            return Err(RecordError::UnknownVersion(found));
        }
        let producer = text(&fields, "producer", "producer")?;
        let commit = text(&fields, "commit", "commit")?;
        let working = match fields.get("working") {
            None => false,
            Some(Value::Bool(true)) => true,
            Some(_) => return Err(refuse("working", "`true`, or absent")),
        };
        let base = fields.get("base").map(base).transpose()?;
        let configuration = fields.get("configuration").map(configuration).transpose()?;
        let (mut declarations, local_files) = match fields.get("declarations") {
            None => (Vec::new(), Vec::new()),
            Some(part) => declarations(part)?,
        };
        let refuses = fields
            .get("refuses")
            .and_then(Value::as_bool)
            .ok_or(refuse("refuses", "`true` or `false`"))?;
        let rules = shown(part(&fields, "rules"), "rules", "rules", |item| {
            object(item, "rules").and_then(rule)
        })?;
        let findings = shown(part(&fields, "findings"), "findings", "findings", |item| {
            object(item, "findings").and_then(finding)
        })?;
        declarations
            .sort_by(|one, other| (&one.code, &one.message).cmp(&(&other.code, &other.message)));
        let owed = fields
            .get("owed")
            .map(|part| {
                shown(part, "findings", "owed", |item| {
                    object(item, "owed").and_then(finding)
                })
            })
            .transpose()?;
        let unaccepted = unaccepted(&fields)?;
        let paid = fields
            .get("paid")
            .map(|part| shown(part, "paid", "paid", paid))
            .transpose()?;
        let profile = fields.get("profile").map(lines).transpose()?;
        let rule_changes = fields.get("rule_changes").map(rule_changes).transpose()?;
        let unresolved = fields.get("unresolved").map(unresolved).transpose()?;
        let record = Self {
            producer,
            commit,
            working,
            refuses,
            base,
            configuration,
            local_files,
            rules: rules.ordered(|rule| rule.id.clone()),
            findings: findings.ordered(|found| (found.code.clone(), found.fingerprint.clone())),
            declarations,
            rule_changes,
            owed,
            unaccepted,
            paid,
            profile,
            unresolved,
        };
        held(&record)?;
        Ok(record)
    }
}
