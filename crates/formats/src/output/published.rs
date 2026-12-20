// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges against what was published: the formats that a folder of schemas publishes against those of the committed folder, each by the format that its schema states, and one output against the schemas of a release.
//!
//! A schema is the format that its `$id` names, such as `output.v1`, or else
//! the name of its file without `.json`, as a schema written before it
//! stated an `$id` is named, wherever it stands. Each format of the
//! committed folder is judged against every new schema that states it: by
//! [`published`], what ordy prints, as [`crate::breaks`] judges a reader of
//! it, where an `$id` dropped is no break while the file's name gives the
//! same format; and by [`narrowings`], what a person writes and ordy reads,
//! as `published/narrowed.rs` judges a file of it. A format that the
//! committed schemas publish and the new ones do not is a break, since a
//! reader of it loses it, or a file of it has no schema to meet, unless its
//! removal is declared; a format that only the new ones publish, as a next
//! version beside the one before, is held to nothing.
//!
//! [`released`] judges one output against the schemas that a release
//! published: whether a line that the program prints today still reads under
//! them, which a change to its own schemas cannot tell, since a writer that
//! leaves its schema leaves it in no file that a change judges.
//!
//! Each schema of the release is read as [`crate::opened`] reads it, by the
//! rule of what may grow that [`crate::breaks`] holds a change to: an
//! `enum` that 3.4 of `docs/spec/output.md` does not declare closed may
//! grow, so a value added to it is no break, and a value added to a set
//! that it declares closed is, in the words of [`crate::outside`].
//! [`schemas`] reads a folder of schemas, a release's or the committed one.
//!
//! A line is judged against the release's schema of an output of the version
//! that it states, and the result of a command that answered against the
//! release's schema of the format that the command's leaf names for it: its
//! `$id`, or that of each of its alternatives, the one whose version the
//! result states where it states one. A schema is the format that its `$id`
//! names, as [`published`] reads a folder. A format that the release does
//! not publish, as one whose version has moved since or one new since, is
//! judged against nothing: a new version is not the older reader's, so it is
//! no break.

mod narrowed;

use std::path::Path;

use serde_json::Value;

use crate::output::breaks::opened;
use crate::output::published::narrowed::{narrowed, written};
use crate::{FORMAT_VERSION, breaks};

/// Returns each schema of the folder at `folder`, by its file's name, in
/// the order of the names: each file of it whose name ends in `.json`.
///
/// # Errors
///
/// Returns the error of a folder or a file that cannot be read, and one of
/// the kind `InvalidData` that names a file that is not JSON.
pub fn schemas(folder: &Path) -> std::io::Result<Vec<(String, Value)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        let schema = serde_json::from_str(&std::fs::read_to_string(&path)?).map_err(|error| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("the file `{}` is not JSON ({error})", path.display()),
            )
        })?;
        found.push((name.to_owned(), schema));
    }
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(found)
}

/// Returns the format that the schema of the file `name` states.
pub(crate) fn format_of<'a>(name: &'a str, schema: &'a Value) -> &'a str {
    schema
        .get("$id")
        .and_then(Value::as_str)
        .unwrap_or_else(|| stem(name))
}

/// Returns the name of the file at `path`, without its folders and its ending `.json`.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".json").unwrap_or(name)
}

/// Returns how `now`, the schema of the file at `path`, breaks a reader of
/// `was`, as [`crate::breaks`] judges them, save that an `$id` that `now`
/// drops is no break where the file's name gives the format that it named.
fn judged(path: &str, was: &Value, now: &Value) -> Vec<String> {
    match (was.get("$id").and_then(Value::as_str), now.get("$id")) {
        (Some(format), None) if format == stem(path) => {
            let mut was = was.clone();
            if let Some(keywords) = was.as_object_mut() {
                keywords.remove("$id");
            }
            breaks(&was, now)
        }
        _ => breaks(was, now),
    }
}

/// Returns each break of a reader of the formats that `committed` publishes,
/// each schema given with the name of its file, against those that `now`
/// publishes, as the name of the file to tell it at and the clause: each
/// committed format is judged against every schema of `now` that states the
/// same format, wherever it stands, and one that `now` does not publish is
/// a break at its committed file's name, unless `retired` names it, a
/// format whose removal the change declares. The format of a file that a
/// person writes has no reader but ordy, and is passed over:
/// [`narrowings`] judges it.
#[must_use]
pub fn published(
    committed: &[(String, Value)],
    now: &[(String, Value)],
    retired: &[String],
) -> Vec<(String, String)> {
    let lost = "and a reader of it loses it";
    let printed = committed.iter().filter(|(_, was)| !written(was));
    compared(printed, now, (retired, lost), judged)
}

/// Returns each change by which a file that a person wrote to a format that
/// `committed` publishes may be refused by what `now` publishes, as
/// [`published`] returns a break of a reader and pairs the two folders. A
/// format that ordy prints is passed over.
#[must_use]
pub fn narrowings(
    committed: &[(String, Value)],
    now: &[(String, Value)],
    retired: &[String],
) -> Vec<(String, String)> {
    let lost = "and no file meets it";
    let read = committed.iter().filter(|(_, was)| written(was));
    compared(read, now, (retired, lost), |_, was, now| narrowed(was, now))
}

