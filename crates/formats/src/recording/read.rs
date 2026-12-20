// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a recording: it ignores a field that it does not know, and refuses a version or a value that it does not know and a recording that does not hold together.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Value};

use super::recorded::{
    Actor, DEPRECATED_RECORDING_VERSION, RECORDING_VERSION, Ran, Recording, Use, Used,
};
use crate::DEPTH;
use crate::depth::levels;
use crate::version::reads_as;

/// Why the bytes of a recording were not read as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordingError {
    /// The bytes are not UTF-8.
    NotText,
    /// The bytes hold no line.
    Empty,
    /// A line nests objects and lists deeper than [`DEPTH`] levels; nothing else of it was read.
    TooDeep {
        /// The line, counted from 1.
        line: usize,
    },
    /// A line is not JSON, as the parser's own words say.
    NotJson {
        /// The line, counted from 1.
        line: usize,
        /// What the parser said.
        said: String,
    },
    /// A line is JSON and not an object.
    NotAnObject {
        /// The line, counted from 1.
        line: usize,
    },
    /// The first line's `format_version` is neither of the two that this reader reads; it holds what the line gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or does not hold what the format gives it.
    Field {
        /// The line, counted from 1.
        line: usize,
        /// The field, by its path in the line.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
    /// A line does not hold together with the others: a use names a place that `actors` does not hold, or a path stands on an earlier line too.
    Unheld {
        /// The line, counted from 1.
        line: usize,
        /// What does not hold: the path, or the place.
        name: String,
        /// What section 6 of the page asks there, in plain words.
        expected: &'static str,
    },
}

impl fmt::Display for RecordingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let give = format!("Give the reader a recording of version {RECORDING_VERSION}.");
        match self {
            Self::NotText => write!(formatter, "The recording is not UTF-8. {give}"),
            Self::Empty => write!(formatter, "The recording holds no line. {give}"),
            Self::TooDeep { line } => write!(
                formatter,
                "Line {line} of the recording nests objects and lists deeper than {DEPTH} levels, and no line of a recording does. {give}"
            ),
            Self::NotJson { line, said } => write!(
                formatter,
                "Line {line} of the recording is not JSON: {said}. {give}"
            ),
            Self::NotAnObject { line } => write!(
                formatter,
                "Line {line} of the recording is JSON and not an object. {give}"
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The recording states `format_version` {found}, and this reader reads version {RECORDING_VERSION}, and version {DEPRECATED_RECORDING_VERSION}, deprecated. Read the recording with a reader of its own version."
            ),
            Self::Field {
                line,
                field,
                expected,
            } => write!(
                formatter,
                "The `{field}` of line {line} of the recording is not {expected}. {give}"
            ),
            Self::Unheld {
                line,
                name,
                expected,
            } => write!(
                formatter,
                "Line {line} of the recording does not hold section 6 of `docs/spec/impact.md` at `{name}`, where {expected}. Give the reader a recording that holds together."
            ),
        }
    }
}

impl std::error::Error for RecordingError {}

/// What the reader expects of a text.
const TEXT: &str = "a text that is not empty";

/// What the reader expects of a path.
const PATH: &str =
    "a path from the top whose parts are none of them empty, `.` or `..`, `.` for the top, or `**`";

/// What the reader expects of an actor.
const ACTOR: &str = "an object that holds one key: `test` or `file`, with a file's path; `folder`, with a folder's path or `.`; or `run`, with `true`";

/// What the reader expects of a use.
const PLACES: &str = "a list of whole numbers";

impl Recording {
    /// Reads `bytes` as a recording, version 1, or version 0, whose fields are the same.
    ///
    /// Each line is read as section 6 of `docs/spec/impact.md` says: its
    /// depth first, then, of the first line, the version, then each field.
    /// A recording of either version reads as the same [`Recording`].
    /// A last line that holds nothing is no line. The paths are returned in
    /// their order, and each use's places in theirs.
    ///
    /// # Errors
    ///
    /// A [`RecordingError`] for the first thing that is not read, line by
    /// line: bytes that are not UTF-8, no line, a line too deep, not JSON
    /// or no object, a version of neither, a field that is missing or holds
    /// what the format does not give it, and a line that does not hold
    /// together with the others.
    pub fn read(bytes: &[u8]) -> Result<Self, RecordingError> {
        let text = std::str::from_utf8(bytes).map_err(|_| RecordingError::NotText)?;
        let text = text.strip_suffix('\n').unwrap_or(text);
        let mut lines = text
            .split('\n')
            .enumerate()
            .map(|(at, line)| (at + 1, line));
        let (number, first) = lines
            .next()
            .filter(|_| !text.is_empty())
            .ok_or(RecordingError::Empty)?;
        let fields = object(number, first)?;
        let stated = fields.get("format_version");
        let Some(version) = [RECORDING_VERSION, DEPRECATED_RECORDING_VERSION]
            .into_iter()
            .find(|version| reads_as(stated, *version))
        else {
            let found = stated.map_or_else(|| "nothing".to_owned(), Value::to_string);
            return Err(RecordingError::UnknownVersion(found));
        };
        let mut recording = head(number, &fields, version)?;
        let mut paths = BTreeMap::new();
        for (number, line) in lines {
            let used = used(number, &object(number, line)?, recording.actors.len())?;
            if paths.contains_key(&used.path) {
                let expected = "a path stands on one line alone";
                return Err(unheld(number, &used.path, expected));
            }
            paths.insert(used.path.clone(), used);
        }
        recording.paths = paths.into_values().collect();
        Ok(recording)
    }
}

/// Returns the object that `line`, line `number`, holds, its depth read first.
fn object(number: usize, line: &str) -> Result<Map<String, Value>, RecordingError> {
    if levels(line) > DEPTH {
        return Err(RecordingError::TooDeep { line: number });
    }
    match serde_json::from_str::<Value>(line) {
        Ok(Value::Object(fields)) => Ok(fields),
        Ok(_) => Err(RecordingError::NotAnObject { line: number }),
        Err(said) => Err(RecordingError::NotJson {
            line: number,
            said: said.to_string(),
        }),
    }
}

/// Returns the refusal of the field at `field` of line `line`, where the reader expected `expected`.
const fn refuse(line: usize, field: &'static str, expected: &'static str) -> RecordingError {
    RecordingError::Field {
        line,
        field,
        expected,
    }
}

/// Returns the refusal of line `line` at `name`, where the page asks `expected`.
fn unheld(line: usize, name: &str, expected: &'static str) -> RecordingError {
    RecordingError::Unheld {
        line,
        name: name.to_owned(),
        expected,
    }
}

/// Returns the text that `value` holds, which is never empty.
fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Returns what the first line, line `line`, of the version `version`, says was recorded, with no path yet.
fn head(
    line: usize,
    fields: &Map<String, Value>,
    version: u32,
) -> Result<Recording, RecordingError> {
    let named = |key: &'static str| text(fields.get(key)).ok_or(refuse(line, key, TEXT));
    let ran = match fields.get("whole") {
        Some(Value::Bool(true)) => Ran::Whole,
        Some(Value::Bool(false)) => Ran::Part,
        Some(_) | None => return Err(refuse(line, "whole", "`true` or `false`")),
    };
    let Some(Value::Array(actors)) = fields.get("actors") else {
        return Err(refuse(line, "actors", "a list of actors"));
    };
    let actors = actors
        .iter()
        .map(|value| actor(value).ok_or(refuse(line, "actors", ACTOR)))
        .collect::<Result<_, _>>()?;
    Ok(Recording {
        version,
        producer: named("producer")?,
        name: named("name")?,
        commit: named("commit")?,
        ran,
        actors,
        paths: Vec::new(),
    })
}

/// Returns the actor that `value` holds: an object of one key alone of the four, whose path is never `**`, and a test's or a file's never `.`.
fn actor(value: &Value) -> Option<Actor> {
    let fields = value.as_object()?;
    let mut keys = ["test", "folder", "file", "run"]
        .into_iter()
        .filter(|key| fields.contains_key(*key));
    let key = keys.next()?;
    if keys.next().is_some() {
        return None;
    }
    let path = |never: &[&str]| {
        text(fields.get(key)).filter(|path| written(path) && !never.contains(&path.as_str()))
    };
    match key {
        "run" => (fields.get(key) == Some(&Value::Bool(true))).then_some(Actor::Run),
        "test" => path(&["**", "."]).map(Actor::Test),
        "folder" => path(&["**"]).map(Actor::Folder),
        _ => path(&["**", "."]).map(Actor::File),
    }
}

/// Returns whether `path` is one that 6.3 of the page writes: `**`, `.`, or parts joined by `/`, none of them empty, `.` or `..`.
fn written(path: &str) -> bool {
    matches!(path, "**" | ".") || path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// Returns what line `line`, `fields`, says of its path, each place below `actors`.
fn used(line: usize, fields: &Map<String, Value>, actors: usize) -> Result<Used, RecordingError> {
    let path = text(fields.get("path"))
        .filter(|path| written(path))
        .ok_or(refuse(line, "path", PATH))?;
    let mut by: [Vec<u32>; 4] = Default::default();
    for (places, used) in by.iter_mut().zip(Use::ALL) {
        let Some(given) = fields.get(used.name()) else {
            continue;
        };
        let given = given.as_array().ok_or(refuse(line, used.name(), PLACES))?;
        for place in given {
            let place = place.as_u64().ok_or(refuse(line, used.name(), PLACES))?;
            match u32::try_from(place) {
                Ok(held) if usize::try_from(held).is_ok_and(|held| held < actors) => {
                    places.push(held);
                }
                Ok(_) | Err(_) => {
                    let expected = "each place of a use is one that `actors` holds";
                    return Err(unheld(line, &place.to_string(), expected));
                }
            }
        }
        places.sort_unstable();
        places.dedup();
    }
    Ok(Used { path, by })
}