/// Returns what `judge` finds between each schema of `committed` and each
/// of `now` that states the same format, given the name of the second's
/// file, as the name of the file to tell it at and the clause; and, for a
/// format that `now` does not publish and `retired` does not name, that it
/// is lost, with the words given of what its loss is.
fn compared<'a>(
    committed: impl Iterator<Item = &'a (String, Value)>,
    now: &[(String, Value)],
    (retired, lost): (&[String], &str),
    judge: impl Fn(&str, &Value, &Value) -> Vec<String>,
) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (name, was) in committed {
        let format = format_of(name, was);
        let claimants: Vec<&(String, Value)> = now
            .iter()
            .filter(|(other, schema)| format_of(other, schema) == format)
            .collect();
        if claimants.is_empty() && !retired.iter().any(|gone| gone == format) {
            found.push((
                name.clone(),
                format!("the format `{format}`, which the committed schemas publish, is no longer published, {lost}"),
            ));
        }
        for (other, schema) in claimants {
            found.extend(
                judge(other, was, schema)
                    .into_iter()
                    .map(|how| (other.clone(), how)),
            );
        }
    }
    found
}

/// Names what one part of an output, its line or its result, is against
/// the schemas of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Released {
    /// It meets the release's schema of its format.
    Meets {
        /// The format, as its schema's `$id` names it.
        format: String,
    },
    /// It does not.
    Leaves {
        /// The format, as its schema's `$id` names it.
        format: String,
        /// Why not, as `meets` says it.
        why: String,
    },
    /// The release publishes no schema of its format, and it is judged
    /// against nothing.
    Unjudged {
        /// The format, or each of the formats, that it could be.
        format: String,
    },
}

/// Returns what `line`, one output, is against `release`, each schema of
/// the release given with the name of its file: first the line, against the
/// schema of an output of the version that it states, then, where the
/// command answered and its leaf gives its result the schema `declared`,
/// the result. Each schema is read as [`crate::opened`] reads it, so that
/// a value added to a set that may grow is judged by its type alone.
/// `meets` says whether an instance meets a schema, and why not; the reason
/// given for a result names it first, as it lies in the line.
#[must_use]
pub fn released(
    line: &Value,
    declared: Option<&Value>,
    release: &[(String, Value)],
    meets: &dyn Fn(&Value, &Value) -> Result<(), String>,
) -> Vec<Released> {
    let opened: Vec<(String, Value)> = release
        .iter()
        .map(|(name, schema)| (name.clone(), opened(schema)))
        .collect();
    let release = opened.as_slice();
    let version = line
        .get("format_version")
        .and_then(Value::as_u64)
        .unwrap_or(u64::from(FORMAT_VERSION));
    let mut judged = vec![against(
        line,
        &[format!("output.v{version}")],
        release,
        meets,
    )];
    let result = line
        .get("result")
        .filter(|_| line.get("ok") == Some(&Value::Bool(true)));
    if let (Some(result), Some(declared)) = (result, declared) {
        let named = formats(declared);
        let stated = result.get("format_version").and_then(Value::as_u64);
        let chosen: Vec<String> = match stated {
            Some(version) => named
                .into_iter()
                .filter(|format| format.ends_with(&format!(".v{version}")))
                .collect(),
            None => named,
        };
        let within = |schema: &Value, instance: &Value| {
            meets(schema, instance).map_err(|why| format!("in `result`, {why}"))
        };
        judged.push(against(result, &chosen, release, &within));
    }
    judged
}

/// Returns the formats that a leaf's schema of its result names: its own
/// `$id`, else that of each of its alternatives, under `anyOf` or `oneOf`.
fn formats(declared: &Value) -> Vec<String> {
    if let Some(format) = declared.get("$id").and_then(Value::as_str) {
        return vec![format.to_owned()];
    }
    ["anyOf", "oneOf"]
        .into_iter()
        .filter_map(|key| declared.get(key).and_then(Value::as_array))
        .flatten()
        .filter_map(|alternative| alternative.get("$id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// Returns what `instance` is against the release's schema of each of
/// `formats`: it meets one where it meets any that the release publishes;
/// it is judged against nothing where the release publishes none of them.
fn against(
    instance: &Value,
    formats: &[String],
    release: &[(String, Value)],
    meets: &dyn Fn(&Value, &Value) -> Result<(), String>,
) -> Released {
    let published: Vec<(&str, &Value)> = release
        .iter()
        .map(|(name, schema)| (format_of(name, schema), schema))
        .filter(|(format, _)| formats.iter().any(|wanted| wanted == format))
        .collect();
    let mut left = None;
    for (format, schema) in &published {
        match meets(schema, instance) {
            Ok(()) => {
                return Released::Meets {
                    format: (*format).to_owned(),
                };
            }
            Err(why) => {
                left.get_or_insert(Released::Leaves {
                    format: (*format).to_owned(),
                    why,
                });
            }
        }
    }
    left.unwrap_or_else(|| Released::Unjudged {
        format: if formats.is_empty() {
            "none that its leaf names".to_owned()
        } else {
            formats.join(" or ")
        },
    })
}
